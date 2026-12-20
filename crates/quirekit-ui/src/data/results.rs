//! What a search found, one line each.
use super::rows::{Draw, reveal, rows};
use crate::{Controls, handler::Pick};
use gpui_kit::{
    AnyElement, App, ElementId, MouseButton, Role, SharedString, TestSupportExt,
    UniformListScrollHandle, Window, div, prelude::*, px,
};
use std::rc::Rc;

/// Height of a line.
const ROW: f32 = 28.;
/// The list scrolls when it is higher than this.
const HIGHEST: f32 = 320.;

/// A list of results beside the field that is searched from, which keeps the
/// keyboard. Only the lines in view are drawn, so there may be very many.
#[derive(IntoElement)]
pub struct ResultList {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    count: usize,
    current: Option<usize>,
    draw: Draw,
    choose: Pick,
}

impl Controls {
    /// `draw` makes the content of a line, which is cut off at its end, and
    /// `choose` is told which was clicked. The line `current` is marked, and
    /// brought into view when it changes.
    pub fn result_list<E: IntoElement>(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        count: usize,
        current: Option<usize>,
        draw: impl Fn(usize, &mut Window, &mut App) -> E + 'static,
        choose: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> ResultList {
        ResultList {
            ui: self,
            id: id.into(),
            label: label.into(),
            count,
            current: current.filter(|at| *at < count),
            draw: Rc::new(move |at, window, cx| draw(at, window, cx).into_any_element()),
            choose: Rc::new(choose),
        }
    }
}

#[derive(Default)]
struct Shown {
    scroll: UniformListScrollHandle,
    current: Option<usize>,
}

impl RenderOnce for ResultList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.count == 0 {
            return div().into_any_element();
        }
        let shown = window.use_keyed_state((self.id.clone(), "shown"), cx, |_, _| Shown::default());
        let current = self.current;
        let scroll = shown.update(cx, |shown, _| {
            if shown.current != current {
                shown.current = current;
                if let Some(at) = current {
                    reveal(&shown.scroll, at);
                }
            }
            shown.scroll.clone()
        });
        let colors = self.ui.colors;
        let (draw, choose) = (self.draw, self.choose);
        let row = move |at: usize, window: &mut Window, cx: &mut App| -> AnyElement {
            let choose = choose.clone();
            let chosen = current == Some(at);
            div()
                .id(("result", at))
                .test_support()
                .role(Role::ListBoxOption)
                .aria_selected(chosen)
                .w_full()
                .h(px(ROW))
                .px(px(8.))
                .line_height(px(ROW))
                .truncate()
                .cursor_pointer()
                .when(chosen, |s| s.bg(colors.selected))
                .when(!chosen, |s| s.hover(|s| s.bg(colors.overlay_hover)))
                .child(draw(at, window, cx))
                .on_click(move |_, window, cx| choose(at, window, cx))
                .into_any_element()
        };
        let list = rows(self.count, Some(HIGHEST), &scroll, Rc::new(row), window, cx);
        div()
            .id(self.id)
            .test_support()
            .role(Role::ListBox)
            .aria_label(self.label)
            .w_full()
            .overflow_hidden()
            .border_1()
            .border_color(colors.rule())
            .rounded(px(6.))
            .text_size(px(12.))
            .text_color(colors.text)
            // The keyboard stays in the field.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .child(list)
            .into_any_element()
    }
}
