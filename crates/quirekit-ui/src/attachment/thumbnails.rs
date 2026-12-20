//! Small copies of attached pictures, so that the originals need not stay in memory.
use super::AttachmentItem;
use crate::viewer::Original;
use gpui_kit::{
    App, Context, Entity, ImageFormat, ImageSource, RenderImage, Resource, SharedString, Task,
    gpui::ImageCacheError, prelude::*,
};
use std::{collections::HashMap, sync::Arc};

/// The smallest copy that covers the largest place it is shown in, in device pixels.
const COVER: (u32, u32) = (656, 224);

/// The small copies of one set. The set makes its own, which last as long as it is
/// drawn. A list that draws only what is in view can keep them for longer.
#[derive(Default)]
pub struct Thumbnails(HashMap<SharedString, (ImageSource, Entity<Thumb>)>);

struct Thumb {
    image: Option<Result<Arc<RenderImage>, ()>>,
    _task: Task<()>,
}

/// Nothing for kinds that are shown as they are.
fn original(source: &ImageSource) -> Option<Original> {
    match source {
        ImageSource::Image(image) if image.format() != ImageFormat::Svg => {
            Some(Original::Image(image.clone()))
        }
        ImageSource::Resource(Resource::Path(path)) => {
            let drawn = path
                .extension()
                .is_some_and(|end| end.eq_ignore_ascii_case("svg"));
            (!drawn).then(|| Original::File(path.clone()))
        }
        _ => None,
    }
}

impl Thumb {
    fn new(original: Original, cx: &mut Context<Self>) -> Self {
        cx.on_release(|thumb, cx| {
            if let Some(Ok(image)) = thumb.image.take() {
                cx.drop_image(image, None);
            }
        })
        .detach();
        let svg = cx.svg_renderer();
        let small = cx
            .background_executor()
            .spawn(async move { original.small(COVER, &svg) });
        Self {
            image: None,
            _task: cx.spawn(async move |this, cx| {
                let image = small.await.ok_or(());
                let _ = this.update(cx, |this, cx| {
                    this.image = Some(image);
                    cx.notify();
                });
            }),
        }
    }
}

fn same(a: &ImageSource, b: &ImageSource) -> bool {
    match (a, b) {
        (ImageSource::Resource(a), ImageSource::Resource(b)) => a == b,
        (ImageSource::Image(a), ImageSource::Image(b)) => Arc::ptr_eq(a, b),
        _ => false,
    }
}

impl Thumbnails {
    /// Make what is missing for `items` and let go of the rest.
    pub(super) fn follow(&mut self, items: &[AttachmentItem], cx: &mut Context<Self>) {
        self.0.retain(|id, (source, _)| {
            items
                .iter()
                .any(|item| item.id == *id && item.shown().is_some_and(|shown| same(shown, source)))
        });
        for item in items {
            // A small version from the host needs no copy.
            if item.thumbnail.is_some() || self.0.contains_key(&item.id) {
                continue;
            }
            let Some(source) = item.shown() else { continue };
            let Some(original) = original(source) else {
                continue;
            };
            let thumb = cx.new(|cx| Thumb::new(original, cx));
            cx.observe(&thumb, |_, _, cx| cx.notify()).detach();
            self.0.insert(item.id.clone(), (source.clone(), thumb));
        }
    }

    /// What to draw small for `item`.
    pub(super) fn source(&self, item: &AttachmentItem) -> Option<ImageSource> {
        let Some((_, thumb)) = self.0.get(&item.id) else {
            return item.shown().cloned();
        };
        let thumb = thumb.downgrade();
        Some(ImageSource::Custom(Arc::new(move |_, cx: &mut App| {
            let image = thumb.upgrade()?.read(cx).image.clone()?;
            Some(image.map_err(|()| ImageCacheError::Asset("picture".into())))
        })))
    }

    /// Make the copy of one picture again.
    pub(super) fn again(&mut self, id: &SharedString, cx: &mut Context<Self>) {
        self.0.remove(id);
        cx.notify();
    }
}
