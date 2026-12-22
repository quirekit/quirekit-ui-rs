//! Conversation parts drawn with the shared controls.

use crate::{
    Action, Branches, Composer, ComposerView, Message, MessageActions, MessageList,
    MessageListView, MessageView, Part, PartView,
};
use gpui_kit::{App, ElementId, Entity, SharedString, Window, prelude::*};
use quirekit_ui::{Button, ButtonKind, Controls, IconName};
use std::rc::Rc;

/// What [`Controls`] draws of a conversation.
pub trait ChatControls {
    fn message(self, message: impl Into<Rc<Message>>) -> MessageView;

    /// A step, a request or any other part by itself, such as in a panel.
    fn part(self, part: Part) -> PartView;

    /// Place it in a parent with a definite height.
    fn message_list(self, list: &Entity<MessageList>) -> MessageListView;

    /// Reports the id of the action.
    fn message_actions(
        self,
        id: impl Into<ElementId>,
        actions: impl IntoIterator<Item = Action>,
        select: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> MessageActions;

    /// Switches between the versions of an answer. Counts from zero; hidden when there is one.
    fn branches(
        self,
        id: impl Into<ElementId>,
        index: usize,
        count: usize,
        change: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Branches;

    fn composer(self, composer: &Entity<Composer>) -> ComposerView;

    /// One round button that sends, and stops while `busy`.
    fn send_button(self, id: impl Into<ElementId>, busy: bool) -> Button;
}

impl ChatControls for Controls {
    fn message(self, message: impl Into<Rc<Message>>) -> MessageView {
        MessageView::new(self, message.into())
    }

    fn part(self, part: Part) -> PartView {
        PartView::new(self, part)
    }

    fn message_list(self, list: &Entity<MessageList>) -> MessageListView {
        MessageListView::new(self, list.clone())
    }

    fn message_actions(
        self,
        id: impl Into<ElementId>,
        actions: impl IntoIterator<Item = Action>,
        select: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> MessageActions {
        MessageActions::new(
            self,
            id.into(),
            actions.into_iter().collect(),
            Rc::new(select),
        )
    }

    fn branches(
        self,
        id: impl Into<ElementId>,
        index: usize,
        count: usize,
        change: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Branches {
        Branches::new(self, id.into(), (index, count), Rc::new(change))
    }

    fn composer(self, composer: &Entity<Composer>) -> ComposerView {
        ComposerView::new(self, composer.clone())
    }

    fn send_button(self, id: impl Into<ElementId>, busy: bool) -> Button {
        let (label, icon) = match busy {
            true => ("停止", IconName::Stop),
            false => ("发送", IconName::ArrowUp),
        };
        self.icon_button(id, label, icon, ButtonKind::Primary)
            .rounded_full()
    }
}
