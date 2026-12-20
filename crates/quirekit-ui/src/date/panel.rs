//! The panel below a date field. A calendar alone reports at once; with a time,
//! the choice waits for the confirm button.
use std::rc::Rc;

use gpui_kit::{App, Div, Entity, Role, SharedString, TestSupportExt, div, prelude::*, px};

use super::state::{DateFieldState, Obstacle};
use crate::{ButtonKind, Choice, ControlSize, Controls};

pub(super) fn panel(
    ui: Controls,
    state: &Entity<DateFieldState>,
    cx: &App,
) -> impl InteractiveElement + IntoElement + Styled + use<> {
    let now = state.read(cx);
    let surface = ui.overlay().id("panel").test_support().flex_none();
    if !now.format.has_time() {
        return surface
            .p(px(8.))
            .child(ui.calendar(&now.editor(0).calendar).bare());
    }
    // A finger needs large targets, which leave no room for two editors.
    let both = now.is_dual() && !ui.touch;
    let switch = (now.is_range() && ui.touch).then(|| switch(ui, state, now.active));
    let editors = if both {
        div().flex().gap(px(16.)).children((0..2).map(|end| {
            let (pressed, label) = (
                state.clone(),
                [crate::locale().common.start, crate::locale().common.end][end],
            );
            div()
                .id(("editor", end))
                .test_support()
                .role(Role::Group)
                .aria_label(label)
                .capture_any_mouse_down(move |_, _, cx| {
                    pressed.update(cx, |state, cx| state.turn_to(end, cx));
                })
                .child(editor(ui, state, now, end))
        }))
    } else {
        editor(ui, state, now, now.active)
    };
    let obstacle = now.obstacle();
    let (message, wrong) = message(now, obstacle);
    let colors = ui.colors;
    surface
        .flex()
        .flex_col()
        .gap(px(12.))
        .px(px(12.))
        .pt(px(8.))
        .pb(px(12.))
        .text_size(px(14.))
        .children(switch)
        .child(editors)
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(20.))
                .text_color(if wrong {
                    colors.error
                } else {
                    colors.menu_ink()
                })
                .child(message),
        )
        .child(footer(ui, state, obstacle.is_some()))
}

/// The calendar and the columns of one end.
fn editor(ui: Controls, state: &Entity<DateFieldState>, now: &DateFieldState, end: usize) -> Div {
    let (editor, chosen) = (now.editor(end), state.clone());
    let calendar = now
        .format
        .has_date()
        .then(|| ui.calendar(&editor.calendar).bare().tight());
    let columns = editor.clock.draw(
        ui,
        now.format.units(),
        now.drafts[end].time,
        Rc::new(move |unit, value, window, cx| {
            chosen.update(cx, |state, cx| {
                state.turn_to(end, cx);
                state.set_unit(unit, value, window, cx);
            });
        }),
    );
    div().flex().gap(px(16.)).children(calendar).child(columns)
}

/// Chooses the end to edit, where the field is out of reach.
fn switch(ui: Controls, state: &Entity<DateFieldState>, active: usize) -> impl IntoElement {
    let state = state.clone();
    let ends = [
        Choice::new("start", 0, crate::locale().common.start),
        Choice::new("end", 1, crate::locale().common.end),
    ];
    ui.segmented(
        "side",
        crate::locale().date.side,
        ends,
        &active,
        move |&end, _, cx| {
            state.update(cx, |state, cx| state.turn_to(end, cx));
        },
    )
}

/// What is chosen so far, or what is missing.
fn message(now: &DateFieldState, obstacle: Option<Obstacle>) -> (SharedString, bool) {
    let words = match obstacle {
        Some(Obstacle::Missing) if now.is_moments() => {
            let [start, end] = now.drafted().map(|v| v.map(|v| now.format.write(v)));
            let text = match (start, end) {
                (Some(start), _) => format!("{} {start}", crate::locale().common.start),
                (_, Some(end)) => format!("{} {end}", crate::locale().common.end),
                _ => crate::locale().date.incomplete_range.to_owned(),
            };
            return (text.into(), false);
        }
        Some(Obstacle::Missing) if now.is_range() => crate::locale().date.incomplete_times,
        Some(Obstacle::Missing) if now.format.has_date() => crate::locale().date.incomplete_date,
        Some(Obstacle::Missing) => crate::locale().date.incomplete_time,
        Some(Obstacle::Refused) => return (crate::locale().date.refused.into(), true),
        Some(Obstacle::Reversed) => return (crate::locale().date.reversed.into(), true),
        None => {
            let [start, end] = now
                .drafted()
                .map(|value| value.map(|v| now.format.write(v)));
            let text = match (start, end) {
                (Some(start), Some(end)) if now.is_range() => format!("{start} → {end}"),
                (start, _) => start.unwrap_or_default().to_string(),
            };
            return (text.into(), false);
        }
    };
    (words.into(), false)
}

fn footer(ui: Controls, state: &Entity<DateFieldState>, blocked: bool) -> Div {
    let small = ui.sized(ControlSize::Sm);
    let (now, cancel, confirm) = (state.clone(), state.clone(), state.clone());
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(
            small
                .button("now", crate::locale().date.now, ButtonKind::Ghost)
                .on_click(move |_, _, cx| {
                    now.update(cx, |state, cx| state.set_now(cx));
                }),
        )
        .child(div().flex_1())
        .child(
            small
                .button("cancel", crate::locale().common.cancel, ButtonKind::Neutral)
                .on_click(move |_, window, cx| {
                    cancel.update(cx, |state, cx| state.show(false, window, cx));
                }),
        )
        .child(
            small
                .button(
                    "confirm",
                    crate::locale().common.confirm,
                    ButtonKind::Primary,
                )
                .disabled(blocked)
                .on_click(move |_, window, cx| {
                    confirm.update(cx, |state, cx| state.confirm(window, cx));
                }),
        )
}
