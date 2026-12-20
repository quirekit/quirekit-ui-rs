//! Pictures shown as large as the window allows.
mod bar;
mod image;
mod look;
mod original;
mod picture;
mod shown;
mod stage;
mod strip;
mod svg;
mod view;

pub use self::image::Image;
pub(crate) use self::{image::failed, original::Original};
use crate::{
    Colors, Controls,
    handler::Run,
    motion,
    overlay::{fade, hold_focus},
};
use bar::{Bar, thumbnails};
use gpui_kit::{
    AnyElement, App, Background, ElementId, ImageSource, RenderImage, Resource, Rgba, Role,
    SharedString, TestSupportExt, Window, base, div, linear_color_stop, linear_gradient,
    prelude::*, px, rgba,
};
use look::{Act, CLOSER, FURTHER, Look, act};
use std::{rc::Rc, sync::Arc};

type Read = Rc<dyn Fn(&mut App) -> Option<Arc<[u8]>>>;

/// Where a picture comes from.
#[derive(Clone)]
enum Source {
    Own(ImageSource),
    Read(Read),
}

impl Source {
    /// Whether GPUI loads it and keeps it for all who show it.
    fn is_shared(&self) -> bool {
        match self {
            Self::Own(ImageSource::Image(_) | ImageSource::Resource(Resource::Path(_))) => false,
            Self::Own(ImageSource::Resource(Resource::Embedded(_))) => false,
            Self::Own(_) => true,
            Self::Read(_) => false,
        }
    }

    /// What to decode it from, if it is not shared and there is anything.
    fn original(&self, cx: &mut App) -> Option<Original> {
        match self {
            Self::Own(ImageSource::Image(image)) => Some(Original::Image(image.clone())),
            Self::Own(ImageSource::Resource(Resource::Path(path))) => {
                Some(Original::File(path.clone()))
            }
            Self::Own(ImageSource::Resource(Resource::Embedded(path))) => {
                let bytes = cx.asset_source().load(path).ok()??;
                Some(Original::Bytes(bytes.as_ref().into()))
            }
            Self::Own(_) => None,
            Self::Read(read) => read(cx).map(Original::Bytes),
        }
    }

    /// What GPUI loaded of a shared one. Nothing while it loads.
    fn load(&self, window: &mut Window, cx: &mut App) -> Option<Result<Arc<RenderImage>, ()>> {
        match self {
            Self::Own(source) => picture::load(source, window, cx),
            Self::Read(_) => None,
        }
    }

    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Read(a), Self::Read(b)) => Rc::ptr_eq(a, b),
            (Self::Own(a), Self::Own(b)) => match (a, b) {
                (ImageSource::Image(a), ImageSource::Image(b)) => Arc::ptr_eq(a, b),
                (ImageSource::Resource(a), ImageSource::Resource(b)) => a == b,
                _ => false,
            },
            _ => false,
        }
    }
}

/// One picture of a preview.
#[derive(Clone)]
pub struct PreviewImage {
    /// Tells the picture from others when the set changes.
    id: Option<SharedString>,
    source: Source,
    label: SharedString,
    description: Option<SharedString>,
    thumbnail: Option<Source>,
    background: Option<Rgba>,
}

impl PreviewImage {
    /// `label` says what the picture shows.
    pub fn new(source: impl Into<ImageSource>, label: impl Into<SharedString>) -> Self {
        Self::of(Source::Own(source.into()), label.into())
    }

    /// A picture whose bytes `read` gives when they are to be decoded: as it comes
    /// into view, and again if that failed.
    pub fn read(
        read: impl Fn(&mut App) -> Option<Arc<[u8]>> + 'static,
        label: impl Into<SharedString>,
    ) -> Self {
        Self::of(Source::Read(Rc::new(read)), label.into())
    }

    fn of(source: Source, label: SharedString) -> Self {
        Self {
            id: None,
            source,
            label,
            description: None,
            thumbnail: None,
            background: None,
        }
    }

    setters! {
        /// Keeps the picture in view when others come or go.
        maybe id: SharedString;
        /// Text below the picture.
        maybe description: SharedString;
        /// What shows through the clear parts of the picture. The dark surround otherwise.
        some background: Rgba;
    }

    /// A small version for the row of pictures. The picture itself is used otherwise.
    pub fn thumbnail(mut self, source: impl Into<ImageSource>) -> Self {
        self.thumbnail = Some(Source::Own(source.into()));
        self
    }

    fn small(&self) -> &Source {
        self.thumbnail.as_ref().unwrap_or(&self.source)
    }
}

type Tools = Rc<dyn Fn(Controls, usize) -> Vec<AnyElement>>;
type Download = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Pictures in front of the whole window, to look at closely. Only the one in view
/// and the small ones in sight are decoded, and nothing stays after it closes.
#[derive(IntoElement)]
pub struct ImagePreview {
    ui: Controls,
    id: ElementId,
    images: Rc<[PreviewImage]>,
    open: Option<usize>,
    close: Run,
    turn_left: bool,
    download: Option<Download>,
    tools: Option<Tools>,
}

impl ImagePreview {
    setters! {
        /// Offer to turn the picture to the left as well.
        flag turn_left;
    }

    /// Offer to download the picture, whose place `download` gets.
    pub fn download(mut self, download: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.download = Some(Rc::new(download));
        self
    }

    /// More buttons after the ones of the preview. They get the controls to draw with
    /// and the place of the picture in view.
    pub fn tools(mut self, tools: impl Fn(Controls, usize) -> Vec<AnyElement> + 'static) -> Self {
        self.tools = Some(Rc::new(tools));
        self
    }
}

impl Controls {
    /// `open` is the picture to begin with. Draw the preview on every frame, with nothing
    /// to open while it is closed, so that the keyboard returns to where it was.
    pub fn image_preview(
        self,
        id: impl Into<ElementId>,
        images: impl Into<Rc<[PreviewImage]>>,
        open: Option<usize>,
        close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> ImagePreview {
        ImagePreview {
            ui: self,
            id: id.into(),
            images: images.into(),
            open,
            close: Rc::new(close),
            turn_left: false,
            download: None,
            tools: None,
        }
    }
}

/// Darker towards the edge of the window at `angle`, behind what is written there.
fn shade(angle: f32) -> Background {
    linear_gradient(
        angle,
        linear_color_stop(rgba(0x00000000), 0.),
        linear_color_stop(rgba(0x000000b3), 1.),
    )
}

impl RenderOnce for ImagePreview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (count, open) = (self.images.len(), self.open);
        let look = window.use_keyed_state((self.id.clone(), "look"), cx, |_, cx| Look::new(cx));
        let closer = look.read(cx).closer.clone();
        let focus = hold_focus(&self.id, open.is_some(), Some(&closer), window, cx);
        if look.read(cx).began != open {
            look.update(cx, |look, cx| look.begin(open, cx));
        }
        if open.is_none() {
            return div().into_any_element();
        }
        look.update(cx, |look, cx| look.follow(&self.images, window, cx));
        let at = look.read(cx).at;
        let image = self.images.get(at);
        let label = image
            .map(|image| image.label.clone())
            .filter(|label| !label.trim().is_empty());
        // The picture is judged against a dark surround in both schemes.
        let ui = Controls {
            colors: Colors::scheme(true),
            ..self.ui
        };
        let colors = ui.colors;
        let room = window.viewport_size();
        let bar = Bar {
            ui,
            look: &look,
            count,
        };
        let top = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .h(px(if ui.touch { 60. } else { 46. }))
            .px(px(20.))
            .bg(shade(0.))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_size(px(14.))
                    .line_height(px(22.))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .children(label.clone()),
            )
            .child(bar.close(self.close.clone(), cx));
        let (gutter, edge) = if ui.touch { (52., 4.) } else { (72., 16.) };
        let side = || div().flex().flex_none().w(px(gutter));
        let label = label.unwrap_or_else(|| crate::locale().image.preview.into());
        let middle = div()
            .flex()
            .flex_1()
            .min_h_0()
            .items_center()
            .when(count > 1, |s| {
                s.child(side().pl(px(edge)).child(bar.previous(at)))
            })
            .child(match image {
                Some(image) => view::stage(
                    ui,
                    &look,
                    label.clone(),
                    image.background,
                    self.close.clone(),
                    cx,
                ),
                None => view::message(ui)
                    .id("empty")
                    .test_support()
                    .role(Role::Status)
                    .aria_label(crate::locale().image.empty)
                    .flex_1()
                    .child(crate::locale().image.empty)
                    .into_any_element(),
            })
            .when(count > 1, |s| {
                s.child(side().justify_end().pr(px(edge)).child(bar.next(at)))
            });
        let more = match (&self.tools, image) {
            (Some(tools), Some(_)) => tools(ui, at),
            _ => Vec::new(),
        };
        let download = self.download.filter(|_| image.is_some()).map(|download| {
            Rc::new(move |window: &mut Window, cx: &mut App| download(at, window, cx)) as Run
        });
        let description = image.and_then(|image| image.description.clone());
        let bottom = div()
            .flex()
            .flex_col()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .px(px(12.))
            .pt(px(8.))
            .pb((room.height * 0.06).clamp(px(32.), px(80.)))
            .bg(shade(180.))
            .children(description.map(|text| {
                div()
                    .id("description")
                    .max_w_full()
                    .max_h(px(48.))
                    .overflow_y_scroll()
                    .text_center()
                    .text_size(px(12.))
                    .line_height(px(20.))
                    .text_color(colors.menu_ink())
                    .child(text)
            }))
            .child(bar.tools(self.turn_left, download, more, cx))
            .when(count > 1, |s| {
                let room = f32::from(room.width) - 24.;
                s.child(thumbnails(ui, &look, &self.images, room, cx))
            });
        let keys = look.clone();
        let panel = div()
            .id(self.id)
            .test_support()
            .size_full()
            .occlude()
            .flex()
            .flex_col()
            .bg(rgba(0x000000cc))
            .text_color(colors.text)
            .on_key_down(move |event, _, cx| {
                let held = event.keystroke.modifiers;
                if held.platform || held.control || held.alt {
                    return;
                }
                let next = match event.keystroke.key.as_str() {
                    "left" => Act::Step(-1),
                    "right" => Act::Step(1),
                    "+" | "=" => Act::Scale(CLOSER),
                    "-" => Act::Scale(FURTHER),
                    "0" => Act::Fit,
                    "1" => Act::Actual,
                    "r" => Act::Turn(1),
                    _ => return,
                };
                cx.stop_propagation();
                act(&keys, next, count, cx);
            })
            .child(top)
            .child(middle)
            .child(bottom);
        let close = self.close;
        base::Dialog::new(cx)
            .focus_handle(focus)
            .accessibility_label(label)
            .on_cancel(move |_, window, cx| {
                close(window, cx);
                false
            })
            .on_ok(|_, _, cx| {
                cx.propagate();
                false
            })
            .popup(fade(panel, "preview-enter", motion::OVERLAY, cx))
            .into_any_element()
    }
}
