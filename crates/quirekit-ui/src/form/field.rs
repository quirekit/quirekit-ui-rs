use super::Controls;
use crate::{Spinner, SpinnerSize};
use gpui_kit::{
    AnyElement, App, FocusHandle, Role, SharedString, TestSupportExt, Window, div, prelude::*, px,
};

/// A control under its name, with an optional explanation below.
#[derive(IntoElement)]
pub struct Field {
    ui: Controls,
    label: SharedString,
    description: Option<SharedString>,
    pub(super) error: Option<SharedString>,
    pub(super) busy: bool,
    pub(super) required: bool,
    pub(super) disabled: bool,
    meta: Option<AnyElement>,
    /// Holds the keyboard while it is inside.
    pub(super) focus: Option<FocusHandle>,
    content: Vec<AnyElement>,
}

impl Controls {
    /// The label is for reading; the control inside names itself.
    pub fn field(self, label: impl Into<SharedString>) -> Field {
        Field {
            ui: self,
            label: label.into(),
            description: None,
            error: None,
            busy: false,
            required: false,
            disabled: false,
            meta: None,
            focus: None,
            content: Vec::new(),
        }
    }
}

impl Field {
    setters! {
        /// Supporting text below the label.
        maybe description: SharedString;
        /// Say what is wrong with the value, in place of the description.
        maybe error: SharedString;
        /// Say that the value is being checked or saved, unless it is wrong.
        value busy: bool;
        /// Mark the label. The host still validates the value.
        value required: bool;
        /// Draw the label as unavailable.
        value disabled: bool;
    }

    /// A short note or a button at the end of the label.
    pub fn meta(mut self, meta: impl IntoElement) -> Self {
        self.meta = Some(meta.into_any_element());
        self
    }
}

impl ParentElement for Field {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl RenderOnce for Field {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let label = div()
            .flex()
            .gap(px(3.))
            .text_size(ui.font_size())
            .line_height(px(21.))
            .font_weight(crate::MEDIUM)
            .text_color(if self.disabled {
                ui.colors.choice.disabled_text
            } else {
                ui.colors.menu_ink()
            })
            .child(self.label)
            .when(self.required, |s| {
                s.child(div().text_color(ui.colors.error).child("*"))
            });
        div()
            .when_some(self.focus, |s, focus| s.track_focus(&focus))
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .gap(px(6.))
            .child(match self.meta {
                Some(meta) => div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(6.))
                    .child(label)
                    .child(ui.note_around(meta)),
                None => label,
            })
            .children(self.content)
            .children(match self.error {
                Some(text) => Some(ui.alert_note(text)),
                None if self.busy => Some(
                    div()
                        .id("field-busy")
                        .test_support()
                        .role(Role::Status)
                        .aria_label(crate::locale().common.updating)
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            Spinner::new(crate::locale().common.updating, ui.colors)
                                .size(SpinnerSize::Tiny)
                                .color(ui.colors.muted),
                        )
                        .child(
                            ui.note(crate::locale().common.updating)
                                .text_color(ui.colors.menu_ink()),
                        )
                        .into_any_element(),
                ),
                None => self
                    .description
                    .map(|text| ui.note(text).into_any_element()),
            })
    }
}
