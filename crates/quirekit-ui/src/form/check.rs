use super::{Controls, indicator::CheckMark};
use crate::ControlSize;
use gpui_kit::{
    App, ElementId, Pixels, Role, SharedString, TestSupportExt, Window,
    base::{self, CheckboxState},
    div,
    prelude::*,
    px,
};

/// Side of the box, row height, font size and first-line height.
fn metrics(size: ControlSize) -> [Pixels; 4] {
    let (side, line) = match size {
        ControlSize::Xs => (12., 21.),
        ControlSize::Sm => (14., 21.),
        ControlSize::Md => (16., 21.),
        ControlSize::Lg => (18., 22.),
        ControlSize::Xl => (20., 22.),
    };
    [px(side), size.height(), size.font(), px(line)]
}

/// A controlled three-state choice. GPUI handles activation and the accessible mixed state.
#[derive(IntoElement)]
pub struct Checkbox {
    base: base::Checkbox,
    id: ElementId,
    ui: Controls,
    size: ControlSize,
    state: CheckboxState,
    label: SharedString,
    description: Option<SharedString>,
    invalid: bool,
    disabled: bool,
}

impl Controls {
    /// An independent choice. Clicking a mixed state requests `true`.
    pub fn checkbox(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: CheckboxState,
    ) -> Checkbox {
        let id = id.into();
        Checkbox {
            base: base::Checkbox::new(id.clone()).state(state),
            id,
            ui: self,
            size: self.size,
            state,
            label: label.into(),
            description: None,
            invalid: false,
            disabled: false,
        }
    }

    /// One shared error belongs to the heading. Children keep their individual states.
    pub fn checkbox_group(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        error: Option<SharedString>,
    ) -> impl IntoElement + ParentElement + Styled {
        let label = label.into();
        let (text, color) = match error {
            Some(message) => (
                crate::locale().said(&label, &message).into(),
                self.colors.choice.danger,
            ),
            None => (label, self.colors.menu_ink()),
        };
        div()
            .id(id)
            .test_support()
            .role(Role::Group)
            .aria_label(text.clone())
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .font_weight(crate::MEDIUM)
                    .text_size(self.font_size())
                    .text_color(color)
                    .child(text),
            )
    }
}

impl Checkbox {
    /// Show it as unavailable and ignore input.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Change the box and its label together. Touch rows still reserve their full target.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Supporting text below the label.
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Emphasize the description, falling back to the label when there is no description.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Receives the next value. The host decides whether to keep it.
    pub fn on_change(mut self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.base = self.base.on_change(move |state, _, window, cx| {
            change(&(state == CheckboxState::Checked), window, cx)
        });
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let palette = ui.colors.choice;
        let tone = |emphasis, normal| {
            if self.disabled {
                palette.disabled_text
            } else if self.invalid && emphasis {
                palette.danger
            } else {
                normal
            }
        };
        let name = match &self.description {
            Some(description) => crate::locale().said(&self.label, description).into(),
            None => self.label.clone(),
        };
        let text = div()
            .flex()
            .flex_col()
            .min_w_0()
            .gap(px(2.))
            .child(
                div()
                    .text_color(tone(self.description.is_none(), ui.colors.text))
                    .font_weight(crate::MEDIUM)
                    .child(self.label),
            )
            .when_some(self.description, |s, description| {
                s.child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(20.))
                        .text_color(tone(true, ui.colors.aside()))
                        .child(description),
                )
            });
        // Align the box with the first line, even with a wrapped label or validation help.
        let [side, row, font, line] = metrics(self.size);
        let (row, font, line) = if ui.touch {
            (row.max(ui.height()), ui.font_size(), px(22.))
        } else {
            (row, font, line)
        };
        let mark = ui.check_mark(
            CheckMark {
                id: self.id,
                state: self.state,
                side,
                disabled: self.disabled,
            },
            window,
            cx,
        );
        self.base
            .accessibility_label(name)
            .disabled(self.disabled)
            .group("choice")
            .flex()
            .items_start()
            .min_h(row)
            .py((row - line) / 2.)
            // Room for the focus ring, taken from the gap around the control.
            .mx(px(-4.))
            .px(px(4.))
            .when(ui.touch, |s| s.min_w(ui.height()))
            .gap(px(8.))
            .text_size(font)
            .line_height(line)
            .rounded(px(4.))
            .when(self.disabled, |s| s.cursor_not_allowed())
            .when(!self.disabled, |s| {
                s.cursor_pointer()
                    .focus_visible(|s| s.shadow(ui.colors.inner_ring()))
            })
            .child(div().flex_none().mt((line - side) / 2.).child(mark))
            .child(text)
    }
}
