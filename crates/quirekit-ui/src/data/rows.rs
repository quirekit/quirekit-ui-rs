//! Rows of equal height under one height limit. Only the rows in view are built.
use gpui_kit::{
    AnyElement, App, ListSizingBehavior, Pixels, ScrollHandle, ScrollStrategy,
    UniformListScrollHandle, Window, canvas, component::scroll::ScrollableElement, div, prelude::*,
    px, uniform_list,
};
use std::rc::Rc;

pub(super) type Draw = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;

/// All rows in the page, or with `height` a list that scrolls inside it.
pub(super) fn rows(
    count: usize,
    height: Option<f32>,
    scroll: &UniformListScrollHandle,
    draw: Draw,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let Some(height) = height else {
        return div()
            .flex()
            .flex_col()
            .children(
                (0..count)
                    .map(|at| draw(at, window, cx))
                    .collect::<Vec<_>>(),
            )
            .into_any_element();
    };
    div()
        .relative()
        .child(
            uniform_list("rows", count, move |range, window, cx| {
                range.map(|at| draw(at, window, cx)).collect::<Vec<_>>()
            })
            .with_sizing_behavior(ListSizingBehavior::Infer)
            .track_scroll(scroll)
            .max_h(px(height)),
        )
        .vertical_scrollbar(scroll)
        .into_any_element()
}

/// Bring a row into view, and move no further than needed.
pub(super) fn reveal(scroll: &UniformListScrollHandle, at: usize) {
    scroll.scroll_to_item(at, ScrollStrategy::Nearest);
}

/// Put this in a row to bring it into view of the area around it, once it has its place.
pub(super) fn come_into_view(scroll: ScrollHandle) -> impl IntoElement {
    canvas(
        move |row, window, cx| {
            let seen = scroll.bounds();
            // What is above the view comes down to its top, and what is below goes up to its end.
            let by = (seen.top() - row.top()).max((seen.bottom() - row.bottom()).min(px(0.)));
            if by != px(0.) {
                let mut offset = scroll.offset();
                offset.y += by;
                scroll.set_offset(offset);
                window.defer(cx, |window, _| window.refresh());
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

/// Rows that fill one page, less one that stays in view as a reference.
pub(super) fn page(height: Option<f32>, row: Pixels) -> usize {
    height
        .map_or(10, |height| (height / row.as_f32()) as usize)
        .max(2)
        - 1
}
