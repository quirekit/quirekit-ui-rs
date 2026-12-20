use super::{GAP, appear};
use crate::handler::Handler;
use crate::{ButtonKind, ButtonLook, Choice, Controls};
use gpui_kit::{
    App, ElementId, Entity, SharedString, TestSupportExt, Window, base,
    component::input::InputState, prelude::*, px,
};
use std::rc::Rc;

/// A select with a search box, for lists too long to read through.
#[derive(IntoElement)]
pub struct Combobox<T: PartialEq + 'static> {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    query: Entity<InputState>,
    choices: Vec<Choice<T>>,
    /// Titles and the choices they start at.
    groups: Vec<(SharedString, usize)>,
    selected: Vec<T>,
    multiple: bool,
    placeholder: SharedString,
    disabled: bool,
    width: f32,
    list_width: Option<f32>,
    typed: Option<Typed<T>>,
    change: Handler<T>,
}

/// Makes a choice out of the text typed, if it can be one.
type Typed<T> = Rc<dyn Fn(&str) -> Option<Choice<T>>>;

impl Controls {
    /// The query has its own input state. It is cleared whenever the list opens.
    pub fn combobox<T: PartialEq + 'static>(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        query: &Entity<InputState>,
        choices: impl IntoIterator<Item = Choice<T>>,
        selected: impl IntoIterator<Item = T>,
        change: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> Combobox<T> {
        Combobox {
            ui: self,
            id: id.into(),
            label: label.into(),
            query: query.clone(),
            choices: choices.into_iter().collect(),
            groups: Vec::new(),
            selected: selected.into_iter().collect(),
            multiple: false,
            placeholder: crate::locale().common.placeholder.into(),
            disabled: false,
            width: 240.,
            list_width: None,
            typed: None,
            change: Rc::new(change),
        }
    }
}

impl<T: PartialEq + 'static> Combobox<T> {
    setters! {
        /// Keep the list open after a choice. The host toggles each value.
        flag multiple;
        /// Show it as unavailable and ignore input.
        value disabled: bool;
        /// Width of the button, and of the list unless it has its own.
        value width: f32;
        /// Width of the list, for names too long for the button.
        some list_width: f32;
    }

    /// Add choices under a title. It shows while any of them is found.
    pub fn group(
        mut self,
        title: impl Into<SharedString>,
        choices: impl IntoIterator<Item = Choice<T>>,
    ) -> Self {
        self.groups.push((title.into(), self.choices.len()));
        self.choices.extend(choices);
        self
    }

    /// Offer the text typed as a value of its own, before the rows it finds.
    pub fn typed(mut self, choice: impl Fn(&str) -> Option<Choice<T>> + 'static) -> Self {
        self.typed = Some(Rc::new(choice));
        self
    }

    /// Shown while nothing is chosen.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }
}

impl<T: PartialEq + 'static> RenderOnce for Combobox<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let visible = window.use_keyed_state((self.id.clone(), "open"), cx, |_, _| false);
        // Where the keyboard returns after a choice closes the list.
        let focus =
            window.use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone();
        let open = *visible.read(cx) && !self.disabled;
        let names: Vec<_> = self
            .choices
            .iter()
            .filter(|choice| self.selected.contains(&choice.value))
            .map(|choice| choice.label.to_string())
            .collect();
        let empty = names.is_empty();
        let text: SharedString = match names.len() {
            0 => self.placeholder,
            1 | 2 => names.join(crate::locale().separator).into(),
            count => (crate::locale().common.and_more)(&names[0], count).into(),
        };
        let width = px(self.width);
        let list_width = self.list_width.map_or(width, px);
        let trigger = ui
            .button(
                (self.id.clone(), "trigger"),
                text.clone(),
                ButtonKind::Neutral,
            )
            .look(ButtonLook::Outline)
            .disabled(self.disabled)
            .track_focus(&focus)
            .field(
                crate::locale().said(&self.label, &text),
                width,
                px(0.),
                empty,
            );
        if self.disabled {
            return trigger.into_any_element();
        }
        let (query, change, shown) = (self.query.clone(), self.change, visible.clone());
        let (id, label, multiple) = (self.id.clone(), self.label, self.multiple);
        let typed = self.typed.filter(|_| open).and_then(|typed| {
            let typed = typed(query.read(cx).value().trim())?;
            let listed = self
                .choices
                .iter()
                .any(|choice| choice.value == typed.value && choice.label == typed.label);
            (!listed).then_some(typed)
        });
        let mut groups = self.groups;
        if typed.is_some() {
            groups.iter_mut().for_each(|(_, start)| *start += 1);
        }
        let choices = typed.into_iter().chain(self.choices);
        let finder = open.then(|| {
            ui.finder(
                (id, "finder"),
                label,
                &query,
                choices,
                &self.selected,
                move |value, window, cx| {
                    if !multiple {
                        shown.update(cx, |open, cx| {
                            *open = false;
                            cx.notify();
                        });
                        focus.focus(window, cx);
                    }
                    change(value, window, cx);
                },
            )
            .titles(groups)
            .beside()
        });
        base::Popover::new((self.id, "popup"))
            .offset(px(GAP))
            .trigger(trigger)
            .open(open)
            .on_open_change(move |&next, window, cx| {
                visible.update(cx, |open, cx| {
                    *open = next;
                    cx.notify();
                });
                if next {
                    query.update(cx, |query, cx| query.set_value("", window, cx));
                    let query = query.clone();
                    // The popover focuses itself first. Typing should reach the search box.
                    window.defer(cx, move |window, cx| {
                        query.update(cx, |query, cx| query.focus(window, cx));
                    });
                }
            })
            .when_some(finder, |s, finder| {
                let finder = std::cell::RefCell::new(Some(finder));
                s.content(move |_, _, cx| {
                    let panel = ui
                        .overlay()
                        .id("list")
                        .test_support()
                        .w(list_width)
                        .overflow_hidden()
                        .children(finder.take());
                    appear(panel, "combobox-enter", cx)
                })
            })
            .into_any_element()
    }
}
