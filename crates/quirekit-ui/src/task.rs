//! A choice made in a panel of its own: a popover on a desktop, a drawer from
//! the bottom for a finger. It counts once the host has taken it.
use crate::{
    Button, ButtonKind, Controls, Side,
    handler::{Handler, Run},
};
use gpui_kit::{
    AnyElement, App, ElementId, Entity, Role, SharedString, TestSupportExt, Window, div,
    prelude::*, px,
};
use std::rc::Rc;

pub(crate) struct Session<D> {
    open: bool,
    /// Chosen, and not yet submitted.
    draft: D,
    /// Submitted, and waiting for the host.
    sent: bool,
    failed: bool,
}

/// Changes the draft and hands it to the host.
pub(crate) struct Draft<D: 'static> {
    state: Entity<Session<D>>,
    submit: Handler<D>,
}

impl<D> Clone for Draft<D> {
    fn clone(&self) -> Self {
        Self {
            state: self.state.clone(),
            submit: self.submit.clone(),
        }
    }
}

impl<D: Clone> Draft<D> {
    /// The draft `current` opens with. What was submitted is settled here:
    /// the panel closes unless it failed.
    pub(crate) fn new(
        id: &ElementId,
        current: &D,
        busy: bool,
        failed: bool,
        submit: Handler<D>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let state = window.use_keyed_state((id.clone(), "session"), cx, |_, _| Session {
            open: false,
            draft: current.clone(),
            sent: false,
            failed: false,
        });
        if state.read(cx).sent && !busy {
            state.update(cx, |state, _| {
                state.sent = false;
                state.failed = failed;
                state.open &= failed;
            });
        }
        Self { state, submit }
    }

    pub(crate) fn get<'a>(&self, cx: &'a App) -> &'a D {
        &self.state.read(cx).draft
    }

    pub(crate) fn is_open(&self, cx: &App) -> bool {
        self.state.read(cx).open
    }

    pub(crate) fn failed(&self, cx: &App) -> bool {
        self.state.read(cx).failed
    }

    pub(crate) fn set(&self, draft: D, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.draft = draft;
            cx.notify();
        });
    }

    pub(crate) fn send(&self, window: &mut Window, cx: &mut App) {
        let draft = self.state.update(cx, |state, cx| {
            state.sent = true;
            state.failed = false;
            cx.notify();
            state.draft.clone()
        });
        (self.submit)(&draft, window, cx);
    }

    fn open(&self, open: bool, current: &D, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            *state = Session {
                open,
                draft: current.clone(),
                sent: false,
                failed: false,
            };
            cx.notify();
        });
    }
}

/// What the panel around the choices shows.
pub(crate) struct TaskPanel<D: 'static> {
    pub ui: Controls,
    pub id: ElementId,
    pub title: SharedString,
    pub description: Option<SharedString>,
    /// Width of the popover.
    pub width: f32,
    /// What the host has, which the panel opens with.
    pub current: D,
    pub draft: Draft<D>,
    pub busy: bool,
    /// What the last line says, and whether it is an alarm.
    pub status: (SharedString, bool),
    /// Whether the draft can be submitted.
    pub ready: bool,
    /// Whether the choice waits for a button.
    pub explicit: bool,
    /// Runs when the panel opens.
    pub on_open: Option<Run>,
}

impl<D: Clone + 'static> TaskPanel<D> {
    /// The line that says where the choice stands, and the buttons.
    fn footer(&self, cx: &App) -> AnyElement {
        let (ui, colors, busy) = (self.ui, self.ui.colors, self.busy);
        let failed = self.draft.failed(cx);
        let (text, alert) = self.status.clone();
        let status = div()
            .id("task-status")
            .test_support()
            .role(if alert { Role::Alert } else { Role::Status })
            .aria_label(text.clone())
            .flex_1()
            .min_w_0()
            .text_size(px(12.))
            .line_height(px(20.))
            .text_color(if alert {
                colors.error
            } else {
                colors.menu_ink()
            })
            .child(text);
        let (draft, current) = (self.draft.clone(), self.current.clone());
        let cancel = ui
            .button(
                "task-cancel",
                crate::locale().common.cancel,
                ButtonKind::Neutral,
            )
            .disabled(busy)
            .on_click(move |_, _, cx| draft.open(false, &current, cx));
        let draft = self.draft.clone();
        let confirm = (self.explicit || failed).then(|| {
            ui.button(
                "task-confirm",
                if failed {
                    crate::locale().common.retry
                } else {
                    crate::locale().common.done
                },
                ButtonKind::Primary,
            )
            .disabled(busy || !self.ready)
            .on_click(move |_, window, cx| draft.send(window, cx))
        });
        div()
            .flex()
            .flex_wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .child(status)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .gap(px(6.))
                    .child(cancel)
                    .children(confirm),
            )
            .into_any_element()
    }

    pub(crate) fn show(self, trigger: Button, content: Vec<AnyElement>, cx: &App) -> AnyElement {
        let footer = self.footer(cx);
        let (ui, busy) = (self.ui, self.busy);
        let open = self.draft.is_open(cx);
        let (draft, current, on_open) = (self.draft, self.current, self.on_open);
        let set = Rc::new(move |open: bool, window: &mut Window, cx: &mut App| {
            if busy {
                return;
            }
            draft.open(open, &current, cx);
            if let Some(run) = on_open.as_ref().filter(|_| open) {
                run(window, cx);
            }
        });
        if !ui.touch {
            return ui
                .popover(self.id, trigger)
                .title(self.title)
                .when_some(self.description, |s, text| s.description(text))
                .task()
                .width(self.width)
                .open(open)
                .on_open_change(move |&open, window, cx| set(open, window, cx))
                .children(content)
                .child(footer)
                .into_any_element();
        }
        let close = set.clone();
        let sheet = ui
            .dialog(self.id, self.title, open, move |window, cx| {
                close(false, window, cx);
            })
            .side(Side::Bottom)
            .when_some(self.description, |s, text| s.description(text))
            .children(content)
            .action(footer);
        div()
            .child(trigger.on_click(move |_, window, cx| set(true, window, cx)))
            .child(sheet)
            .into_any_element()
    }
}
