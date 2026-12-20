use crate::{ButtonKind, ControlSize, Controls, IconName};
use gpui_kit::{App, ElementId, SharedString, Window, prelude::*};
use std::time::Duration;

/// How long the button shows that it has copied.
const COPIED: Duration = Duration::from_millis(1500);

/// Copies a text and says so for a moment.
#[derive(IntoElement)]
pub struct CopyButton {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    text: SharedString,
}

impl Controls {
    /// A button that copies `text` and shows that it did.
    pub fn copy_button(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        text: impl Into<SharedString>,
    ) -> CopyButton {
        CopyButton {
            ui: self,
            id: id.into(),
            label: label.into(),
            text: text.into(),
        }
    }
}

impl RenderOnce for CopyButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Counts presses, so that a later press starts its own wait.
        let copied = window.use_keyed_state((self.id.clone(), "copied"), cx, |_, _| 0u32);
        let (label, icon) = match *copied.read(cx) {
            0 => (self.label, IconName::Copy),
            _ => (crate::locale().value.copied.into(), IconName::Check),
        };
        self.ui
            .sized(ControlSize::Xs)
            .icon_button(self.id, label, icon, ButtonKind::Ghost)
            .text_color(self.ui.colors.menu_ink())
            .on_click(move |_, window, cx| {
                let copied = copied.clone();
                crate::copy_text(self.text.to_string(), window, cx, move |_, cx| {
                    let press = copied.update(cx, |copied, cx| {
                        *copied = copied.wrapping_add(1).max(1);
                        cx.notify();
                        *copied
                    });
                    let copied = copied.downgrade();
                    cx.spawn(async move |cx| {
                        cx.background_executor().timer(COPIED).await;
                        let _ = copied.update(cx, |copied, cx| {
                            if *copied == press {
                                *copied = 0;
                                cx.notify();
                            }
                        });
                    })
                    .detach();
                });
            })
    }
}
