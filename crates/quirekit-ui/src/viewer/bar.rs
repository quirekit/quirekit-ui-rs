//! The buttons around the picture, and the row of pictures.
use super::{
    PreviewImage,
    look::{Act, CLOSER, FURTHER, Look, act},
    strip::{self, EDGE, HEIGHT, WIDTH},
};
use crate::{Colors, Controls, IconName, Tooltip, handler::Run, steady};
use gpui_kit::{
    AnyElement, App, BoxShadow, Entity, ObjectFit, Role, TestSupportExt,
    component::{Icon, Sizable},
    div, img, point,
    prelude::*,
    px, rgba,
};

const ICON: f32 = 20.;

pub(super) struct Bar<'a> {
    pub ui: Controls,
    pub look: &'a Entity<Look>,
    pub count: usize,
}

/// A button that can still be told more.
trait Press: StatefulInteractiveElement + ParentElement + Styled + IntoElement + FluentBuilder {}
impl<E: StatefulInteractiveElement + ParentElement + Styled + IntoElement> Press for E {}

/// What a button is called, and the key that does the same.
type Name = (&'static str, &'static str);

impl Bar<'_> {
    /// One that cannot be used keeps the keyboard, so that the keys go on working.
    fn face(&self, id: &'static str, name: Name, enabled: bool) -> impl Press + use<> {
        let colors = self.ui.colors;
        let mut tip = Tooltip::new(name.0);
        if !name.1.is_empty() {
            tip = tip.shortcut(name.1);
        }
        div()
            .id(id)
            .test_support()
            .role(Role::Button)
            .aria_label(name.0)
            .tab_index(0)
            .tab_stop(enabled)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .h(px(if self.ui.touch { 44. } else { 28. }))
            .rounded(px(4.))
            .text_color(match enabled {
                true => colors.menu_ink(),
                false => colors.choice.disabled_text,
            })
            .focus_visible(|s| s.shadow(colors.inner_ring()))
            .tooltip(tip.build())
            .map(|s| match enabled {
                true => s
                    .cursor_pointer()
                    .hover(|s| s.bg(rgba(0xffffff1f)).text_color(colors.text)),
                false => s.cursor_not_allowed(),
            })
    }

    fn icon(
        &self,
        id: &'static str,
        name: Name,
        icon: IconName,
        enabled: bool,
    ) -> impl Press + use<> {
        self.face(id, name, enabled)
            .w(px(if self.ui.touch { 44. } else { 28. }))
            .child(Icon::new(icon).with_size(px(ICON)))
    }

    fn act<B: Press>(&self, button: B, enabled: bool, next: Act) -> impl Press + use<B> {
        let (look, count) = (self.look.clone(), self.count);
        button.when(enabled, |s| {
            s.on_click(move |_, _, cx| act(&look, next, count, cx))
        })
    }

    pub(crate) fn close(&self, close: Run, cx: &App) -> impl IntoElement + use<> {
        self.icon(
            "close",
            (crate::locale().image.close, "Esc"),
            IconName::Close,
            true,
        )
        .text_color(self.ui.colors.text)
        .track_focus(
            &self
                .look
                .read(cx)
                .closer
                .clone()
                .tab_index(0)
                .tab_stop(true),
        )
        .on_click(move |_, window, cx| close(window, cx))
    }

    pub(crate) fn previous(&self, at: usize) -> impl IntoElement + use<> {
        let name = (crate::locale().image.previous, "←");
        let button = self.icon("previous", name, IconName::ChevronLeft, at > 0);
        self.act(button, at > 0, Act::Step(-1))
    }

    pub(crate) fn next(&self, at: usize) -> impl IntoElement + use<> {
        let (name, on) = ((crate::locale().image.next, "→"), at + 1 < self.count);
        let button = self.icon("next", name, IconName::ChevronRight, on);
        self.act(button, on, Act::Step(1))
    }

    /// `left` adds a turn to the left. `download` asks for the picture in view.
    pub(crate) fn tools(
        &self,
        left: bool,
        download: Option<Run>,
        more: Vec<AnyElement>,
        cx: &App,
    ) -> impl IntoElement + use<> {
        let colors = self.ui.colors;
        let (at, stage) = {
            let look = self.look.read(cx);
            (look.at, look.stage)
        };
        let ready = stage.ready();
        let rule = || div().mx(px(4.)).w(px(1.)).h(px(16.)).bg(colors.subtle);
        let number = |text: String, widest: String| {
            steady(text, [widest])
                .text_center()
                .text_size(px(13.))
                .line_height(px(21.))
        };
        let place = at + usize::from(self.count > 0);
        let button =
            |id, name, icon, on: bool, next| self.act(self.icon(id, name, icon, on), on, next);
        let percent = match ready {
            true => format!("{:.0}%", stage.scale * 100.),
            false => "—".into(),
        };
        div()
            .id("tools")
            .role(Role::Toolbar)
            .aria_label(crate::locale().image.toolbar)
            .max_w_full()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_center()
            .gap(px(12.))
            .px(px(12.))
            .py(px(8.))
            .rounded(px(4.))
            .bg(colors.overlay)
            .child(
                number(
                    format!("{place} / {}", self.count),
                    format!("{0} / {0}", self.count),
                )
                .font_weight(crate::MEDIUM)
                .text_color(colors.menu_ink()),
            )
            .child(rule())
            .child(button(
                "smaller",
                (crate::locale().image.zoom_out, "-"),
                IconName::ZoomOut,
                ready && stage.scale > stage.least() + 0.001,
                Act::Scale(FURTHER),
            ))
            .child(
                self.act(
                    self.face("percent", (crate::locale().image.fit, "0"), ready)
                        .child(number(percent, "100%".into())),
                    ready,
                    Act::Fit,
                ),
            )
            .child(button(
                "larger",
                (crate::locale().image.zoom_in, "+"),
                IconName::ZoomIn,
                ready && stage.scale < stage.most() - 0.001,
                Act::Scale(CLOSER),
            ))
            .child(rule())
            .child(button(
                "fit",
                (crate::locale().image.fit, "0"),
                IconName::Scan,
                ready,
                Act::Fit,
            ))
            .when(left, |s| {
                let name = (crate::locale().image.rotate_left, "");
                s.child(button(
                    "turn-left",
                    name,
                    IconName::RotateCcw,
                    ready,
                    Act::Turn(-1),
                ))
            })
            .child(button(
                "turn",
                (crate::locale().image.rotate_right, "R"),
                IconName::RotateCw,
                ready,
                Act::Turn(1),
            ))
            .children(download.map(|download| {
                self.icon(
                    "download",
                    (crate::locale().image.download, ""),
                    IconName::Download,
                    ready,
                )
                .when(ready, |s| {
                    s.on_click(move |_, window, cx| download(window, cx))
                })
            }))
            .children(more)
    }
}

/// The row of pictures, in which the one in view is marked.
pub(super) fn thumbnails(
    ui: Controls,
    look: &Entity<Look>,
    images: &[PreviewImage],
    room: f32,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let colors = ui.colors;
    let count = images.len();
    let width = look.update(cx, |look, cx| look.row(images, room, cx));
    let (current, scroll, marked, strip) = {
        let look = look.read(cx);
        let marked = look.marked.clone().tab_index(0).tab_stop(true);
        (look.at, look.scroll.clone(), marked, look.strip.read(cx))
    };
    let drawn = strip::wanted(scroll.offset().x, width, count);
    // The one in view is drawn out of sight too, as it may have the keyboard.
    let apart = (!drawn.contains(&current)).then_some(current);
    let cells: Vec<_> = drawn
        .chain(apart)
        .map(|at| {
            let image = &images[at];
            let (look, marked, on) = (look.clone(), marked.clone(), at == current);
            div()
                .id(("thumbnail", at))
                .test_support()
                .role(Role::Button)
                .aria_label((crate::locale().image.view)(at + 1, &image.label))
                .aria_selected(on)
                .map(|s| match on {
                    true => s.track_focus(&marked),
                    false => s.tab_index(0).tab_stop(false),
                })
                .absolute()
                .top(px(EDGE))
                .left(px(strip::start(at)))
                .w(px(WIDTH))
                .h(px(HEIGHT))
                .rounded(px(4.))
                .cursor_pointer()
                .border_1()
                .border_color(if on { colors.accent } else { colors.subtle })
                .bg(image.background.unwrap_or(colors.faint()))
                .when(on, |s| s.shadow(vec![ring(colors)]))
                .children(strip.get(at, image).map(|small| {
                    img(small)
                        .size_full()
                        .rounded(px(3.))
                        .object_fit(ObjectFit::Cover)
                }))
                .on_click(move |_, window, cx| {
                    act(&look, Act::Show(at), count, cx);
                    marked.focus(window, cx);
                })
        })
        .collect();
    let ends = look.clone();
    div()
        .id("thumbnails")
        .role(Role::Navigation)
        .aria_label(crate::locale().image.list)
        .w(px(width))
        .h(px(HEIGHT + 2. * EDGE))
        .overflow_x_scroll()
        .track_scroll(&scroll)
        .on_key_down(move |event, _, cx| {
            let to = match event.keystroke.key.as_str() {
                "home" => 0,
                "end" => count - 1,
                _ => return,
            };
            cx.stop_propagation();
            act(&ends, Act::Show(to), count, cx);
        })
        .child(
            div()
                .relative()
                .flex_none()
                .w(px(strip::length(count)))
                .h_full()
                .children(cells),
        )
}

fn ring(colors: Colors) -> BoxShadow {
    BoxShadow {
        color: colors.accent.into(),
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(1.),
        inset: false,
    }
}
