use crate::{Controls, IconName, Tone, overlay::measure};
use gpui_kit::{
    App, Entity, Focusable, SharedString, TestSupportExt, Window, base,
    component::{
        Disableable, Icon, Sizable,
        input::{Input, InputState, OtpInput, OtpState},
    },
    div,
    prelude::*,
    px,
};

/// Width of a step button under a finger, and what the number keeps beside two.
const TOUCH_STEP: f32 = 44.;
const TOUCH_TEXT: f32 = 56.;

/// A typed number with step buttons. Bounds and step belong to the `InputState`.
#[derive(IntoElement)]
pub struct NumberField {
    ui: Controls,
    label: SharedString,
    state: Entity<InputState>,
    prefix: Option<SharedString>,
    suffix: Option<SharedString>,
    plain: bool,
    disabled: bool,
    invalid: bool,
}

/// One box per character of a short code.
#[derive(IntoElement)]
pub struct PinField {
    ui: Controls,
    state: Entity<OtpState>,
    groups: usize,
    disabled: bool,
}

impl Controls {
    /// A field for a number, named by `label`.
    pub fn number_input(
        self,
        label: impl Into<SharedString>,
        state: &Entity<InputState>,
    ) -> NumberField {
        NumberField {
            ui: self,
            label: label.into(),
            state: state.clone(),
            prefix: None,
            suffix: None,
            plain: false,
            disabled: false,
            invalid: false,
        }
    }

    /// The length and the mask belong to the `OtpState`.
    pub fn pin_input(self, state: &Entity<OtpState>) -> PinField {
        PinField {
            ui: self,
            state: state.clone(),
            groups: 1,
            disabled: false,
        }
    }
}

impl NumberField {
    setters! {
        /// Text before the number. It is not part of the value.
        maybe prefix: SharedString;
        /// Text after the number. It is not part of the value.
        maybe suffix: SharedString;
        /// Hide the step buttons. Arrow keys still change the value.
        flag plain;
        /// Show it as unavailable and ignore input.
        value disabled: bool;
        /// Mark a number that cannot be used; the field around it says why.
        value invalid: bool;
    }
}

impl PinField {
    setters! {
        /// Split the boxes, such as two groups of three.
        value groups: usize;
        /// Show it as unavailable and ignore input.
        value disabled: bool;
    }
}

impl RenderOnce for NumberField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        let choice = colors.choice;
        let disabled = self.disabled;
        let focused = !disabled && self.state.read(cx).focus_handle(cx).is_focused(window);
        let edge = if disabled {
            choice.disabled_edge
        } else if self.invalid {
            colors.tone(Tone::Danger).edge
        } else if focused {
            colors.accent
        } else {
            colors.outline
        };
        let ink = if disabled {
            choice.disabled_input()
        } else {
            colors.aside()
        };
        let stepper = !self.plain && !disabled;
        // Under a finger the buttons stand side by side, unless the field is
        // too narrow for both.
        let width = window.use_keyed_state(("number-width", self.state.entity_id()), cx, |_, _| {
            TOUCH_TEXT + 2. * TOUCH_STEP
        });
        let each = ((*width.read(cx) - TOUCH_TEXT) / 2.).min(TOUCH_STEP);
        let beside = (ui.touch && each >= TOUCH_STEP - 16.).then_some(px(each));
        // What the buttons lie over at the end.
        let covered = match beside {
            _ if !stepper => px(0.),
            Some(each) => each * 2. - ui.inset(),
            None if ui.touch => px(20.),
            None if self.suffix.is_some() => px(14.),
            None => px(0.),
        };
        let aside = |text: SharedString| div().flex_none().text_color(ink).child(text);
        let input = Input::new(&self.state)
            .appearance(false)
            .disabled(disabled)
            .map(|s| if ui.touch { s.large() } else { s.small() })
            .h_full()
            .px(ui.inset())
            .when(!ui.touch, |s| s.text_size(ui.font_size()))
            .map(|s| match disabled {
                true => s.cursor_not_allowed().text_color(choice.disabled_input()),
                false => s.cursor_text(),
            })
            .when_some(self.prefix, |s, text| s.prefix(aside(text)))
            .map(|s| {
                // Keeps the text and the unit clear of what lies over the end.
                let unit = self.suffix.map(aside);
                match unit.is_some() || covered > px(0.) {
                    true => s.suffix(div().flex_none().mr(covered).children(unit)),
                    false => s,
                }
            });
        let half = (ui.height() - px(6.)) / 2.;
        let step = move |button: base::Button, up: bool| {
            let (name, icon, sign) = if up {
                (
                    crate::locale().value.increase,
                    IconName::ChevronUp,
                    IconName::Plus,
                )
            } else {
                (
                    crate::locale().value.decrease,
                    IconName::ChevronDown,
                    IconName::Minus,
                )
            };
            // The slot that holds both buttons has no width of its own, so they
            // lie over the end of the text.
            let button = button
                .accessibility_label(name)
                .absolute()
                .flex()
                .items_center()
                .justify_center()
                .text_color(colors.aside())
                .cursor_pointer()
                .hover(move |s| s.bg(colors.overlay_hover).text_color(colors.text))
                .styles(move |styles| {
                    styles
                        .disabled(move |s| s.text_color(choice.disabled_text).cursor_not_allowed())
                });
            if let Some(each) = beside {
                return button
                    .right(if up { px(0.) } else { each })
                    .top_0()
                    .bottom_0()
                    .w(each)
                    .rounded(ui.radius())
                    .child(Icon::new(sign).with_size(ui.size.icon()));
            }
            button
                .right(px(2.))
                .top(px(2.) + if up { px(0.) } else { half })
                .w(px(if ui.touch { 28. } else { 16. }))
                .h(half)
                .overflow_hidden()
                .border_1()
                .map(|s| {
                    if up {
                        s.rounded_t(px(4.))
                    } else {
                        s.rounded_b(px(4.)).border_t_0()
                    }
                })
                .border_color(choice.disabled_edge)
                .bg(colors.overlay)
                .when(!focused && !ui.touch, |s| {
                    s.opacity(0.).group_hover("number", |s| s.opacity(1.))
                })
                .child(Icon::new(icon).with_size(px(12.)))
        };
        div()
            .group("number")
            .w_full()
            .flex_1()
            .min_w_0()
            .h(ui.height())
            .rounded(ui.radius())
            .border_1()
            .border_color(edge)
            .bg(if disabled {
                choice.disabled_surface
            } else {
                choice.page
            })
            .child(
                base::NumberInput::new(&self.state)
                    .accessibility_label(self.label)
                    .controls_right()
                    .stepper(stepper)
                    .disabled(disabled)
                    .increment_button(move |button| step(button, true))
                    .decrement_button(move |button| step(button, false))
                    .size_full()
                    .input(input),
            )
            .when(ui.touch, |s| {
                s.relative().child(measure(move |bounds, cx| {
                    let now = f32::from(bounds.size.width);
                    if *width.read(cx) != now {
                        width.update(cx, |width, cx| {
                            *width = now;
                            cx.notify();
                        });
                    }
                }))
            })
    }
}

impl RenderOnce for PinField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let boxes = OtpInput::new(&self.state)
            .groups(self.groups)
            .with_size(self.ui.height())
            .disabled(self.disabled);
        div().flex().child(
            div()
                .id("boxes")
                .test_support()
                .flex_none()
                .map(|s| match self.disabled {
                    true => s.cursor_not_allowed(),
                    false => s.cursor_text(),
                })
                .child(boxes),
        )
    }
}
