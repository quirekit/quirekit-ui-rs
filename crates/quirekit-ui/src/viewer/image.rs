use super::{PreviewImage, picture};
use crate::{ButtonKind, ButtonLook, Controls, IconName, overlay::shadows};
use gpui_kit::{
    AnyElement, App, ElementId, Entity, ImageSource, ObjectFit, Pixels, Role, SharedString,
    TestSupportExt, Window,
    component::{Icon, Sizable},
    div,
    gpui::ImgResourceLoader,
    img,
    prelude::*,
    px, rgba,
};
use std::rc::Rc;

type Look = Rc<dyn Fn(&mut Window, &mut App)>;

/// A picture that says when it is loading or cannot be shown, and can be
/// looked at closely.
#[derive(IntoElement)]
pub struct Image {
    ui: Controls,
    id: ElementId,
    source: ImageSource,
    alt: SharedString,
    title: Option<SharedString>,
    width: Option<f32>,
    height: Option<f32>,
    aspect: Option<f32>,
    fit: ObjectFit,
    fallback: Option<ImageSource>,
    preview: bool,
    unhinted: bool,
    preview_source: Option<ImageSource>,
    on_preview: Option<Look>,
    placeholder: Option<AnyElement>,
    /// Side of the symbol in place of the picture, with no words beside it.
    compact: Option<f32>,
    on_reload: Option<Look>,
    radius: f32,
}

impl Controls {
    /// `alt` says what the picture shows. Leave it empty for decoration.
    pub fn image(
        self,
        id: impl Into<ElementId>,
        source: impl Into<ImageSource>,
        alt: impl Into<SharedString>,
    ) -> Image {
        Image {
            ui: self,
            id: id.into(),
            source: source.into(),
            alt: alt.into(),
            title: None,
            width: None,
            height: None,
            aspect: None,
            fit: ObjectFit::Cover,
            fallback: None,
            preview: false,
            unhinted: false,
            preview_source: None,
            on_preview: None,
            placeholder: None,
            compact: None,
            on_reload: None,
            radius: 4.,
        }
    }
}

impl Image {
    setters! {
        /// What the preview calls the picture. `alt` is used otherwise.
        maybe title: SharedString;
        /// Width in logical pixels.
        some width: f32;
        /// Height in logical pixels.
        some height: f32;
        /// Width over height, for a picture with only one of them.
        some aspect: f32;
        /// How the picture fills the size, `Cover` by default.
        value fit: ObjectFit;
        /// Shown in place of a picture that fails. It opens no preview.
        maybe fallback: ImageSource;
        /// Open the picture as large as the window allows on a press.
        flag preview;
        /// Leave out the hint that the picture can be opened.
        #[doc(hidden)]
        flag unhinted;
        /// A larger version for the preview.
        maybe preview_source: ImageSource;
    }

    /// Shown while the picture loads.
    pub fn placeholder(mut self, content: impl IntoElement) -> Self {
        self.placeholder = Some(content.into_any_element());
        self
    }

    /// Let the host open the preview, for a picture that belongs to a set.
    pub fn on_preview(mut self, look: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_preview = Some(Rc::new(look));
        self
    }

    pub(crate) fn compact(mut self, icon: f32) -> Self {
        self.compact = Some(icon);
        self
    }

    /// For a source that does not load itself.
    pub(crate) fn on_reload(mut self, again: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_reload = Some(Rc::new(again));
        self
    }

    pub(crate) fn rounding(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
}

/// Load `source` again after it failed.
fn reload(source: &ImageSource, window: &mut Window, cx: &mut App) {
    if let ImageSource::Resource(resource) = source {
        cx.remove_asset::<ImgResourceLoader>(resource);
    }
    window.refresh();
}

/// Whether `source` was tried and cannot be shown.
pub(crate) fn failed(source: &ImageSource, window: &mut Window, cx: &mut App) -> bool {
    matches!(picture::load(source, window, cx), Some(Err(())))
}

impl Image {
    /// Covers the picture and opens the preview.
    fn trigger(
        &self,
        look: Look,
        group: &SharedString,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let colors = self.ui.colors;
        let name = self.title.as_ref().unwrap_or(&self.alt);
        let focus = window
            .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let focused = focus.is_focused(window) && window.last_input_was_keyboard();
        div()
            .id("preview")
            .test_support()
            .track_focus(&focus.tab_index(0).tab_stop(true))
            .role(Role::Button)
            .aria_label(match name.is_empty() {
                true => crate::locale().image.open.to_owned(),
                false => (crate::locale().image.open_named)(name),
            })
            .absolute()
            .inset_0()
            .cursor_pointer()
            .when(focused, |s| s.bg(rgba(0x00000026)))
            .on_click(move |_, window, cx| look(window, cx))
            .when(!self.unhinted, |s| {
                s.child(
                    div()
                        .absolute()
                        .bottom(px(8.))
                        .right(px(8.))
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .px(px(8.))
                        .py(px(4.))
                        .rounded(px(4.))
                        .bg(colors.overlay)
                        .text_color(colors.text)
                        .text_size(px(12.))
                        .line_height(px(20.))
                        .shadow(shadows(colors, false))
                        .opacity(if focused { 1. } else { 0. })
                        .group_hover(group.clone(), |s| s.opacity(1.))
                        .child(Icon::new(IconName::ZoomIn).with_size(px(16.)))
                        .child(crate::locale().image.hint),
                )
            })
    }

    fn broken(&self) -> AnyElement {
        let ui = self.ui;
        let (tried, again) = (self.source.clone(), self.fallback.clone());
        let more = self.on_reload.clone();
        let retry = move |_: &_, window: &mut Window, cx: &mut App| {
            for source in [Some(&tried), again.as_ref()].into_iter().flatten() {
                reload(source, window, cx);
            }
            if let Some(more) = &more {
                more(window, cx);
            }
        };
        let base = div()
            .id("failed")
            .test_support()
            .role(Role::Status)
            .aria_label(crate::locale().image.failed)
            .absolute()
            .inset_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(8.));
        if self.compact.is_some() {
            return base
                .child(
                    ui.sized(crate::ControlSize::Xs)
                        .icon_button(
                            "reload",
                            (crate::locale().image.reload_thumbnail)(&self.alt),
                            IconName::RefreshCw,
                            ButtonKind::Ghost,
                        )
                        .on_click(retry),
                )
                .into_any_element();
        }
        base.text_color(ui.colors.aside())
            .child(Icon::new(IconName::Image).with_size(px(24.)))
            .child(
                div()
                    .text_size(px(12.))
                    .line_height(px(20.))
                    .child(crate::locale().image.failed),
            )
            .child(
                ui.button("reload", crate::locale().common.reload, ButtonKind::Neutral)
                    .look(ButtonLook::Outline)
                    .on_click(retry),
            )
            .into_any_element()
    }
}

fn length(value: f32) -> Pixels {
    px(value)
}

impl RenderOnce for Image {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (ui, colors) = (self.ui, self.ui.colors);
        let first = picture::load(&self.source, window, cx);
        let spare = matches!(first, Some(Err(())))
            .then_some(self.fallback.as_ref())
            .flatten();
        let loaded = match spare {
            Some(source) => picture::load(source, window, cx),
            None => first,
        };
        let spared = spare.is_some();
        let own =
            (self.preview && self.on_preview.is_none() && !spared).then(|| -> Entity<bool> {
                window.use_keyed_state((self.id.clone(), "open"), cx, |_, _| false)
            });
        let look: Option<Look> = match &self.on_preview {
            _ if spared || !matches!(loaded, Some(Ok(_))) => None,
            Some(look) => Some(look.clone()),
            _ => own.clone().map(|opened| {
                Rc::new(move |_: &mut Window, cx: &mut App| {
                    opened.update(cx, |open, cx| {
                        *open = true;
                        cx.notify();
                    });
                }) as Look
            }),
        };
        let group = SharedString::from(format!("image-{}", self.id));
        let trigger = look.map(|look| self.trigger(look, &group, window, cx));
        let preview = own.map(|opened| {
            let open = opened.read(cx).then_some(0);
            let source = self.preview_source.take();
            let title = self.title.clone().unwrap_or_else(|| self.alt.clone());
            let image = PreviewImage::new(source.unwrap_or_else(|| self.source.clone()), title);
            ui.image_preview(
                (self.id.clone(), "preview"),
                vec![image],
                open,
                move |_, cx| {
                    opened.update(cx, |open, cx| {
                        *open = false;
                        cx.notify();
                    });
                },
            )
        });
        let natural = match &loaded {
            Some(Ok(image)) => Some(picture::extent(image)),
            _ => None,
        };
        let aspect = self.aspect;
        let width = self
            .width
            .or_else(|| Some(self.height? * aspect?))
            .map(length)
            .or_else(|| {
                natural
                    .filter(|_| self.height.is_none())
                    .map(|size| size.width)
            });
        let ratio = aspect.or_else(|| {
            let size = natural.filter(|_| self.height.is_none())?;
            (size.height > px(0.)).then(|| size.width / size.height)
        });
        let state = match &loaded {
            None => div()
                .id("loading")
                .test_support()
                .role(Role::Status)
                .aria_label(crate::locale().image.loading)
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .text_color(colors.muted)
                .text_size(ui.font_size())
                .child(self.placeholder.take().unwrap_or_else(|| {
                    Icon::new(IconName::Image)
                        .with_size(px(self.compact.unwrap_or(24.)))
                        .into_any_element()
                }))
                .into_any_element(),
            Some(Err(())) => self.broken(),
            Some(Ok(image)) => img(image.clone())
                .id("picture")
                .role(Role::Image)
                .aria_label(self.alt.clone())
                .absolute()
                .inset_0()
                .size_full()
                .rounded(px(self.radius))
                .object_fit(self.fit)
                .into_any_element(),
        };
        div()
            .id(self.id)
            .test_support()
            .group(group)
            .relative()
            .flex_none()
            .max_w_full()
            .when(self.compact.is_none(), |s| s.min_w(px(48.)).min_h(px(48.)))
            .when_some(width, |s, width| s.w(width))
            .when_some(self.height, |s, height| s.h(px(height)))
            .when(self.height.is_none(), |s| {
                s.when_some(ratio, |mut s, ratio| {
                    s.style().aspect_ratio = Some(ratio);
                    s
                })
            })
            .overflow_hidden()
            .rounded(px(self.radius))
            .bg(colors.faint())
            .child(state)
            .children(trigger)
            .children(preview)
    }
}
