use crate::handler::Handler;
use crate::{ButtonKind, Controls};
use gpui_kit::{
    App, Context, ElementId, Entity, FocusHandle, Role, SharedString, TestSupportExt, Window,
    component::input::InputState, div, prelude::*, px,
};
use std::rc::Rc;

/// The side of one cell, which is also its pointer target.
const CELL: f32 = 20.;
const TOUCH_CELL: f32 = 28.;

/// Choose the size of a new table by covering cells. Place it inside a popover.
#[derive(IntoElement)]
pub struct GridPicker {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    rows: usize,
    columns: usize,
    custom: Option<usize>,
    choose: Handler<(usize, usize)>,
}

impl Controls {
    /// The callback receives rows and columns, both starting at 1.
    pub fn grid_picker(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        (rows, columns): (usize, usize),
        choose: impl Fn(&(usize, usize), &mut Window, &mut App) + 'static,
    ) -> GridPicker {
        GridPicker {
            ui: self,
            id: id.into(),
            label: label.into(),
            rows: rows.max(1),
            columns: columns.max(1),
            custom: None,
            choose: Rc::new(choose),
        }
    }
}

impl GridPicker {
    /// Offer two number fields for a larger table, each up to `limit`.
    pub fn custom(mut self, limit: usize) -> Self {
        self.custom = Some(limit.max(1));
        self
    }
}

struct PickerState {
    /// The covered rows and columns.
    size: (usize, usize),
    fields: Option<Fields>,
    /// Whether the pointer is on the grid, whose size then shows instead of
    /// the typed one.
    pointing: bool,
    focus: FocusHandle,
}

/// The number fields, rows first.
#[derive(Clone)]
struct Fields {
    rows: Entity<InputState>,
    columns: Entity<InputState>,
}

impl PickerState {
    fn cover(&mut self, size: (usize, usize), cx: &mut Context<Self>) {
        if self.size != size {
            self.size = size;
            cx.notify();
        }
    }

    fn open_fields(&mut self, limit: usize, window: &mut Window, cx: &mut Context<Self>) {
        let mut field = |value: usize| {
            let field = cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(value.to_string())
                    .min(1.)
                    .max(limit as f64)
            });
            cx.observe(&field, |_, _, cx| cx.notify()).detach();
            field
        };
        let fields = Fields {
            rows: field(self.size.0),
            columns: field(self.size.1),
        };
        fields.rows.update(cx, |state, cx| state.focus(window, cx));
        self.fields = Some(fields);
        cx.notify();
    }
}

impl Fields {
    /// The typed size, once both numbers are in range.
    fn size(&self, limit: usize, cx: &App) -> Option<(usize, usize)> {
        let read = |field: &Entity<InputState>| {
            let value = field.read(cx).value().trim().parse::<usize>().ok()?;
            (1..=limit).contains(&value).then_some(value)
        };
        read(&self.rows).zip(read(&self.columns))
    }
}

impl RenderOnce for GridPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        let (rows, columns) = (self.rows, self.columns);
        let state = window.use_keyed_state((self.id.clone(), "size"), cx, |window, cx| {
            let focus = cx.focus_handle();
            let grid = focus.clone();
            // The popover takes the focus as it opens; the arrow keys need it here.
            window.defer(cx, move |window, cx| grid.focus(window, cx));
            PickerState {
                size: (rows.min(2), columns.min(2)),
                fields: None,
                pointing: false,
                focus,
            }
        });
        let fields = state.read(cx).fields.clone();
        let typed = self
            .custom
            .zip(fields.as_ref())
            .map(|(limit, fields)| fields.size(limit, cx));
        // The grid follows the fields while they are open and it is not pointed at.
        let shown = match typed {
            Some(size) if !state.read(cx).pointing => size,
            _ => Some(state.read(cx).size),
        };
        let focus = state.read(cx).focus.clone();
        let (down, across) = state.read(cx).size;
        let side = px(if ui.touch { TOUCH_CELL } else { CELL });
        let grid = div().flex().flex_col().children((0..rows).map(|row| {
            div().flex().children((0..columns).map(|column| {
                let covered = shown.is_some_and(|(down, across)| row < down && column < across);
                let (state, choose) = (state.clone(), self.choose.clone());
                div()
                    .id(("cell", row * columns + column))
                    .test_support()
                    .size(side)
                    // The gap belongs to the cell, so the pointer never falls between two.
                    .p(px(2.))
                    .cursor_pointer()
                    .child(
                        div()
                            .size_full()
                            .rounded(px(2.))
                            .border_1()
                            .border_color(if covered { colors.primary } else { colors.line }),
                    )
                    .on_mouse_move(move |_, _, cx| {
                        state.update(cx, |state, cx| {
                            state.cover((row + 1, column + 1), cx);
                        });
                    })
                    .on_click(move |_, window, cx| choose(&(row + 1, column + 1), window, cx))
            }))
        }));
        let title = match shown {
            Some((down, across)) => SharedString::from((crate::locale().grid.size)(down, across)),
            None => self.label.clone(),
        };
        let choose = self.choose.clone();
        let picker = div()
            .id("grid")
            .test_support()
            .role(Role::Button)
            .aria_label(crate::locale().said(
                &self.label,
                &(crate::locale().grid.spoken_size)(down, across),
            ))
            .track_focus(&focus)
            .tab_index(0)
            .flex()
            .flex_col()
            .items_center()
            .rounded(px(4.))
            .focus_visible(|s| s.shadow(colors.inner_ring()))
            .on_hover({
                let state = state.clone();
                move |&pointing, _, cx| {
                    state.update(cx, |state, cx| {
                        state.pointing = pointing;
                        cx.notify();
                    });
                }
            })
            .on_key_down({
                let state = state.clone();
                move |event, window, cx| {
                    let modifiers = event.keystroke.modifiers;
                    let all = modifiers.control || modifiers.platform;
                    let next = match event.keystroke.key.as_str() {
                        "up" => (down.max(2) - 1, across),
                        "down" => ((down + 1).min(rows), across),
                        "left" => (down, across.max(2) - 1),
                        "right" => (down, (across + 1).min(columns)),
                        "home" if all => (1, 1),
                        "home" => (down, 1),
                        "end" if all => (rows, columns),
                        "end" => (down, columns),
                        "enter" | "space" => {
                            cx.stop_propagation();
                            choose(&(down, across), window, cx);
                            return;
                        }
                        _ => return,
                    };
                    cx.stop_propagation();
                    state.update(cx, |state, cx| state.cover(next, cx));
                }
            })
            .child(grid);
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .text_center()
                    .text_size(px(13.))
                    .line_height(px(21.))
                    .font_weight(crate::MEDIUM)
                    .child(title),
            )
            .child(picker)
            .children(self.custom.map(|limit| match fields {
                None => {
                    let state = state.clone();
                    ui.button("custom", crate::locale().grid.custom, ButtonKind::Ghost)
                        .w_full()
                        .on_click(move |_, window, cx| {
                            state.update(cx, |state, cx| state.open_fields(limit, window, cx));
                        })
                        .into_any_element()
                }
                Some(fields) => {
                    form(ui, fields, typed.flatten(), state, self.choose).into_any_element()
                }
            }))
    }
}

/// The rows and columns fields with their actions. Enter in a field inserts.
fn form(
    ui: Controls,
    fields: Fields,
    size: Option<(usize, usize)>,
    state: Entity<PickerState>,
    choose: Handler<(usize, usize)>,
) -> impl IntoElement {
    let field = |label: &'static str, input: &Entity<InputState>| {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(ui.note(label))
            .child(ui.number_input(label, input))
    };
    let submit = choose.clone();
    div()
        .id("custom-size")
        .flex()
        .flex_col()
        .gap(px(6.))
        .on_key_down(move |event, window, cx| {
            if event.keystroke.key == "enter"
                && let Some(size) = size
            {
                cx.stop_propagation();
                submit(&size, window, cx);
            }
        })
        .child(
            div()
                .flex()
                .gap(px(6.))
                .child(field(crate::locale().grid.rows, &fields.rows))
                .child(field(crate::locale().grid.columns, &fields.columns)),
        )
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(6.))
                .child(
                    ui.button("back", crate::locale().grid.back, ButtonKind::Ghost)
                        .on_click(move |_, window, cx| {
                            let grid = state.update(cx, |state, cx| {
                                state.fields = None;
                                cx.notify();
                                state.focus.clone()
                            });
                            grid.focus(window, cx);
                        }),
                )
                .child(
                    ui.button("insert", crate::locale().grid.insert, ButtonKind::Primary)
                        .disabled(size.is_none())
                        .on_click(move |_, window, cx| {
                            if let Some(size) = size {
                                choose(&size, window, cx);
                            }
                        }),
                ),
        )
}
