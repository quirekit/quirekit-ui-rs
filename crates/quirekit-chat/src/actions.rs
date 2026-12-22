use super::{Action, ChatEvent, Scene};
use crate::{ChatColors, ChatControls};
use gpui_kit::{
    App, ClipboardItem, ElementId, Role, SharedString, Window,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};
use quirekit_ui::{
    Button, ButtonKind, ControlSize, Controls, IconName, MenuItem, internal::Handler, setters,
};
use std::time::Duration;

/// How long a copy button shows that it has copied.
const COPIED: Duration = Duration::from_millis(1500);

/// A small button that stays quiet until the pointer reaches it.
pub(super) fn quiet_button(
    ui: Controls,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon: IconName,
) -> Button {
    ui.sized(ControlSize::Xs)
        .icon_button(id, label, icon, ButtonKind::Ghost)
        .text_color(ui.colors().quiet())
}

/// Copies `text` and says so for a moment.
#[derive(IntoElement)]
pub(super) struct CopyButton {
    pub ui: Controls,
    pub id: ElementId,
    pub label: SharedString,
    pub text: SharedString,
}

impl RenderOnce for CopyButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let copied = window.use_keyed_state((self.id.clone(), "copied"), cx, |_, _| 0u32);
        let done = *copied.read(cx) != 0;
        let (label, icon) = match done {
            true => ("已复制".into(), IconName::Check),
            false => (self.label, IconName::Copy),
        };
        quiet_button(self.ui, self.id, label, icon).on_click(move |_, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(self.text.to_string()));
            let press = copied.update(cx, |copied, cx| {
                *copied = copied.wrapping_add(1).max(1);
                cx.notify();
                *copied
            });
            let copied = copied.downgrade();
            cx.spawn(async move |cx| {
                cx.background_executor().timer(COPIED).await;
                // A later press starts its own wait.
                let _ = copied.update(cx, |copied, cx| {
                    if *copied == press {
                        *copied = 0;
                        cx.notify();
                    }
                });
            })
            .detach();
        })
    }
}

/// Small buttons for what can be done with a message. Minor ones are in a menu at the end.
#[derive(IntoElement)]
pub struct MessageActions {
    ui: Controls,
    id: ElementId,
    actions: Vec<Action>,
    live: bool,
    copy: Option<SharedString>,
    select: Handler<SharedString>,
}

impl MessageActions {
    pub(crate) fn new(
        ui: Controls,
        id: ElementId,
        actions: Vec<Action>,
        select: Handler<SharedString>,
    ) -> Self {
        Self {
            ui,
            id,
            actions,
            live: false,
            copy: None,
            select,
        }
    }
}

impl Branches {
    /// `index` of `count` versions.
    pub(crate) fn new(
        ui: Controls,
        id: ElementId,
        (index, count): (usize, usize),
        change: Handler<usize>,
    ) -> Self {
        Self {
            ui,
            id,
            index,
            count,
            disabled: false,
            change,
        }
    }
}

impl MessageActions {
    setters! {
        /// The message is still arriving, which decides what is offered.
        value live: bool;
        /// Put a button first that copies this text.
        maybe copy: SharedString;
    }

    pub(super) fn is_empty(&self) -> bool {
        (self.copy.is_none() || self.live) && !self.actions.iter().any(|it| it.offered(self.live))
    }
}

/// The actions of a message or a step, reported as events.
pub(super) fn scene_actions(scene: &Scene, actions: &[Action], live: bool) -> MessageActions {
    let (emit, place) = (scene.emit.clone(), scene.place.clone());
    scene
        .ui
        .message_actions(
            scene.id("actions"),
            actions.to_vec(),
            move |action, window, cx| {
                let (place, action) = (place.clone(), action.clone());
                emit(ChatEvent::Action { place, action }, window, cx);
            },
        )
        .live(live)
}

impl RenderOnce for MessageActions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (ui, select) = (self.ui, self.select);
        let copy = self.copy.filter(|_| !self.live).map(|text| CopyButton {
            ui,
            id: "copy".into(),
            label: "复制消息".into(),
            text,
        });
        let live = self.live;
        let (minor, shown): (Vec<_>, Vec<_>) = self
            .actions
            .into_iter()
            .filter(|action| action.offered(live))
            .partition(|action| action.minor && action.pressed.is_none());
        let buttons = shown.into_iter().map(|action| {
            let pressed = action.pressed == Some(true);
            let small = ui.sized(ControlSize::Xs);
            let button = match action.icon {
                Some(icon) => quiet_button(ui, action.id.clone(), action.label, icon),
                None => small
                    .button(action.id.clone(), action.label, ButtonKind::Ghost)
                    .text_size(px(12.))
                    .px(px(6.))
                    .text_color(ui.colors().quiet()),
            };
            let (id, select) = (action.id, select.clone());
            button
                .when_some(action.pressed, |s, on| s.toggled(on))
                .when(pressed, |s| {
                    s.bg(ui.colors().tool().selected)
                        .text_color(ui.colors().text)
                })
                .disabled(action.disabled)
                .on_click(move |_, window, cx| select(&id, window, cx))
        });
        let buttons: Vec<_> = buttons.collect();
        let more = (!minor.is_empty()).then(|| {
            let items = minor.into_iter().map(|action| {
                let (id, select) = (action.id, select.clone());
                MenuItem::new(action.label)
                    .disabled(action.disabled)
                    .when_some(action.icon, |s, icon| s.icon(icon))
                    .when(action.danger, MenuItem::danger)
                    .on_select(move |window, cx| select(&id, window, cx))
            });
            let trigger = quiet_button(ui, "more", "更多操作", IconName::MoreHorizontal);
            ui.menu("more-menu", trigger, items)
        });
        div()
            .id(self.id)
            .role(Role::Toolbar)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.))
            .children(copy)
            .children(buttons)
            .children(more)
    }
}

/// Two arrows with the current version between them.
#[derive(IntoElement)]
pub struct Branches {
    ui: Controls,
    id: ElementId,
    index: usize,
    count: usize,
    disabled: bool,
    change: Handler<usize>,
}

impl Branches {
    setters! {
        value disabled: bool;
    }
}

impl RenderOnce for Branches {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (ui, index, count) = (self.ui, self.index, self.count);
        let row = div().id(self.id).flex().flex_none().items_center();
        if count < 2 {
            return row;
        }
        let step = |id: &'static str, label, icon, to: Option<usize>| {
            let change = self.change.clone();
            quiet_button(ui, id, label, icon)
                .disabled(self.disabled || to.is_none())
                .on_click(move |_, window, cx| {
                    if let Some(to) = to {
                        change(&to, window, cx);
                    }
                })
        };
        let previous = index.checked_sub(1);
        let next = Some(index + 1).filter(|&next| next < count);
        row.role(Role::Group)
            .aria_label(format!("版本 {} / {count}", index + 1))
            .gap(px(2.))
            .child(step(
                "previous",
                "上一个版本",
                IconName::ChevronLeft,
                previous,
            ))
            .child(
                super::small(false)
                    .text_color(ui.colors().third())
                    .text_center()
                    .child(quirekit_ui::steady(
                        format!("{} / {count}", index + 1),
                        [format!("{count} / {count}")],
                    )),
            )
            .child(step("next", "下一个版本", IconName::ChevronRight, next))
    }
}

/// An icon at the size of a step.
pub(super) fn mark(icon: IconName) -> Icon {
    Icon::new(icon).with_size(px(16.)).flex_none()
}
