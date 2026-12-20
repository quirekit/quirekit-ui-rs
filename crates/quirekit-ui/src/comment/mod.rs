//! Discussions of a passage: a card for each, a place to write a new one, and
//! the margin they stand in. The host keeps the messages and what is being
//! written, and does what is asked for.
mod change;
mod draft;
mod field;
mod mark;
mod mention;
mod rail;
mod row;
mod thread;
mod time;

pub use change::{ChangeCard, ChangeEvent};
pub use draft::CommentDraft;
pub use mark::ReviewMark;
pub use mention::{CommentMention, CommentPeople};
pub use rail::CommentRail;
pub use row::{ReviewMore, ReviewRow};
pub use thread::CommentThread;
pub use time::written_on;

use crate::{Controls, short::short, theme::mix};
use gpui_kit::{Div, ImageSource, Rgba, SharedString, div, prelude::*, px};

/// One message. The first of a discussion is what it started with.
#[derive(Clone)]
pub struct CommentMessage {
    id: SharedString,
    author: SharedString,
    /// ISO 8601.
    time: SharedString,
    body: SharedString,
    avatar: Option<ImageSource>,
    badge: Option<SharedString>,
    edited: bool,
    editable: bool,
    deletable: bool,
}

impl CommentMessage {
    /// `time` is in ISO 8601.
    pub fn new(
        id: impl Into<SharedString>,
        author: impl Into<SharedString>,
        time: impl Into<SharedString>,
        body: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            author: author.into(),
            time: time.into(),
            body: body.into(),
            avatar: None,
            badge: None,
            edited: false,
            editable: false,
            deletable: false,
        }
    }

    setters! {
        /// A picture of the author.
        maybe avatar: ImageSource;
        /// A word after the name, such as AI for an assistant.
        maybe badge: SharedString;
        /// Whether it was changed after it was posted.
        value edited: bool;
        /// Whether the reader may rewrite it.
        value editable: bool;
        /// Whether the reader may remove it. The first one takes all with it.
        value deletable: bool;
    }
}

/// What a discussion is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommentQuote {
    /// The words themselves.
    Text(SharedString),
    /// A place between words.
    Point,
    /// The words were deleted.
    Deleted,
    /// The words cannot be found.
    Unavailable,
    /// One of the last three in the words of the product.
    Label(SharedString),
}

impl CommentQuote {
    fn text(&self) -> SharedString {
        match self {
            Self::Text(text) | Self::Label(text) => text.clone(),
            Self::Point => crate::locale().comment.point.into(),
            Self::Deleted => crate::locale().comment.deleted.into(),
            Self::Unavailable => crate::locale().comment.unavailable.into(),
        }
    }
}

/// What someone did with a discussion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommentEvent {
    /// Show the discussion and its passage.
    Activate,
    /// Mark it as settled.
    Resolve,
    /// Take it up again.
    Reopen,
    /// Send what is in the reply.
    Reply,
    /// Leave the reply, and forget what is in it.
    CancelReply,
    /// Rewrite this message. The host then gives the text to change.
    StartEdit(SharedString),
    /// Keep the text that was changed.
    SaveEdit,
    /// Leave the message as it was.
    CancelEdit,
    /// Remove this message.
    Delete(SharedString),
    /// Go to the discussion before.
    Previous,
    /// Go to the discussion after.
    Next,
    /// Open the link of a person named in a message. It is a path, a page or
    /// an address to write to.
    OpenMention(SharedString),
}

/// Side of the picture of an author.
const AVATAR: f32 = 20.;

/// The passage, beside a line.
fn quote(ui: Controls, quote: &CommentQuote) -> Div {
    let colors = ui.colors;
    let plain = matches!(quote, CommentQuote::Text(_));
    div()
        .relative()
        .w_full()
        .pl(px(9.))
        .text_size(px(12.))
        .line_height(px(20.))
        .text_color(colors.muted)
        .child(
            div()
                .absolute()
                .left_0()
                .top(px(1.))
                .bottom(px(1.))
                .w(px(2.))
                .rounded(px(1.))
                .bg(colors.rule()),
        )
        .child(
            div()
                .line_clamp(2)
                .when(!plain, |s| s.italic())
                .child(short(quote.text())),
        )
}

/// The edge of a card at rest, under the pointer, and while it is active.
fn edges(ui: Controls) -> [Rgba; 3] {
    let colors = ui.colors;
    [
        colors.rule(),
        mix(colors.rule(), colors.primary, 0.28),
        mix(colors.line, colors.primary, 0.72),
    ]
}
