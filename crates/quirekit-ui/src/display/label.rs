use super::Run;
use crate::{ControlSize, Controls, Fill, IconName, Tone, tool_button};
use gpui_kit::{
    App, Div, ElementId, SharedString, Window,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

/// A count or a short status. It never receives focus.
#[derive(IntoElement)]
pub struct Badge {
    ui: Controls,
    text: SharedString,
    tone: Tone,
    fill: Fill,
    dot: bool,
}

/// A removable or plain keyword.
#[derive(IntoElement)]
pub struct Tag {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    tone: Tone,
    fill: Fill,
    icon: Option<IconName>,
    pill: bool,
    close: Option<Run>,
}

impl Controls {
    /// A short status.
    pub fn badge(self, text: impl Into<SharedString>) -> Badge {
        Badge {
            ui: self,
            text: text.into(),
            tone: Tone::Neutral,
            fill: Fill::Soft,
            dot: false,
        }
    }

    /// Numbers above the limit read as `99+`.
    pub fn count(self, value: usize, limit: usize) -> Badge {
        let text = if value > limit {
            format!("{limit}+")
        } else {
            value.to_string()
        };
        self.badge(text).tone(Tone::Danger).fill(Fill::Solid)
    }

    /// A label that can be removed or pressed.
    pub fn tag(self, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Tag {
        Tag {
            ui: self,
            id: id.into(),
            label: label.into(),
            tone: Tone::Neutral,
            fill: Fill::Soft,
            icon: None,
            pill: false,
            close: None,
        }
    }

    /// A key cap. Write one cap per key, such as `["⌘", "K"]`.
    pub fn kbd(self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Div {
        let colors = self.colors;
        let small = self.size <= ControlSize::Sm;
        let side = px(if small { 20. } else { 22. });
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(3.))
            .children(keys.into_iter().map(move |key| {
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .min_w(side)
                    .h(side)
                    .px(px(if small { 4. } else { 6. }))
                    .rounded(px(4.))
                    .border_1()
                    .border_color(colors.line)
                    .bg(colors.faint())
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(colors.menu_ink())
                    .child(key.into())
            }))
    }
}

impl Badge {
    setters! {
        /// The meaning its color carries.
        value tone: Tone;
        /// How strongly the tone is painted.
        value fill: Fill;
        /// Lead with a colored dot, for a status that is read together with its text.
        flag dot;
    }
}

impl Tag {
    setters! {
        /// The meaning its color carries.
        value tone: Tone;
        /// How strongly the tone is painted.
        value fill: Fill;
        /// The icon beside the label.
        some icon: IconName;
        /// Round the ends.
        flag pill;
    }

    /// Add a button that asks the host to remove the tag.
    pub fn on_close(mut self, close: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.close = Some(Rc::new(close));
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let tone = self.ui.colors.tone(self.tone);
        let (face, ink, edge) = tone.mark(self.fill);
        let height = px(match self.ui.size {
            ControlSize::Xs => 16.,
            ControlSize::Sm | ControlSize::Md => 18.,
            _ => 20.,
        });
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(5.))
            .h(height)
            .min_w(height)
            .px(px(if self.dot { 7. } else { 4. }))
            .rounded_full()
            .text_size(px(if height > px(18.) { 13. } else { 12. }))
            .line_height(height)
            .text_color(ink)
            .when_some(face, |s, face| s.bg(face))
            .when_some(edge, |s, edge| s.border_1().border_color(edge))
            .when(self.dot, |s| {
                s.child(div().flex_none().size(px(6.)).rounded_full().bg(
                    if self.fill == Fill::Solid {
                        ink
                    } else {
                        tone.solid
                    },
                ))
            })
            .child(self.text)
    }
}

impl RenderOnce for Tag {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let (face, ink, edge) = colors.tone(self.tone).mark(self.fill);
        // A neutral tag is fainter than a neutral control.
        let neutral = self.tone == Tone::Neutral && self.fill != Fill::Solid;
        let face = face.map(|face| if neutral { colors.faint() } else { face });
        let edge = edge.map(|edge| if neutral { colors.line } else { edge });
        let (height, pad, font, line) = match self.ui.size {
            ControlSize::Xs => (16., 5., 11., 14.),
            ControlSize::Sm | ControlSize::Md => (20., 7., 12., 18.),
            _ => (24., 9., 13., 22.),
        };
        let (height, pad) = (px(height), px(pad));
        let mark = (px(line) - px(4.)).min(px(16.));
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.))
            .h(height)
            .max_w_full()
            .pl(pad)
            .pr(if self.close.is_some() { px(2.) } else { pad })
            .rounded(if self.pill { px(999.) } else { px(4.) })
            .text_size(px(font))
            .line_height(px(line))
            .text_color(ink)
            .when_some(face, |s, face| s.bg(face))
            .when_some(edge, |s, edge| s.border_1().border_color(edge))
            .children(
                self.icon
                    .map(|icon| Icon::new(icon).with_size(mark).flex_none()),
            )
            .child(div().min_w_0().truncate().child(self.label.clone()))
            .when_some(self.close, |s, close| {
                s.child(
                    tool_button(
                        self.id,
                        (crate::locale().common.remove)(&self.label),
                        IconName::Close,
                    )
                    .size(height - px(4.))
                    .xsmall_icon()
                    .text_color(ink)
                    .on_click(move |_, window, cx| close(window, cx)),
                )
            })
    }
}
