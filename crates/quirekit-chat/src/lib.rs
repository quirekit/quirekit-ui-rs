//! Conversations: a list of messages, what messages are made of, and the box to write one.
//!
//! The host gives data and receives events. Nothing here talks to a model.
// The GPUI derive macros resolve their traits through the canonical crate name.
extern crate gpui_kit as gpui;

mod actions;
mod composer;
mod confirmation;
mod controls;
mod keep;
mod list;
mod message;
mod model;
mod process;
mod question;
mod sources;

pub use actions::{Branches, MessageActions};
pub use composer::{
    Candidate, Composer, ComposerEvent, ComposerLook, ComposerView, Draft, Incoming, Mention,
};
pub use controls::ChatControls;
pub use list::{History, MessageList, MessageListView};
pub use message::{MessageView, PartView};
pub use model::*;

use gpui_kit::{
    App, Context, Div, Entity, Rgba, SharedString, Subscription, Window, div, prelude::*, px,
};
use keep::Keep;
use quirekit_ui::{AttachmentAction, Colors, Controls, Tone};
use std::rc::Rc;

/// Where something happened. A step of a process is `process/step`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    pub message: SharedString,
    /// Empty when it concerns the message as a whole.
    pub part: SharedString,
}

/// What the reader asks for. Nothing changes until the host updates the data.
#[derive(Clone, Debug, PartialEq)]
pub enum ChatEvent {
    Action {
        place: Place,
        action: SharedString,
    },
    /// Show another version, counted from zero.
    Branch {
        message: SharedString,
        index: usize,
    },
    /// Allow or deny a [`Confirmation`].
    Decide {
        place: Place,
        allow: bool,
    },
    /// Complete answers to a [`Question`].
    Answer {
        place: Place,
        answers: Vec<Answer>,
    },
    /// Show the fields of a [`Question`] that is only a button.
    OpenQuestion(Place),
    Attachment {
        place: Place,
        attachment: SharedString,
        act: AttachmentAction,
    },
    Source {
        place: Place,
        source: SharedString,
    },
    /// A link in the text.
    Link(SharedString),
    /// The button above the first message.
    LoadOlder,
    /// Whether the list now stays at the newest message.
    Following(bool),
}

type Emit = Rc<dyn Fn(ChatEvent, &mut Window, &mut App)>;

/// What every piece of a message needs to draw itself and to report.
#[derive(Clone)]
struct Scene {
    ui: Controls,
    place: Place,
    keep: Entity<Keep>,
    emit: Emit,
}

impl Scene {
    fn colors(&self) -> Colors {
        self.ui.colors()
    }

    /// A name for an element that no other piece of the message has.
    fn id(&self, name: &str) -> SharedString {
        format!("{}/{name}", self.place.part).into()
    }

    /// The scene of a step.
    fn step(&self, id: &str) -> Self {
        let mut scene = self.clone();
        scene.place.part = match self.place.part.is_empty() {
            true => id.to_owned().into(),
            false => format!("{}/{id}", self.place.part).into(),
        };
        scene
    }
}

/// Inks and faces of a conversation that the controls have no name for.
trait ChatColors {
    /// Text next to the main text, such as a description.
    fn second(self) -> Rgba;
    /// Details and counts.
    fn third(self) -> Rgba;
    /// Rows and buttons that should not draw attention.
    fn quiet(self) -> Rgba;
    /// Behind a bubble, a card or code.
    fn bubble(self) -> Rgba;
    /// Between rows and around small cards.
    fn hairline(self) -> Rgba;
    fn danger(self) -> Rgba;
}

impl ChatColors for Colors {
    fn second(self) -> Rgba {
        self.menu_ink()
    }

    fn third(self) -> Rgba {
        self.tool().ink
    }

    fn quiet(self) -> Rgba {
        self.choice.muted
    }

    fn bubble(self) -> Rgba {
        if self.dark {
            self.surface
        } else {
            self.workspace
        }
    }

    fn hairline(self) -> Rgba {
        self.choice.border
    }

    fn danger(self) -> Rgba {
        self.tone(Tone::Danger).text
    }
}

/// Text in one of the two small sizes.
fn small(compact: bool) -> Div {
    let (size, line) = if compact { (13., 21.) } else { (12., 20.) };
    div().text_size(px(size)).line_height(px(line))
}

/// Draws the current view again whenever `entity` changes.
fn watch<T: 'static>(entity: &Entity<T>, window: &mut Window, cx: &mut App) {
    let id = ("watch", entity.entity_id());
    window.use_keyed_state(id, cx, |_, cx: &mut Context<Subscription>| {
        cx.observe(entity, |_, _, cx| cx.notify())
    });
}
