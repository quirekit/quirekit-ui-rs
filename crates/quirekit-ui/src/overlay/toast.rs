use crate::{Colors, Tone};
use gpui_kit::{
    App, SharedString, Window,
    component::{Icon, Sizable, WindowExt, notification::Notification},
    div,
    prelude::*,
    px,
};

/// A short result that leaves on its own. Use an alert for anything that needs an answer.
pub struct Toast {
    title: SharedString,
    description: Option<SharedString>,
    tone: Tone,
    pinned: bool,
}

impl Toast {
    /// A message with a title.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            tone: Tone::Neutral,
            pinned: false,
        }
    }

    setters! {
        /// Text below the title.
        maybe description: SharedString;
        /// The meaning its color carries.
        value tone: Tone;
        /// Stay until it is closed.
        flag pinned;
    }

    /// The window must use `gpui_kit::base::Root`, which stacks the messages.
    pub fn show(self, window: &mut Window, cx: &mut App) {
        let Self {
            title,
            description,
            tone,
            pinned,
        } = self;
        let note = Notification::new()
            .autohide(!pinned)
            .content(move |_, _, cx| {
                let colors = Colors::current(cx);
                let mark = colors.tone(tone);
                div()
                    .flex()
                    .gap(px(12.))
                    .pr(px(20.))
                    .text_size(px(14.))
                    .line_height(px(22.))
                    .text_color(colors.text)
                    .child(div().h(px(22.)).flex().items_center().child(
                        Icon::new(tone.icon()).with_size(px(20.)).text_color(
                            if tone == Tone::Neutral {
                                colors.aside()
                            } else {
                                mark.text
                            },
                        ),
                    ))
                    .child(
                        div()
                            .min_w_0()
                            .child(div().font_weight(crate::MEDIUM).child(title.clone()))
                            .children(description.clone().map(|text| {
                                div().pt(px(2.)).text_color(colors.menu_ink()).child(text)
                            })),
                    )
                    .into_any_element()
            });
        window.push_notification(note, cx);
    }
}
