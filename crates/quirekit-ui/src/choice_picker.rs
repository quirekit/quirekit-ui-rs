//! Choosing from a list in a panel of its own, with a chance to change one's
//! mind before it counts.
use crate::{
    ButtonKind, Choice, Controls,
    data::{Row, split},
    handler::Pick,
    overlay::step,
    task::{Draft, TaskPanel},
};
use gpui_kit::{
    AnyElement, App, ElementId, Entity, FocusHandle, Focusable, Role, ScrollHandle, SharedString,
    TestSupportExt, Window, component::input::InputState, div, prelude::*, px,
};
use std::rc::Rc;

/// The size of the popover, and what its other parts take of the height.
const WIDTH: f32 = 384.;
const HEIGHT: f32 = 544.;
const AROUND: f32 = 124.;
const SEARCH: f32 = 64.;

type Asked = Rc<dyn Fn(&str, &mut Window, &mut App)>;
type Submit<T> = Rc<dyn Fn(&Vec<T>, &mut Window, &mut App)>;

/// A button that opens a list: a popover on a desktop, a drawer from the
/// bottom for a finger. One choice counts at once, several with 完成.
#[derive(IntoElement)]
pub struct ChoicePicker<T: Clone + PartialEq + 'static> {
    ui: Controls,
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    groups: Vec<(Option<SharedString>, usize)>,
    choices: Vec<Choice<T>>,
    current: Vec<T>,
    submit: Submit<T>,
    multiple: bool,
    explicit: bool,
    disabled: bool,
    searchable: bool,
    ask: Option<Asked>,
    loading: bool,
    search_error: Option<SharedString>,
    busy: bool,
    error: Option<SharedString>,
}

impl Controls {
    /// `current` holds what the host has. Values without a choice are kept.
    /// `submit` gets all that are chosen.
    pub fn choice_picker<T: Clone + PartialEq + 'static>(
        self,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        choices: impl IntoIterator<Item = Choice<T>>,
        current: impl IntoIterator<Item = T>,
        submit: impl Fn(&[T], &mut Window, &mut App) + 'static,
    ) -> ChoicePicker<T> {
        ChoicePicker {
            ui: self,
            id: id.into(),
            title: title.into(),
            description: None,
            groups: Vec::new(),
            choices: choices.into_iter().collect(),
            current: current.into_iter().collect(),
            submit: Rc::new(move |chosen, window, cx| submit(chosen, window, cx)),
            multiple: false,
            explicit: false,
            disabled: false,
            searchable: false,
            ask: None,
            loading: false,
            search_error: None,
            busy: false,
            error: None,
        }
    }
}

impl<T: Clone + PartialEq + 'static> ChoicePicker<T> {
    setters! {
        /// Supporting text below the label.
        maybe description: SharedString;
        /// Let more than one be chosen. They count with 完成.
        flag multiple;
        /// Let a single choice wait for 完成, too.
        flag explicit;
        /// Show it as unavailable and ignore input.
        value disabled: bool;
        /// Show a field that narrows the list.
        flag searchable;
        /// Whether the host is still loading choices.
        value loading: bool;
        /// Say why a search failed.
        value search_error: Option<SharedString>;
        /// Whether a choice is being applied. The panel waits, then closes.
        value busy: bool;
        /// Say why the last choice did not take. The panel stays open to try again.
        value error: Option<SharedString>;
    }

    /// Add choices under a heading.
    pub fn group(
        mut self,
        label: impl Into<SharedString>,
        choices: impl IntoIterator<Item = Choice<T>>,
    ) -> Self {
        self.groups.push((Some(label.into()), self.choices.len()));
        self.choices.extend(choices);
        self
    }

    /// Let the host search. It gets what is typed and changes the choices.
    pub fn on_query(mut self, ask: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.ask = Some(Rc::new(ask));
        self.searchable = true;
        self
    }
}

struct Browse {
    query: Entity<InputState>,
    /// What the list was last narrowed to.
    asked: SharedString,
    list: FocusHandle,
    active: Option<usize>,
    scroll: ScrollHandle,
}

fn toggled<T: Clone + PartialEq>(chosen: &[T], value: &T, multiple: bool) -> Vec<T> {
    if !multiple {
        return vec![value.clone()];
    }
    let mut next = chosen.to_vec();
    match next.iter().position(|one| one == value) {
        Some(at) => {
            next.remove(at);
        }
        None => next.push(value.clone()),
    }
    next
}

impl<T: Clone + PartialEq + 'static> ChoicePicker<T> {
    /// The rows that match, by their place among all of them.
    fn matching(&self, needle: &str) -> Vec<bool> {
        let words: Vec<_> = needle.split_whitespace().collect();
        let fits = |choice: &Choice<T>| {
            let text = match &choice.description {
                Some(text) => format!("{} {text}", choice.label),
                None => choice.label.to_string(),
            };
            let text = text.to_lowercase();
            self.ask.is_some() || words.iter().all(|word| text.contains(word))
        };
        self.choices.iter().map(fits).collect()
    }

    fn status(&self, chosen: &[T], failed: bool) -> (SharedString, bool) {
        if self.busy {
            return (crate::locale().common.submitting.into(), false);
        }
        if failed {
            let error = self.error.clone();
            return (
                error.unwrap_or_else(|| crate::locale().common.failed.into()),
                true,
            );
        }
        if let Some(error) = self.search_error.clone() {
            return (error, true);
        }
        if self.loading {
            return (crate::locale().common.loading.into(), false);
        }
        let known = |value: &T| self.choices.iter().any(|choice| choice.value == *value);
        if self.ask.is_none() && !chosen.iter().all(known) {
            return (crate::locale().choice.unknown.into(), false);
        }
        (
            (crate::locale().choice.selected)(chosen.len()).into(),
            false,
        )
    }

    /// What the button says: the names, or how many more there are.
    fn summary(&self) -> SharedString {
        let named = self
            .choices
            .iter()
            .filter(|choice| self.current.contains(&choice.value));
        let names: Vec<_> = named.map(|choice| choice.label.to_string()).collect();
        let words = crate::locale();
        let title = format!("{}{}", self.title, words.colon);
        match (names.len(), self.current.len()) {
            (0, _) => self.title.clone(),
            (_, all) if all <= 2 => (title + &names.join(words.separator)).into(),
            (_, all) => (title + &(words.common.and_more)(&names[0], all)).into(),
        }
    }
}

impl<T: Clone + PartialEq + 'static> RenderOnce for ChoicePicker<T> {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (ui, colors, busy, multiple) = (self.ui, self.ui.colors, self.busy, self.multiple);
        let trigger = ui
            .button(
                (self.id.clone(), "trigger"),
                self.summary(),
                ButtonKind::Neutral,
            )
            .disabled(self.disabled);
        let draft = Draft::new(
            &self.id,
            &self.current,
            busy,
            self.error.is_some(),
            self.submit.clone(),
            window,
            cx,
        );
        let browse = window.use_keyed_state((self.id.clone(), "browse"), cx, |window, cx| Browse {
            query: cx.new(|cx| InputState::new(window, cx)),
            asked: SharedString::default(),
            list: cx.focus_handle(),
            active: None,
            scroll: ScrollHandle::new(),
        });
        let query = browse.read(cx).query.clone();
        let typed = query.read(cx).value();
        let needle = typed.trim().to_lowercase();
        let shown = self.matching(&needle);
        let chosen = draft.get(cx).clone();
        if browse.read(cx).asked != typed {
            browse.update(cx, |browse, _| {
                browse.asked = typed.clone();
                browse.active = None;
            });
            if let Some(ask) = self.ask.clone() {
                window.defer(cx, move |window, cx| ask(&typed, window, cx));
            }
        }
        let status = self.status(&chosen, draft.failed(cx));
        let explicit = multiple || self.explicit;
        let enabled: Rc<Vec<bool>> = Rc::new(
            self.choices
                .iter()
                .zip(&shown)
                .map(|(choice, shown)| *shown && !choice.disabled)
                .collect(),
        );
        let groups = std::mem::take(&mut self.groups);
        let (rows, values) = split(std::mem::take(&mut self.choices), &chosen);
        let first = rows.iter().position(|row| row.selected);
        let active = browse.read(cx).active.or(first).filter(|at| {
            let shown = enabled.get(*at).copied();
            shown.unwrap_or_default()
        });
        let pick = {
            let draft = draft.clone();
            Rc::new(move |at: usize, window: &mut Window, cx: &mut App| {
                if busy {
                    return;
                }
                let next = toggled(draft.get(cx), &values[at], multiple);
                draft.set(next, cx);
                if !explicit {
                    draft.send(window, cx);
                }
            })
        };
        let typing = window.last_input_was_keyboard();
        let mut listed: Vec<AnyElement> = Vec::new();
        for (at, row) in rows.into_iter().enumerate() {
            if !shown[at] {
                continue;
            }
            // A group whose first rows are hidden starts at the next one shown.
            let group = groups.iter().rev().find(|(_, start)| *start <= at);
            if let Some((Some(label), start)) = group
                && !shown[*start..at].iter().any(|shown| *shown)
            {
                let label = ui.note(label.clone()).px(px(8.)).pt(px(4.));
                listed.push(label.font_weight(crate::MEDIUM).into_any_element());
            }
            listed.push(item(
                ui,
                row,
                typing && active == Some(at),
                at,
                pick.clone(),
            ));
        }
        let scroll = browse.read(cx).scroll.clone();
        let keys = {
            let browse = browse.clone();
            move |event: &gpui_kit::KeyDownEvent, window: &mut Window, cx: &mut App| {
                // The keys choose among the candidates of the input method.
                if browse.read(cx).query.read(cx).is_composing() {
                    return;
                }
                let forward = match event.keystroke.key.as_str() {
                    "down" => true,
                    "up" => false,
                    "enter" if active.is_some() => {
                        cx.stop_propagation();
                        if let Some(at) = active {
                            pick(at, window, cx);
                        }
                        return;
                    }
                    "space" if browse.read(cx).list.is_focused(window) => {
                        cx.stop_propagation();
                        if let Some(at) = active {
                            pick(at, window, cx);
                        }
                        return;
                    }
                    _ => return,
                };
                cx.stop_propagation();
                browse.update(cx, |browse, cx| {
                    if let Some(at) = step(&enabled, active, forward) {
                        browse.active = Some(at);
                        let before = shown[..at].iter().filter(|shown| **shown).count();
                        browse.scroll.scroll_to_item(before);
                        cx.notify();
                    }
                });
            }
        };
        let view = f32::from(window.viewport_size().height);
        let most = match ui.touch {
            true => view * 0.8 - 60.,
            false => HEIGHT.min(view - 32.),
        };
        let used = AROUND + if self.searchable { SEARCH } else { 0. };
        let none = listed.is_empty();
        let empty = if self.loading {
            crate::locale().choice.loading
        } else {
            crate::locale().choice.empty
        };
        let list = div()
            .id("choices")
            .test_support()
            .role(Role::ListBox)
            .aria_label(self.title.clone())
            .track_focus(&browse.read(cx).list.clone().tab_index(0).tab_stop(true))
            .mx(px(-8.))
            .flex()
            .flex_col()
            .gap(px(4.))
            .max_h(px((most - used).max(120.)))
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .children(listed)
            .when(none, |s| s.child(ui.note(empty).py(px(16.)).text_center()));
        let search = self.searchable.then(|| {
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    ui.note(crate::locale().choice.search)
                        .text_color(colors.menu_ink()),
                )
                .child(ui.input(
                    (self.id.clone(), "query"),
                    crate::locale().choice.search,
                    &query,
                ))
        });
        let content = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .min_h_0()
            .on_key_down(keys)
            .children(search)
            .child(list);
        let searchable = self.searchable;
        TaskPanel {
            ui,
            id: self.id,
            title: self.title,
            description: self.description,
            width: WIDTH,
            current: self.current,
            draft,
            busy,
            status,
            ready: true,
            explicit,
            on_open: Some(Rc::new(move |window, cx| {
                let focus = browse.update(cx, |browse, cx| {
                    browse.active = None;
                    browse
                        .query
                        .update(cx, |query, cx| query.set_value("", window, cx));
                    match searchable {
                        true => browse.query.read(cx).focus_handle(cx),
                        false => browse.list.clone(),
                    }
                });
                // The surface takes the keyboard first as it opens.
                window.defer(cx, move |window, cx| {
                    window.defer(cx, move |window, cx| focus.focus(window, cx));
                });
            })),
        }
        .show(trigger, vec![content.into_any_element()], cx)
    }
}

fn item(ui: Controls, row: Row, active: bool, at: usize, pick: Pick) -> AnyElement {
    let disabled = row.disabled;
    let hover = ui.colors.overlay_hover;
    ui.list_row(row, active)
        .min_h(px(44.))
        .py(px(6.))
        .text_size(px(14.))
        .line_height(px(22.))
        .when(!disabled, |s| {
            s.hover(move |s| s.bg(hover))
                .on_click(move |_, window, cx| pick(at, window, cx))
        })
        .into_any_element()
}
