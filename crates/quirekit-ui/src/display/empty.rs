use crate::{ControlSize, Controls, IconName, Tone};
use gpui_kit::{
    AnyElement, App, FontWeight, SharedString, Window,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};

/// What to do next when a list has no content, or when a task has finished.
#[derive(IntoElement)]
pub struct Empty {
    ui: Controls,
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<IconName>,
    tone: Tone,
    actions: Vec<AnyElement>,
}

impl Controls {
    /// An empty place. Use `.tone(...)` to report the result of a task instead.
    pub fn empty(self, title: impl Into<SharedString>) -> Empty {
        Empty {
            ui: self,
            title: title.into(),
            description: None,
            icon: None,
            tone: Tone::Neutral,
            actions: Vec::new(),
        }
    }
}

impl Empty {
    setters! {
        /// What to do next.
        maybe description: SharedString;
        /// The icon above the title.
        some icon: IconName;
        /// The meaning its color carries.
        value tone: Tone;
    }

    /// A button that helps, such as one that adds something.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
}

impl RenderOnce for Empty {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let tone = colors.tone(self.tone);
        let neutral = self.tone == Tone::Neutral;
        let large = self.ui.size >= ControlSize::Lg;
        // An empty place shows a plain symbol. A result shows its tone in a circle.
        let side = px(if large { 48. } else { 40. });
        let icon = self.icon.unwrap_or(if neutral {
            IconName::File
        } else {
            self.tone.icon()
        });
        let medal = div()
            .size(side)
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .map(|s| {
                if neutral {
                    s.text_color(colors.aside())
                } else {
                    s.bg(tone.soft).text_color(tone.solid)
                }
            })
            .child(Icon::new(icon).with_size(if neutral { side * 0.8 } else { side * 0.5 }));
        let (title, line) = match (neutral, large) {
            (true, _) => (14., 22.),
            (false, false) => (16., 24.),
            (false, true) => (20., 28.),
        };
        div()
            .flex()
            .flex_col()
            .items_center()
            .w_full()
            .px(px(24.))
            .py(px(16.))
            .text_center()
            .child(medal)
            .child(
                div()
                    .mt(px(12.))
                    .text_size(px(title))
                    .line_height(px(line))
                    .map(|s| {
                        if neutral {
                            s.text_color(colors.menu_ink())
                        } else {
                            s.font_weight(FontWeight::SEMIBOLD)
                        }
                    })
                    .child(self.title),
            )
            .when_some(self.description, |s, text| {
                s.child(
                    div()
                        .mt(px(6.))
                        .max_w(px(384.))
                        .text_size(px(13.))
                        .line_height(px(21.))
                        .text_color(colors.muted)
                        .child(text),
                )
            })
            .when(!self.actions.is_empty(), |s| {
                s.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .justify_center()
                        .gap(px(6.))
                        .mt(px(12.))
                        .children(self.actions),
                )
            })
    }
}
