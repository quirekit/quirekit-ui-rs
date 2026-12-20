use crate::IconName;
use crate::{ToolStyle, steady, tool_button};
use gpui_kit::{App, ElementId, Window, div, prelude::*, px};
use std::ops::RangeInclusive;

/// A compact integer stepper. The range limits both the visible value and emitted changes.
/// The unit is display text only. The consumer decides how to interpret the value.
pub fn stepper(
    id: impl Into<ElementId>,
    value: u16,
    range: RangeInclusive<u16>,
    unit: &str,
    style: impl Into<ToolStyle>,
    on_change: impl Fn(&u16, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    assert!(!range.is_empty(), "stepper needs a non-empty range");
    let value = value.clamp(*range.start(), *range.end());
    let style = style.into();
    let change = std::rc::Rc::new(on_change);
    let decrease = change.clone();
    div()
        .id(id)
        .flex()
        .items_center()
        .flex_none()
        .gap(px(6.))
        .child(
            tool_button(
                "less",
                (crate::locale().value.step_down)(&format!("{value} {unit}")),
                IconName::Minus,
            )
            .size(style.target)
            .disabled(value == *range.start())
            .on_click(move |_, w, cx| decrease(&value.saturating_sub(1), w, cx)),
        )
        .child(
            steady(
                format!("{value} {unit}"),
                [range.start(), range.end()].map(|end| format!("{end} {unit}")),
            )
            .min_w(px(40.))
            .text_size(px(13.))
            .line_height(px(21.))
            .font_weight(crate::MEDIUM)
            .text_color(style.colors.tool().ink)
            .text_center(),
        )
        .child(
            tool_button(
                "more",
                (crate::locale().value.step_up)(&format!("{value} {unit}")),
                IconName::Plus,
            )
            .size(style.target)
            .disabled(value == *range.end())
            .on_click(move |_, w, cx| change(&value.saturating_add(1), w, cx)),
        )
}
