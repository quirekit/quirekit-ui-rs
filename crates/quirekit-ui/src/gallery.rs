//! Galleries for popovers: presets shown by a drawing, and symbols to
//! insert.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, ElementId, Entity, FocusHandle, FontWeight, Role, ScrollHandle, SharedString,
    TestSupportExt, Window, div, prelude::*, px,
};

use crate::{Choice, Controls, Tooltip, handler::Handler};

/// The height the symbols scroll in.
const HEIGHT: f32 = 384.;
/// How much of the rows around the marked symbol stays in view.
const MARGIN: f32 = 8.;

type Pick = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Presets to choose one of, each a drawing over its name.
#[derive(IntoElement)]
pub struct PresetGallery {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    items: Vec<Preset>,
    columns: u16,
    look: Look,
    change: Pick,
}

/// How a preset shows its drawing.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    /// Over its name, as high as the drawing is.
    Plain,
    /// Over its name, in a frame.
    Framed,
    /// Alone in a square.
    Icons,
}

struct Preset {
    id: ElementId,
    label: SharedString,
    description: Option<SharedString>,
    selected: bool,
    disabled: bool,
    drawing: AnyElement,
}

impl Controls {
    /// Each choice comes with the drawing that stands for it.
    pub fn preset_gallery<T: PartialEq + 'static>(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        choices: impl IntoIterator<Item = (Choice<T>, AnyElement)>,
        current: &T,
        change: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> PresetGallery {
        let mut values = Vec::new();
        let items = choices
            .into_iter()
            .map(|(choice, drawing)| {
                let selected = choice.value == *current;
                values.push(choice.value);
                Preset {
                    id: choice.id,
                    label: choice.label,
                    description: choice.description,
                    selected,
                    disabled: choice.disabled,
                    drawing,
                }
            })
            .collect();
        PresetGallery {
            ui: self,
            id: id.into(),
            label: label.into(),
            items,
            columns: 3,
            look: Look::Plain,
            change: Rc::new(move |at, window, cx| change(&values[at], window, cx)),
        }
    }

    /// Groups of symbols, ten to a row, for a popover 344 wide. Arrow keys
    /// move between them and Enter chooses.
    pub fn symbol_picker(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        groups: &'static [(&'static str, &'static [&'static str])],
        choose: impl Fn(&&'static str, &mut Window, &mut App) + 'static,
    ) -> SymbolPicker {
        let symbols = groups.iter().map(|(name, symbols)| {
            let cells = symbols.iter().map(|symbol| Cell {
                label: (*symbol).into(),
                named: false,
                drawing: symbol.into_any_element(),
            });
            (SharedString::from(*name), cells.collect())
        });
        let symbols = symbols.collect();
        let choose = move |at: &usize, window: &mut Window, cx: &mut App| {
            let mut all = groups.iter().flat_map(|(_, symbols)| *symbols);
            if let Some(symbol) = all.nth(*at) {
                choose(symbol, window, cx);
            }
        };
        SymbolPicker {
            ui: self,
            id: id.into(),
            label: label.into(),
            groups: symbols,
            columns: 10,
            choose: Rc::new(choose),
        }
    }

    /// Groups of drawings, each about 18 pixels large and with a name that
    /// shows over it, twelve to a row, for a popover 404 wide. `choose` gets
    /// the place of the one chosen, counted over all groups.
    #[doc(hidden)]
    pub fn drawing_picker<Items>(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        groups: impl IntoIterator<Item = (SharedString, Items)>,
        choose: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> SymbolPicker
    where
        Items: IntoIterator<Item = (SharedString, AnyElement)>,
    {
        let groups = groups.into_iter().map(|(name, items)| {
            let cells = items.into_iter().map(|(label, drawing)| Cell {
                label,
                named: true,
                drawing,
            });
            (name, cells.collect())
        });
        SymbolPicker {
            ui: self,
            id: id.into(),
            label: label.into(),
            groups: groups.collect(),
            columns: 12,
            choose: Rc::new(choose),
        }
    }
}

impl PresetGallery {
    setters! {
        /// How many share a row.
        value columns: u16;
    }

    /// Give every drawing a frame of the same shape, four wide to three high.
    pub fn framed(mut self) -> Self {
        self.look = Look::Framed;
        self
    }

    /// Show only the drawings, each filling a square. The name shows on
    /// hovering and is read out; a description is not shown. Drawings take
    /// their ink from the text color.
    pub fn icons(mut self) -> Self {
        self.look = Look::Icons;
        self
    }
}

impl RenderOnce for PresetGallery {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        let look = self.look;
        let framed = look == Look::Framed;
        let icons = look == Look::Icons;
        let last = self.items.len().saturating_sub(1);
        let enabled: Vec<bool> = self.items.iter().map(|item| !item.disabled).collect();
        let current = self.items.iter().position(|item| item.selected);
        let change = self.change.clone();
        div()
            .id(self.id)
            .test_support()
            .role(Role::RadioGroup)
            .aria_label(self.label)
            .tab_index(0)
            .rounded(ui.radius())
            .focus_visible(|s| s.shadow(colors.ring()))
            .grid()
            .grid_cols(self.columns)
            .gap(px(match look {
                Look::Plain => 8.,
                Look::Framed => 6.,
                Look::Icons => 4.,
            }))
            .on_key_down(move |event, window, cx| {
                let at = current.unwrap_or(0);
                let next = match event.keystroke.key.as_str() {
                    "left" | "up" => (0..at).rev().find(|at| enabled[*at]),
                    "right" | "down" => (at + 1..=last).find(|at| enabled[*at]),
                    _ => return,
                };
                cx.stop_propagation();
                if let Some(next) = next {
                    change(next, window, cx);
                }
            })
            .children(self.items.into_iter().enumerate().map(|(at, item)| {
                let change = self.change.clone();
                div()
                    .id(item.id)
                    .test_support()
                    .role(Role::RadioButton)
                    .aria_label(item.label.clone())
                    .aria_selected(item.selected)
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .map(|s| match framed {
                        true => s.p(px(6.)).text_size(px(13.)).line_height(px(21.)),
                        false => s.text_size(px(12.)).line_height(px(16.)),
                    })
                    .text_color(if item.disabled {
                        colors.choice.disabled_text
                    } else if icons && !item.selected {
                        colors.menu_ink()
                    } else if item.selected && !icons {
                        colors.accent
                    } else {
                        colors.text
                    })
                    .when(!item.disabled, |s| {
                        s.cursor_pointer()
                            .on_click(move |_, window, cx| change(at, window, cx))
                    })
                    .when(icons && !item.disabled, |s| {
                        s.tooltip(Tooltip::new(item.label.clone()).build())
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .map(|s| match look {
                                Look::Plain => s.py(px(8.)),
                                Look::Framed => s.w_full().aspect_ratio(4. / 3.).overflow_hidden(),
                                Look::Icons => s.w_full().aspect_ratio(1.).overflow_hidden(),
                            })
                            .rounded(if framed { px(6.) } else { ui.radius() })
                            .bg(if item.selected && framed {
                                colors.selected
                            } else if item.selected {
                                colors.tool().selected
                            } else if icons {
                                colors.tile()
                            } else if framed && !colors.dark {
                                colors.faint()
                            } else {
                                colors.subtle
                            })
                            .when(!item.selected && !item.disabled, |s| {
                                s.hover(|s| s.bg(colors.tool().hover))
                            })
                            .child(item.drawing),
                    )
                    .when(!icons, |s| {
                        s.child(
                            div()
                                .min_w_0()
                                .truncate()
                                .when(item.selected, |s| s.font_weight(FontWeight::SEMIBOLD))
                                .child(item.label),
                        )
                    })
                    .children(item.description.filter(|_| !icons).map(|text| {
                        div()
                            .min_w_0()
                            .text_size(px(12.))
                            .line_height(px(20.))
                            .text_color(if item.disabled {
                                colors.choice.disabled_text
                            } else {
                                colors.aside()
                            })
                            .child(text)
                    }))
            }))
    }
}

/// Symbols or small drawings in named groups. Place it inside a popover.
#[derive(IntoElement)]
pub struct SymbolPicker {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    groups: Vec<(SharedString, Vec<Cell>)>,
    columns: usize,
    choose: Handler<usize>,
}

struct Cell {
    label: SharedString,
    /// Whether its label shows over it.
    named: bool,
    drawing: AnyElement,
}

struct Marked {
    /// The symbol the keyboard is on, counted over all groups.
    at: usize,
    focus: FocusHandle,
    scroll: ScrollHandle,
}

impl RenderOnce for SymbolPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        let state: Entity<Marked> =
            window.use_keyed_state((self.id.clone(), "marked"), cx, |window, cx| {
                let focus = cx.focus_handle();
                let symbols = focus.clone();
                // The popover takes the focus as it opens.
                window.defer(cx, move |window, cx| symbols.focus(window, cx));
                Marked {
                    at: 0,
                    focus,
                    scroll: ScrollHandle::new(),
                }
            });
        let Marked { at, focus, scroll } = state.read(cx);
        let (at, focus, scroll) = (*at, focus.clone(), scroll.clone());
        let keyed = focus.is_focused(window) && window.last_input_was_keyboard();
        let row = self.columns;
        let sizes: Vec<usize> = self.groups.iter().map(|(_, cells)| cells.len()).collect();
        let count: usize = sizes.iter().sum();
        let cell = if ui.touch { 32. } else { 30. };
        let choose = self.choose.clone();
        let mut index = 0;
        let rows = self.groups.into_iter().map(|(name, cells)| {
            let cells = cells.into_iter().map(|one| {
                let own = index;
                index += 1;
                let choose = self.choose.clone();
                div()
                    .id(("symbol", own))
                    .test_support()
                    .role(Role::Button)
                    .aria_label(one.label.clone())
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(cell))
                    .rounded(px(4.))
                    .text_size(px(16.))
                    .line_height(px(16.))
                    .whitespace_nowrap()
                    .cursor_pointer()
                    .hover(|s| s.bg(colors.tool().hover))
                    .when(keyed && own == at, |s| {
                        s.bg(colors.tool().hover).shadow(colors.inner_ring())
                    })
                    .when(one.named, |s| s.tooltip(Tooltip::new(one.label).build()))
                    .on_click(move |_, window, cx| choose(&own, window, cx))
                    .child(one.drawing)
            });
            let cells: Vec<_> = cells.collect();
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .px(px(6.))
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(colors.aside())
                        .child(name),
                )
                .child(div().grid().grid_cols(row as u16).children(cells))
        });
        let rows: Vec<_> = rows.collect();
        div()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(self.label)
            .track_focus(&focus)
            .tab_index(0)
            .max_h(px(HEIGHT))
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .flex()
            .flex_col()
            .gap(px(12.))
            .on_key_down(move |event, window, cx| {
                let next = match event.keystroke.key.as_str() {
                    "left" => at.saturating_sub(1),
                    "right" => (at + 1).min(count - 1),
                    "up" => at.checked_sub(row).unwrap_or(at),
                    "down" if at + row < count => at + row,
                    "down" => at,
                    "home" => 0,
                    "end" => count - 1,
                    "enter" | "space" => {
                        cx.stop_propagation();
                        choose(&at, window, cx);
                        return;
                    }
                    _ => return,
                };
                cx.stop_propagation();
                state.update(cx, |state, cx| {
                    state.at = next;
                    cx.notify();
                });
                reveal(&scroll, (&sizes, row), next, cell);
            })
            .children(rows)
    }
}

/// Scrolls the symbol `at` into view.
fn reveal(scroll: &ScrollHandle, (groups, row): (&[usize], usize), at: usize, cell: f32) {
    let (mut top, mut before) = (0., 0);
    for size in groups {
        top += 20.;
        if at < before + size {
            top += ((at - before) / row) as f32 * cell;
            break;
        }
        top += size.div_ceil(row) as f32 * cell + 12.;
        before += size;
    }
    let mut offset = scroll.offset();
    let shown = -f32::from(offset.y);
    let first = if at < row { 0. } else { top - MARGIN };
    let last = top + cell + MARGIN - HEIGHT;
    offset.y = px(-shown.min(first).max(last).max(0.));
    scroll.set_offset(offset);
}
