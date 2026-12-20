use super::Controls;
use crate::IconName;
use crate::theme::mix;
use gpui_kit::{
    App, Div, ElementId, Pixels, TestSupportExt, Window,
    base::{CheckboxState, motion::transition},
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};
use std::time::Duration;

/// The state and availability painted by a checkbox. Validation is displayed by its label.
pub(crate) struct CheckMark {
    pub id: ElementId,
    pub state: CheckboxState,
    pub side: Pixels,
    pub disabled: bool,
}

impl Controls {
    pub(super) fn radio_mark(self, side: Pixels, on: bool, disabled: bool) -> impl IntoElement {
        let colors = self.colors.choice;
        let (edge, face, ink) = if disabled {
            (
                colors.disabled_edge,
                colors.disabled_surface,
                colors.disabled_text,
            )
        } else if on {
            (colors.action, colors.page, colors.action)
        } else {
            (colors.edge(), colors.page, colors.action)
        };
        div()
            .id("indicator")
            .test_support()
            .flex_none()
            .size(side)
            .flex()
            .items_center()
            .justify_center()
            .bg(face)
            .border_1()
            .border_color(edge)
            .when(!disabled && !on, |s| {
                s.group_hover("choice", move |s| s.border_color(colors.strong))
            })
            .rounded_full()
            .p(px(2.))
            .when(on, |s| {
                // The 1px edge and 2px inset leave a 10px dot in a 16px ring.
                s.child(
                    div()
                        .id("dot")
                        .test_support()
                        .size_full()
                        .rounded_full()
                        .bg(ink),
                )
            })
    }

    /// The check and the mixed bar share one cell and cross-fade, so the box never moves.
    pub(crate) fn check_mark(
        self,
        mark: CheckMark,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let CheckMark {
            id,
            state,
            side,
            disabled,
        } = mark;
        let colors = self.colors.choice;
        // A state restored while the control is disabled should not draw attention.
        let duration = if disabled {
            Duration::ZERO
        } else {
            crate::motion::FEEDBACK
        };
        let mut follow = |part: &'static str, on: bool| {
            let motion = crate::motion::transition(duration);
            transition(
                (id.clone(), part),
                if on { 1f32 } else { 0. },
                motion,
                window,
                cx,
            )
        };
        let selected = state != CheckboxState::Unchecked;
        let fill = follow("fill", selected);
        let check = follow("check", state == CheckboxState::Checked);
        let mixed = follow("mixed", state == CheckboxState::Indeterminate);
        let (edge, face, ink) = if disabled {
            (
                colors.disabled_edge,
                colors.disabled_surface,
                colors.disabled_text,
            )
        } else {
            (
                mix(colors.edge(), colors.action, fill),
                mix(colors.page, colors.action, fill),
                colors.inverse,
            )
        };
        let scale = |progress: f32| 0.75 + 0.25 * progress;
        let cell = || -> Div {
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
        };
        div()
            .id("indicator")
            .test_support()
            .relative()
            .flex_none()
            .size(side)
            .rounded(px(4.))
            .bg(face)
            .border_1()
            .border_color(edge)
            .when(!disabled && !selected, |s| {
                s.group_hover("choice", move |s| s.border_color(colors.strong))
            })
            .when(check > 0., |s| {
                s.child(
                    cell().opacity(check).child(
                        Icon::new(IconName::Check)
                            .with_size((side - px(2.)) * scale(check))
                            .text_color(ink),
                    ),
                )
            })
            .when(mixed > 0., |s| {
                s.child(
                    cell().opacity(mixed).child(
                        div()
                            .id("mixed")
                            .test_support()
                            .w((side - px(6.)) * scale(mixed))
                            .h(px(2.))
                            .rounded_full()
                            .bg(ink),
                    ),
                )
            })
    }
}
