//! Where a comment is written, with the people offered after an @.
use super::{
    CommentMention, CommentPeople,
    mention::{OFFERED, People, marked, matching, typed},
};
use crate::{ButtonKind, ControlSize, Controls, handler::Run, overlay::step, short::short};
use gpui_kit::{
    App, Context, Div, ElementId, Entity, Focusable, Role, SharedString, Stateful, Task,
    TestSupportExt, Window,
    component::input::{Enter, Escape, IndentInline, MoveDown, MoveUp, TextareaState},
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

#[derive(Default)]
struct Offer {
    /// Where the @ is and what followed it when the list was last used.
    query: Option<(usize, String)>,
    active: usize,
    /// Whether Escape closed the list for that query.
    closed: bool,
    /// Who was found for the query: nothing while looking, `None` inside if it failed.
    found: Option<Option<Vec<CommentMention>>>,
    search: Option<Task<()>>,
}

impl Offer {
    /// The list for what is typed now.
    fn new(query: Option<(usize, String)>, people: &CommentPeople, cx: &mut Context<Self>) -> Self {
        let mut offer = Self {
            query,
            ..Self::default()
        };
        if let (Some((_, name)), People::Found(find)) = (&offer.query, &people.0) {
            let search = find(name, cx);
            offer.search = Some(cx.spawn(async move |this, cx| {
                let found = search.await;
                let _ = this.update(cx, |offer, cx| {
                    offer.found = Some(found.map(|mut people| {
                        people.truncate(OFFERED);
                        people
                    }));
                    offer.search = None;
                    cx.notify();
                });
            }));
        }
        offer
    }
}

pub(super) struct Field {
    pub ui: Controls,
    pub id: &'static str,
    pub label: SharedString,
    pub input: Entity<TextareaState>,
    /// Rows when empty, and at most.
    pub rows: (u16, u16),
    pub busy: bool,
    pub people: CommentPeople,
    pub submit: Run,
    pub cancel: Run,
}

/// Put `person` in place of the @ and what follows it.
fn insert(
    input: &Entity<TextareaState>,
    at: usize,
    person: &CommentMention,
    window: &mut Window,
    cx: &mut App,
) {
    let link = format!("{} ", person.link());
    input.update(cx, |input, cx| {
        let end = input.cursor();
        input.set_selected_range(at..end, cx);
        input.replace(link, window, cx);
        input.focus(window, cx);
    });
    mark(input, cx);
}

/// Make everyone the text names one piece, however the text came to be there.
/// It stays the text that is saved.
fn mark(input: &Entity<TextareaState>, cx: &mut App) {
    let state = input.read(cx);
    if state.is_composing() {
        return;
    }
    let content = marked(state.value());
    if state.tokens() != content.tokens() {
        // A caret inside a name keeps it as text until it leaves.
        let _ = input.update(cx, |input, cx| input.set_tokens(content, cx));
    }
}

impl Field {
    pub(crate) fn draw(self, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let (ui, colors) = (self.ui, self.ui.colors);
        mark(&self.input, cx);
        let offer = window.use_keyed_state((ElementId::from(self.id), "offer"), cx, |_, _| {
            Offer::default()
        });
        let found = {
            let input = self.input.read(cx);
            let focused = input.focus_handle(cx).is_focused(window);
            let text = input.value();
            let range = input.selected_range();
            let usable = focused && range.is_empty() && !self.people.is_empty() && !self.busy;
            usable
                .then(|| typed(&text, input.cursor()))
                .flatten()
                .map(|(at, name)| (at, name.to_owned()))
        };
        if offer.read(cx).query != found {
            offer.update(cx, |offer, cx| {
                *offer = Offer::new(found.clone(), &self.people, cx);
            });
        }
        let found = found.filter(|_| !offer.read(cx).closed);
        let at = found.as_ref().map(|(at, _)| *at);
        let answer = match (&found, &self.people.0) {
            (None, _) => Some(Some(Vec::new())),
            (Some((_, name)), People::Known(people)) => Some(Some(matching(people, name))),
            (Some(_), People::Found(_)) => offer.read(cx).found.clone(),
        };
        let nobody = match &answer {
            None => crate::locale().comment.finding,
            Some(None) => crate::locale().comment.not_found,
            Some(Some(_)) => crate::locale().comment.nobody,
        };
        let people = Rc::new(answer.flatten().unwrap_or_default());
        let active = offer.read(cx).active;
        let list = found.is_some().then(|| {
            let rows = people.iter().enumerate().map(|(row, person)| {
                let (input, person) = (self.input.clone(), person.clone());
                let over = offer.clone();
                div()
                    .id(("mention", row))
                    .test_support()
                    .role(Role::ListBoxOption)
                    .aria_label(person.name.clone())
                    .aria_selected(row == active)
                    .flex()
                    .items_baseline()
                    .gap(px(6.))
                    .px(px(6.))
                    .py(px(4.))
                    .rounded(px(4.))
                    .cursor_pointer()
                    .text_size(px(13.))
                    .line_height(px(21.))
                    .when(row == active, |s| s.bg(colors.overlay_hover))
                    .child(
                        div()
                            .truncate()
                            .text_color(colors.text)
                            .font_weight(crate::MEDIUM)
                            .child(short(person.name.clone())),
                    )
                    .children(
                        person
                            .description
                            .clone()
                            .map(|text| ui.note(text).min_w_0().truncate()),
                    )
                    .on_hover(move |inside, _, cx| {
                        if *inside {
                            over.update(cx, |offer, cx| {
                                offer.active = row;
                                cx.notify();
                            });
                        }
                    })
                    // The field keeps the keyboard.
                    .on_mouse_down(gpui_kit::MouseButton::Left, move |_, window, cx| {
                        window.prevent_default();
                        cx.stop_propagation();
                        insert(&input, at.unwrap_or_default(), &person, window, cx);
                    })
            });
            div()
                .id("mentions")
                .test_support()
                .role(Role::ListBox)
                .aria_label(crate::locale().comment.mention)
                .mt(px(4.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .p(px(4.))
                .rounded(px(6.))
                .border_1()
                .border_color(colors.rule())
                .bg(colors.overlay)
                .shadow(crate::overlay::shadows(colors, false))
                .children(rows)
                .when(people.is_empty(), |s| {
                    s.child(
                        ui.note(nobody)
                            .id("mentions-status")
                            .test_support()
                            .role(Role::Status)
                            .aria_label(nobody)
                            .px(px(6.))
                            .py(px(4.)),
                    )
                })
        });
        let offers = !people.is_empty();
        let move_by = |forward: bool| {
            let (offer, enabled) = (offer.clone(), vec![true; people.len()]);
            move |cx: &mut App| {
                cx.stop_propagation();
                offer.update(cx, |offer, cx| {
                    offer.active = step(&enabled, Some(offer.active), forward).unwrap_or(0);
                    cx.notify();
                });
            }
        };
        let (up, down) = (move_by(false), move_by(true));
        let take = {
            let (input, people, offer) = (self.input.clone(), people.clone(), offer.clone());
            move |window: &mut Window, cx: &mut App| {
                let Some(person) = people.get(offer.read(cx).active) else {
                    return false;
                };
                cx.stop_propagation();
                insert(&input, at.unwrap_or_default(), person, window, cx);
                true
            }
        };
        let tab = take.clone();
        let (writes, leaves) = (self.input.clone(), self.input.clone());
        let (submit, cancel) = (self.submit, self.cancel);
        let open = found.is_some();
        let again = offer.clone();
        div()
            .id((ElementId::from(self.id), "field"))
            .w_full()
            .capture_action(move |action: &Enter, window, cx| {
                if writes.read(cx).is_composing() {
                    return;
                }
                if action.secondary {
                    cx.stop_propagation();
                    submit(window, cx);
                } else if !action.shift {
                    take(window, cx);
                }
            })
            .capture_action(move |_: &Escape, window, cx| {
                if leaves.read(cx).is_composing() {
                    return;
                }
                cx.stop_propagation();
                if open {
                    offer.update(cx, |offer, cx| {
                        offer.closed = true;
                        cx.notify();
                    });
                } else {
                    cancel(window, cx);
                }
            })
            .when(offers, |s| {
                s.capture_action(move |_: &MoveUp, _, cx| up(cx))
                    .capture_action(move |_: &MoveDown, _, cx| down(cx))
                    .capture_action(move |_: &IndentInline, window, cx| {
                        tab(window, cx);
                    })
            })
            .child(
                div()
                    // A press at the end of a name looks again after a failure.
                    .capture_any_mouse_up(move |_, _, cx| {
                        let state = again.read(cx);
                        if state.closed || matches!(state.found, Some(None)) {
                            again.update(cx, |offer, cx| {
                                *offer = Offer::default();
                                cx.notify();
                            });
                        }
                    })
                    .child(
                        ui.sized(ControlSize::Sm)
                            .textarea(self.id, self.label, &self.input, self.rows.0)
                            .grow(self.rows.1)
                            .disabled(self.busy),
                    ),
            )
            .children(list)
    }
}

/// The buttons under a field: one to leave it and one that sends.
pub(super) fn buttons(
    ui: Controls,
    send: impl Into<SharedString>,
    (hinted, ready, busy): (bool, bool, bool),
    submit: Run,
    cancel: Run,
    cx: &App,
) -> Div {
    div()
        .flex()
        .flex_wrap()
        .w_full()
        .items_center()
        .justify_end()
        .gap(px(4.))
        .when(hinted && !ui.touch, |s| {
            let keys = if cx.platform_info().is_mac() {
                crate::locale().comment.send_command
            } else {
                crate::locale().comment.send_control
            };
            s.child(ui.note(keys).mr_auto())
        })
        .child(
            ui.button(
                "comment-cancel",
                crate::locale().common.cancel,
                ButtonKind::Neutral,
            )
            .disabled(busy)
            .on_click(move |_, window, cx| cancel(window, cx)),
        )
        .child(
            ui.button("comment-submit", send, ButtonKind::Primary)
                .loading(busy)
                .disabled(!ready)
                .on_click(move |_, window, cx| submit(window, cx)),
        )
}
