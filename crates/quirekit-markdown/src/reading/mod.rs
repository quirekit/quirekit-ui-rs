//! What a reader shows of a document: blocks and styled text with markup
//! resolved, independent of any user interface.

mod blocks;
mod decode;
mod ending;
mod facts;
mod inline;
mod reader;

use std::{ops::BitOr, sync::Arc};

pub use reader::Reader;

/// A block to show.
#[derive(Clone, PartialEq, Debug)]
pub enum ReadBlock {
    Paragraph(Text),
    Heading {
        level: u8,
        text: Text,
    },
    Quote(Vec<ReadBlock>),
    /// `::: kind title` … `:::`, and quotes starting with `[!KIND]`.
    Callout {
        /// In lower case.
        kind: String,
        /// The author's title, if there is one.
        title: Option<String>,
        blocks: Vec<ReadBlock>,
    },
    List {
        /// The first number, or `None` with bullets.
        start: Option<u32>,
        items: Vec<ListItem>,
    },
    Code {
        /// The word after the fence.
        language: Option<String>,
        code: String,
        /// Whether the closing fence has been read.
        closed: bool,
    },
    Table {
        aligns: Vec<ColumnAlign>,
        header: Vec<Text>,
        rows: Vec<Vec<Text>>,
    },
    Math {
        latex: String,
        closed: bool,
    },
    Definitions(Vec<Definition>),
    Footnote {
        number: u32,
        blocks: Vec<ReadBlock>,
    },
    Rule,
    /// Shown as written: HTML, metadata and unfinished syntax.
    Source(String),
}

#[derive(Clone, PartialEq, Debug)]
pub struct ListItem {
    /// Whether a task is done; `None` when the item is not a task.
    pub task: Option<bool>,
    pub blocks: Vec<ReadBlock>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Definition {
    Term(Text),
    Description(Vec<ReadBlock>),
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum ColumnAlign {
    #[default]
    Left,
    Center,
    Right,
}

/// Text with styles, links and objects in it.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Text(pub Vec<Piece>);

#[derive(Clone, PartialEq, Debug)]
pub struct Piece {
    pub content: Inline,
    pub marks: Marks,
    pub link: Option<Arc<Destination>>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Inline {
    Text(String),
    Code(String),
    Math(String),
    Image {
        url: String,
        alt: String,
    },
    /// The number of a footnote, defined in a [`ReadBlock::Footnote`].
    Footnote(u32),
    Break,
}

/// Where a link leads.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Destination {
    /// Starts with `http:`, `https:` or `mailto:`. Empty while the address is
    /// still arriving.
    pub url: String,
    pub title: String,
}

/// A set of text styles.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct Marks(u8);

impl Marks {
    pub const BOLD: Marks = Marks(1);
    pub const ITALIC: Marks = Marks(2);
    pub const STRIKE: Marks = Marks(4);
    pub const UNDERLINE: Marks = Marks(8);
    pub const HIGHLIGHT: Marks = Marks(16);
    pub const SUBSCRIPT: Marks = Marks(32);
    pub const SUPERSCRIPT: Marks = Marks(64);

    pub fn contains(self, other: Marks) -> bool {
        self.0 & other.0 == other.0
    }
}

impl BitOr for Marks {
    type Output = Marks;

    fn bitor(self, other: Marks) -> Marks {
        Marks(self.0 | other.0)
    }
}
