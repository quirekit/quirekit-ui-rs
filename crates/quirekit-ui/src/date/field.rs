//! The field itself. A press anywhere on it opens the panel.
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, Role, SharedString, TestSupportExt, Window,
    base::{SelectableText, actions::Cancel},
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};

use super::{panel::panel, state::DateFieldState};
use crate::{
    Controls, IconName, Tone,
    overlay::{appear, beside, measure},
};

/// Shows a date, a time or both, which are chosen in a panel.
#[derive(IntoElement)]
pub struct DateField {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    state: Entity<DateFieldState>,
    clearable: bool,
    disabled: bool,
    read_only: bool,
    invalid: bool,
}

impl Controls {
    /// The state decides what the field asks for. Subscribe to it for changes.
    pub fn date_field(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<DateFieldState>,
    ) -> DateField {
        DateField {
            ui: self,
            id: id.into(),
            label: label.into(),
            state: state.clone(),
            clearable: false,
            disabled: false,
            read_only: false,
            invalid: false,
        }
    }
}

impl DateField {
    setters! {
        /// Show a button that empties the field.
        flag clearable;
        /// Show it as unavailable and ignore input.
        value disabled: bool;
        /// Keep the value visible and selectable without letting it change.
        value read_only: bool;
        /// Mark a value that cannot be used; the field around it says why.
        value invalid: bool;
    }
}

impl RenderOnce for DateField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (ui, state) = (self.ui, self.state.clone());
        let (colors, choice) = (ui.colors, ui.colors.choice);
        let now = state.read(cx);
        let (disabled, still) = (self.disabled, self.disabled || self.read_only);
        let (open, bounds, focus) = (now.open && !still, now.bounds, now.focus.clone());
        let range = now.is_range();
        let focused = focus.iter().position(|focus| focus.is_focused(window));
        let edge = if disabled {
            choice.disabled_edge
        } else if self.invalid || now.is_invalid() {
            colors.tone(Tone::Danger).edge
        } else if focused.is_some() {
            colors.accent
        } else if open {
            choice.strong
        } else {
            colors.outline
        };
        let marked = match open {
            true => Some(state.update(cx, |state, cx| state.asked(cx))),
            false => focused.filter(|_| window.last_input_was_keyboard()),
        }
        .filter(|_| range);
        let ends = self.ends(still, marked, cx);
        let (pressed, keyed) = (state.clone(), state.clone());
        let frame = div()
            .id("frame")
            .test_support()
            .map(|s| match range {
                true => s.role(Role::Group),
                false => s.role(Role::ComboBox).aria_expanded(open),
            })
            .aria_label(self.label.clone())
            .relative()
            .flex()
            .items_center()
            .gap(px(6.))
            .w_full()
            .h(ui.height())
            .px(ui.inset())
            .rounded(ui.radius())
            .border_1()
            .border_color(edge)
            .bg(if disabled {
                choice.disabled_surface
            } else {
                choice.page
            })
            .text_size(ui.font_size())
            .when(!range && !disabled, |s| s.track_focus(&focus[0]))
            .map(|s| match still {
                true => s.when(disabled, |s| s.cursor_not_allowed()),
                false => s
                    .cursor_pointer()
                    .on_click(move |_, window, cx| {
                        pressed.update(cx, |state, cx| state.press(None, window, cx));
                    })
                    .on_key_down(move |event, window, cx| {
                        if !open && event.keystroke.key == "down" {
                            let end = focused.filter(|_| range);
                            keyed.update(cx, |state, cx| state.press(end, window, cx));
                            cx.stop_propagation();
                        }
                    }),
            })
            .children(ends)
            .when(!still, |s| s.child(self.symbols(cx)))
            .child(measure({
                let state = state.clone();
                move |bounds, cx| state.update(cx, |state, _| state.bounds = bounds)
            }));
        let popup = open.then(|| {
            let (away, escaped) = (state.clone(), state.clone());
            let content = panel(ui, &state, cx)
                .key_context("PopoverContent")
                .on_action(move |_: &Cancel, window, cx| {
                    escaped.update(cx, |state, cx| state.show(false, window, cx));
                })
                .on_mouse_down_out(move |event, _, cx| {
                    // A press on the field closes the panel or turns it to the other end.
                    if !away.read(cx).bounds.contains(&event.position) {
                        away.update(cx, |state, cx| state.leave(cx));
                    }
                });
            beside(bounds, appear(content, "panel-enter", cx))
        });
        div()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(self.label)
            .w_full()
            .min_w_0()
            .when(open, |s| {
                s.on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape" {
                        state.update(cx, |state, cx| state.show(false, window, cx));
                        cx.stop_propagation();
                    }
                })
            })
            .child(frame)
            .children(popup)
    }
}

impl DateField {
    /// One text, or two with an arrow between them. `marked` is the end that the
    /// next choice changes.
    fn ends(&self, still: bool, marked: Option<usize>, cx: &App) -> Vec<AnyElement> {
        let (ui, now) = (self.ui, self.state.read(cx));
        let (colors, choice) = (ui.colors, ui.colors.choice);
        let mut parts = Vec::new();
        for at in 0..=usize::from(now.is_range()) {
            let name = match (now.is_range(), at) {
                (false, _) => self.label.clone(),
                (true, 0) => crate::locale()
                    .said(&self.label, crate::locale().common.start)
                    .into(),
                (true, _) => crate::locale()
                    .said(&self.label, crate::locale().common.end)
                    .into(),
            };
            if at > 0 {
                parts.push(
                    Icon::new(IconName::ArrowRight)
                        .with_size(px(12.))
                        .flex_none()
                        .text_color(match self.disabled {
                            true => choice.disabled_text,
                            false => colors.aside(),
                        })
                        .into_any_element(),
                );
            }
            let text = now.text(at, cx);
            let ink = match (&text, self.disabled) {
                (Some(_), true) => choice.disabled_input(),
                (None, true) => choice.disabled_text,
                (Some(_), false) => colors.text,
                (None, false) => colors.muted,
            };
            let state = self.state.clone();
            let shown = match text.clone() {
                Some(text) if self.read_only && !self.disabled => div()
                    .max_w_full()
                    .cursor_text()
                    .child(SelectableText::new(("text", at), text)),
                text => div().child(text.unwrap_or_else(|| now.format.placeholder())),
            };
            parts.push(
                div()
                    .id(("end", at))
                    .test_support()
                    .map(|s| match now.is_range() {
                        true => s
                            .role(Role::ComboBox)
                            .aria_expanded(now.open && marked == Some(at)),
                        false => s.role(Role::Label),
                    })
                    .aria_label(name)
                    .aria_value(text.unwrap_or_default())
                    .relative()
                    .flex()
                    .flex_1()
                    .items_center()
                    .min_w_0()
                    .h_full()
                    .text_color(ink)
                    .child(shown.min_w_0().truncate())
                    .when(now.is_range() && !self.disabled, |s| {
                        s.track_focus(&now.focus[at])
                    })
                    .when(!still && now.is_range(), |s| {
                        s.on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            state.update(cx, |state, cx| state.press(Some(at), window, cx));
                        })
                    })
                    .when(marked == Some(at), |s| {
                        s.child(
                            div()
                                .absolute()
                                .bottom_0()
                                .left_0()
                                .right_0()
                                .h(px(2.))
                                .bg(colors.accent),
                        )
                    })
                    .into_any_element(),
            );
        }
        parts
    }

    fn symbols(&self, cx: &App) -> Div {
        let ui = self.ui;
        let now = self.state.read(cx);
        let icon = match now.format.has_date() {
            true => IconName::Calendar,
            false => IconName::Clock,
        };
        let clearer = self.state.clone();
        let clear = (!now.is_empty()).then_some(move |window: &mut Window, cx: &mut App| {
            clearer.update(cx, |state, cx| state.clear(window, cx));
        });
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.))
            .when(self.clearable, |s| {
                s.child(ui.clear_button((crate::locale().common.clear)(&self.label), clear))
            })
            .child(
                Icon::new(icon)
                    .with_size(px(16.))
                    .text_color(ui.colors.aside()),
            )
    }
}
