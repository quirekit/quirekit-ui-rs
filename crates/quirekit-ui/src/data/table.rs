use super::rows::{page, reveal, rows};
use crate::handler::Handler;
use crate::{Colors, ControlSize, Controls, IconName};
use gpui_kit::{
    AnyElement, App, Div, ElementId, FocusHandle, Pixels, Role, SharedString, TestSupportExt,
    UniformListScrollHandle, Window,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

/// Heading, width and alignment of one column.
pub struct Column {
    title: SharedString,
    width: Option<f32>,
    end: bool,
    sortable: bool,
}

impl Column {
    /// Columns without a width share the remaining space.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            width: None,
            end: false,
            sortable: false,
        }
    }

    setters! {
        /// A fixed width in logical pixels.
        some width: f32;
        /// Align numbers to the trailing edge.
        flag end;
        /// Let the title be pressed to sort.
        flag sortable;
    }

    fn cell(&self) -> Div {
        div()
            .px(px(12.))
            .min_w_0()
            .map(|s| match self.width {
                Some(width) => s.w(px(width)).flex_none(),
                None => s.flex_1(),
            })
            .when(self.end, |s| s.flex().justify_end())
    }
}

type Cells = Rc<dyn Fn(usize, &mut Window, &mut App) -> Vec<AnyElement>>;

/// Records with a fixed heading. Sorting and selection stay with the host.
#[derive(IntoElement)]
pub struct Table {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    columns: Vec<Column>,
    count: usize,
    cells: Cells,
    sort: Option<(usize, bool)>,
    selected: Vec<usize>,
    striped: bool,
    height: Option<f32>,
    empty: SharedString,
    on_sort: Option<Handler<usize>>,
    on_select: Option<Handler<usize>>,
}

/// The row the keyboard stands on.
struct Cursor {
    active: Option<usize>,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
}

impl Controls {
    /// `cells` builds one row by its position. With a height only the rows in view are built.
    pub fn table(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        columns: impl IntoIterator<Item = Column>,
        count: usize,
        cells: impl Fn(usize, &mut Window, &mut App) -> Vec<AnyElement> + 'static,
    ) -> Table {
        Table {
            ui: self,
            id: id.into(),
            label: label.into(),
            columns: columns.into_iter().collect(),
            count,
            cells: Rc::new(cells),
            sort: None,
            selected: Vec::new(),
            striped: false,
            height: None,
            empty: crate::locale().table.empty.into(),
            on_sort: None,
            on_select: None,
        }
    }
}

impl Table {
    setters! {
        /// Give every other row a faint face.
        flag striped;
        /// Scroll the rows below the fixed heading. They are then equally high. Use it for
        /// more than about a hundred rows.
        some height: f32;
        /// The positions of the selected rows.
        value selected: Vec<usize>;
    }

    /// Shown when there are no rows.
    pub fn empty(mut self, text: impl Into<SharedString>) -> Self {
        self.empty = text.into();
        self
    }

    /// Mark the sorted column. `true` means the smallest value comes first.
    pub fn sort(mut self, sort: Option<(usize, bool)>) -> Self {
        self.sort = sort;
        self
    }

    /// Receives the position of the column whose title is pressed.
    pub fn on_sort(mut self, sort: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_sort = Some(Rc::new(sort));
        self
    }

    /// Receives the position of the pressed row.
    pub fn on_select(mut self, select: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(select));
        self
    }
}

impl Table {
    fn row_height(&self) -> Pixels {
        px(if self.ui.touch {
            52.
        } else {
            match self.ui.size {
                ControlSize::Xs => 30.,
                ControlSize::Sm | ControlSize::Md => 38.,
                ControlSize::Lg | ControlSize::Xl => 46.,
            }
        })
    }

    fn heading(&self, at: usize, column: &Column) -> AnyElement {
        let colors = self.ui.colors;
        let sorted = self.sort.filter(|(sorted, _)| *sorted == at);
        let cell = column.cell();
        let Some(sort) = self.on_sort.clone().filter(|_| column.sortable) else {
            return cell
                .child(div().truncate().child(column.title.clone()))
                .into_any_element();
        };
        let state = match sorted {
            Some((_, true)) => crate::locale().table.ascending,
            Some((_, false)) => crate::locale().table.descending,
            None => crate::locale().table.unsorted,
        };
        cell.child(
            div()
                .id(("column", at))
                .test_support()
                .role(Role::Button)
                .aria_label(crate::locale().said(&column.title, state))
                .tab_index(0)
                .flex()
                .items_center()
                .gap(px(4.))
                .h(px(26.))
                .px(px(6.))
                .mx(px(-6.))
                .rounded(px(4.))
                .cursor_pointer()
                .hover(|s| s.bg(colors.subtle))
                .active(|s| s.bg(colors.rule()))
                .focus_visible(|s| s.shadow(colors.inner_ring()))
                .on_click(move |_, window, cx| sort(&at, window, cx))
                .child(column.title.clone())
                .child(
                    Icon::new(match sorted {
                        Some((_, true)) => IconName::ArrowUp,
                        Some((_, false)) => IconName::ArrowDown,
                        None => IconName::ArrowUpDown,
                    })
                    .with_size(px(14.))
                    .text_color(colors.aside())
                    .when(sorted.is_none(), |s| s.opacity(0.5)),
                ),
        )
        .into_any_element()
    }
}

/// What every row of one drawing shares.
struct Body {
    colors: Colors,
    columns: Vec<Column>,
    cells: Cells,
    selected: Vec<usize>,
    striped: bool,
    select: Option<Handler<usize>>,
    keyed: Option<usize>,
    height: Pixels,
    fixed: bool,
}

impl Body {
    fn row(&self, at: usize, window: &mut Window, cx: &mut App) -> AnyElement {
        let colors = self.colors;
        let selected = self.selected.contains(&at);
        div()
            .id(("row", at))
            .test_support()
            .role(Role::Row)
            .aria_row_index(at + 1)
            .aria_selected(selected)
            .flex()
            .flex_none()
            .w_full()
            .items_center()
            .map(|s| {
                if self.fixed {
                    s.h(self.height).overflow_hidden()
                } else {
                    s.min_h(self.height).py(px(8.))
                }
            })
            .border_b_1()
            .border_color(if self.striped {
                gpui_kit::transparent_black().into()
            } else {
                colors.rule()
            })
            .when(self.striped && at % 2 == 1, |s| s.bg(colors.faint()))
            .when_some(self.select.clone(), |s, select| {
                s.cursor_pointer()
                    .hover(|s| s.bg(colors.subtle))
                    .on_click(move |_, window, cx| select(&at, window, cx))
            })
            .when(selected, |s| s.bg(colors.rule()))
            .when(self.keyed == Some(at), |s| s.shadow(colors.inner_ring()))
            .children(
                (self.cells)(at, window, cx)
                    .into_iter()
                    .zip(&self.columns)
                    .map(|(cell, column)| column.cell().child(cell)),
            )
            .into_any_element()
    }
}

impl RenderOnce for Table {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let height = self.row_height();
        let count = self.count;
        let cursor = window.use_keyed_state((self.id.clone(), "cursor"), cx, |_, cx| Cursor {
            active: None,
            focus: cx.focus_handle(),
            scroll: UniformListScrollHandle::new(),
        });
        let (active, focus, scroll) = {
            let cursor = cursor.read(cx);
            (
                cursor.active.filter(|&at| at < count),
                cursor.focus.clone(),
                cursor.scroll.clone(),
            )
        };
        let from = active.or_else(|| self.selected.iter().copied().min());
        let keyed = focus.is_focused(window) && window.last_input_was_keyboard();
        let heading = div()
            .flex()
            .flex_none()
            .items_center()
            .h(height)
            .border_b_1()
            .border_color(colors.rule())
            .font_weight(crate::MEDIUM)
            .text_color(colors.menu_ink())
            .children(
                self.columns
                    .iter()
                    .enumerate()
                    .map(|(at, column)| self.heading(at, column))
                    .collect::<Vec<_>>(),
            );
        let body = Rc::new(Body {
            colors,
            columns: self.columns,
            cells: self.cells,
            selected: self.selected,
            striped: self.striped,
            select: self.on_select.clone(),
            keyed: from.or(Some(0)).filter(|_| keyed),
            height,
            fixed: self.height.is_some(),
        });
        let draw = Rc::new(move |at, window: &mut Window, cx: &mut App| body.row(at, window, cx));
        let leap = page(self.height, height);
        div()
            .id(self.id)
            .test_support()
            .role(Role::Table)
            .aria_label(self.label)
            .aria_row_count(count)
            .w_full()
            .flex()
            .flex_col()
            .text_size(px(13.))
            .line_height(px(21.))
            .child(heading)
            .child(
                div()
                    .id("body")
                    .when_some(self.on_select, |s, select| {
                        s.track_focus(&focus)
                            .tab_index(0)
                            .on_key_down(move |event, window, cx| {
                                let at = from.unwrap_or(0);
                                let next = match event.keystroke.key.as_str() {
                                    "down" if active.is_none() => Some(at),
                                    "down" => Some(at + 1),
                                    "up" => Some(at.saturating_sub(1)),
                                    "pagedown" => Some(at + leap),
                                    "pageup" => Some(at.saturating_sub(leap)),
                                    "home" => Some(0),
                                    "end" => Some(count),
                                    "enter" | "space" if count > 0 => {
                                        cx.stop_propagation();
                                        select(&at, window, cx);
                                        return;
                                    }
                                    _ => None,
                                };
                                let Some(next) = next.filter(|_| count > 0) else {
                                    return;
                                };
                                cx.stop_propagation();
                                let next = next.min(count - 1);
                                cursor.update(cx, |cursor, cx| {
                                    cursor.active = Some(next);
                                    reveal(&cursor.scroll, next);
                                    cx.notify();
                                });
                            })
                    })
                    .child(rows(count, self.height, &scroll, draw, window, cx))
                    .when(count == 0, |s| {
                        s.child(self.ui.note(self.empty).py(px(16.)).text_center())
                    }),
            )
    }
}
