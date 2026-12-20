use crate::Colors;
use gpui_kit::{
    AnyView, App, AppContext, Context, Render, Role, SharedString, TestSupportExt, Window, div,
    prelude::*, px,
};

/// A short name for an unlabeled control, with an optional keyboard shortcut.
#[derive(Clone)]
pub struct Tooltip {
    text: SharedString,
    shortcut: Option<SharedString>,
}

impl Tooltip {
    /// A hint with one text.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            shortcut: None,
        }
    }

    /// Display text only. The host still binds the key.
    pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }

    /// Pass the result to `.tooltip(...)` on any GPUI element that has an id.
    pub fn build(self) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        move |_, cx| cx.new(|_| self.clone()).into()
    }
}

impl<T: Into<SharedString>> From<T> for Tooltip {
    fn from(text: T) -> Self {
        Self::new(text)
    }
}

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::current(cx);
        // GPUI places this view at the pointer. Leave room for the arrow itself.
        div().pt(px(16.)).pl(px(4.)).child(
            div()
                .id("tooltip")
                .test_support()
                .role(Role::Tooltip)
                .aria_label(self.text.clone())
                .flex()
                .gap(px(8.))
                .max_w(px(280.))
                .px(px(7.))
                .py(px(3.))
                .rounded(px(5.))
                .bg(colors.tip)
                .text_color(colors.tip_text)
                .text_size(px(12.))
                .line_height(px(18.))
                .shadow(super::shadows(colors, false))
                .child(div().min_w_0().child(self.text.clone()))
                .when_some(self.shortcut.clone(), |tip, keys| {
                    tip.child(div().flex_none().opacity(0.72).child(keys))
                }),
        )
    }
}
