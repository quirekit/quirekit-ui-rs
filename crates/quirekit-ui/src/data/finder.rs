use super::{
    list::{Row, split},
    places::Places,
};
use crate::handler::Pick;
use crate::{Choice, Controls, IconName, InputLook, MEDIUM, overlay::step};
use gpui_kit::{
    AnyElement, App, ElementId, Entity, FocusHandle, Role, ScrollHandle, SharedString,
    TestSupportExt, Window, component::input::InputState, div, point, prelude::*, px,
};
use std::rc::Rc;

/// The height of a title above its rows, and the space that sets it off from
/// the rows before it.
const TITLE: f32 = 26.;
const APART: f32 = 4.;

/// A search box above its results. It is the body of a combobox and of a command palette.
#[derive(IntoElement)]
pub struct Finder {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    query: Entity<InputState>,
    rows: Vec<Row>,
    /// Titles and the rows they start at, in order.
    titles: Vec<(SharedString, usize)>,
    empty: SharedString,
    height: f32,
    choose: Pick,
    browse: Option<(AnyElement, FocusHandle)>,
}

struct Cursor {
    active: Option<usize>,
    query: SharedString,
    scroll: ScrollHandle,
}

impl Controls {
    /// Results contain every word of the query in their label or description. The case is ignored.
    pub fn finder<T: PartialEq + 'static>(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        query: &Entity<InputState>,
        choices: impl IntoIterator<Item = Choice<T>>,
        selected: &[T],
        choose: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> Finder {
        let (rows, values) = split(choices, selected);
        Finder {
            ui: self,
            id: id.into(),
            label: label.into(),
            query: query.clone(),
            rows,
            titles: Vec::new(),
            empty: crate::locale().common.no_matches.into(),
            height: 240.,
            choose: Rc::new(move |at, window, cx| choose(&values[at], window, cx)),
            browse: None,
        }
    }
}

impl Finder {
    setters! {
        /// Tallest result list in logical pixels.
        value height: f32;
    }

    /// Put each title above the results from its row on.
    pub(crate) fn titles(mut self, titles: Vec<(SharedString, usize)>) -> Self {
        self.titles = titles;
        self
    }

    /// Put descriptions on the line of their label.
    pub(crate) fn beside(mut self) -> Self {
        self.rows.iter_mut().for_each(|row| row.beside = true);
        self
    }

    /// Show this in place of the results until something is typed. The down arrow
    /// moves the keyboard to `focus` inside it.
    pub(crate) fn browse(mut self, content: AnyElement, focus: &FocusHandle) -> Self {
        self.browse = Some((content, focus.clone()));
        self
    }

    /// Text shown when nothing matches.
    pub fn empty(mut self, text: impl Into<SharedString>) -> Self {
        self.empty = text.into();
        self
    }
}

impl RenderOnce for Finder {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let query = self.query.read(cx).value();
        let needle = query.trim().to_lowercase();
        let found: Vec<(usize, Row)> = self
            .rows
            .into_iter()
            .enumerate()
            .filter(|(_, row)| {
                let text = match &row.description {
                    Some(text) => format!("{} {text}", row.label),
                    None => row.label.to_string(),
                };
                let text = text.to_lowercase();
                needle.split_whitespace().all(|word| text.contains(word))
            })
            .collect();
        let enabled: Rc<Vec<bool>> = Rc::new(found.iter().map(|(_, row)| !row.disabled).collect());
        let origin: Rc<Vec<usize>> = Rc::new(found.iter().map(|(at, _)| *at).collect());
        let height = self.height;
        let chosen = found.iter().position(|(_, row)| row.selected);
        let titles: Vec<Option<SharedString>> = {
            let group = |row: usize| self.titles.iter().rposition(|(_, start)| *start <= row);
            let mut last = None;
            let title = |(row, _): &(usize, Row)| {
                let own = group(*row).filter(|own| last.replace(*own) != Some(*own))?;
                Some(self.titles[own].0.clone())
            };
            found.iter().map(title).collect()
        };
        let heights = found.iter().zip(&titles).enumerate();
        let places = Rc::new(Places::new(heights.map(|(at, ((_, row), title))| {
            let apart = if at == 0 { 0. } else { APART };
            let title = title.as_ref().map_or(0., |_| apart + TITLE);
            (title, ui.row_height(row).into())
        })));
        let cursor = window.use_keyed_state((self.id.clone(), "cursor"), cx, |_, _| Cursor {
            active: None,
            query: SharedString::default(),
            scroll: ScrollHandle::new(),
        });
        // Typing starts again from the best match, so Enter always has a visible target.
        if cursor.read(cx).query != query || cursor.read(cx).active.is_none() {
            let start = chosen
                .filter(|_| needle.is_empty())
                .or_else(|| step(&enabled, None, true));
            cursor.update(cx, |cursor, _| {
                cursor.query = query.clone();
                cursor.active = start;
                if let Some(at) = start {
                    reveal(&cursor.scroll, &places, at, height);
                }
            });
        }
        let active = cursor.read(cx).active.filter(|&at| at < found.len());
        let scroll = cursor.read(cx).scroll.clone();
        let none = found.is_empty();
        let shown = places.shown(scrolled(&scroll), height);
        let whole = px(places.height());
        let about = found.into_iter().zip(titles).enumerate();
        let about = about.skip(shown.start).take(shown.len());
        let rows = about.flat_map(|(at, ((index, row), title))| {
            let place = places.at(at);
            let title = title.map(|title| {
                div()
                    .absolute()
                    .top(px(place.row - TITLE))
                    .left_0()
                    .right_0()
                    .px(px(8.))
                    .pt(px(4.))
                    .text_size(px(12.))
                    .line_height(px(20.))
                    .font_weight(MEDIUM)
                    .text_color(ui.colors.text)
                    .truncate()
                    .child(title)
                    .into_any_element()
            });
            let disabled = row.disabled;
            let (cursor, choose) = (cursor.clone(), self.choose.clone());
            let item = ui
                .list_row(row, active == Some(at))
                .absolute()
                .top(px(place.row))
                .left_0()
                .right_0()
                .h(px(place.height));
            if disabled {
                return title.into_iter().chain([item.into_any_element()]);
            }
            let item = item
                .on_hover(move |&inside, window, cx| {
                    if inside && !window.last_input_was_keyboard() {
                        cursor.update(cx, |cursor, cx| {
                            cursor.active = Some(at);
                            cx.notify();
                        });
                    }
                })
                .on_click(move |_, window, cx| choose(index, window, cx));
            title.into_iter().chain([item.into_any_element()])
        });
        let rows = rows.collect::<Vec<_>>();
        let advance = {
            let cursor = cursor.clone();
            move |forward: bool, cx: &mut App| {
                cursor.update(cx, |cursor, cx| {
                    if let Some(at) = step(&enabled, cursor.active, forward) {
                        cursor.active = Some(at);
                        reveal(&cursor.scroll, &places, at, height);
                        cx.notify();
                    }
                });
            }
        };
        let browse = self.browse.filter(|_| needle.is_empty());
        let (browse, inside) = browse.unzip();
        let choose = self.choose.clone();
        let typed = self.query.clone();
        div()
            .id(self.id.clone())
            .w_full()
            .flex()
            .flex_col()
            .min_h_0()
            .on_key_down(
                move |event, window, cx| match event.keystroke.key.as_str() {
                    // These keys choose among the candidates of the input method.
                    _ if typed.read(cx).is_composing() => {}
                    key if inside.is_some() => {
                        if let Some(inside) = inside.as_ref().filter(|_| key == "down") {
                            cx.stop_propagation();
                            inside.focus(window, cx);
                        }
                    }
                    "down" => {
                        cx.stop_propagation();
                        advance(true, cx);
                    }
                    "up" => {
                        cx.stop_propagation();
                        advance(false, cx);
                    }
                    "enter" => {
                        if let Some(at) = cursor.read(cx).active
                            && let Some(&index) = origin.get(at)
                        {
                            cx.stop_propagation();
                            choose(index, window, cx);
                        }
                    }
                    _ => {}
                },
            )
            .child(
                div()
                    .px(px(4.))
                    .py(px(4.))
                    .border_b_1()
                    .border_color(ui.colors.line)
                    .child(
                        ui.input((self.id, "query"), self.label.clone(), &self.query)
                            .icon(IconName::Search)
                            .look(InputLook::Plain),
                    ),
            )
            .child(match browse {
                Some(browse) => browse,
                None => div()
                    .id("results")
                    .test_support()
                    .role(Role::ListBox)
                    .aria_label(self.label)
                    .px(px(4.))
                    .max_h(px(height))
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .child(match none {
                        true => ui.note(self.empty).py(px(20.)).text_center(),
                        false => div().relative().h(whole).children(rows),
                    })
                    .into_any_element(),
            })
    }
}

/// How far down the results are scrolled.
fn scrolled(scroll: &ScrollHandle) -> f32 {
    -f32::from(scroll.offset().y)
}

/// Scrolls `row` into view of results at most `height` tall.
fn reveal(scroll: &ScrollHandle, places: &Places, row: usize, height: f32) {
    let view = height.min(places.height());
    let offset = places.reveal(row, scrolled(scroll), view);
    scroll.set_offset(point(px(0.), px(-offset)));
}
