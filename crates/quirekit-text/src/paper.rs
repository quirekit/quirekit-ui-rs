//! A page as it goes on paper: marks from back to front, in logical pixels
//! from the page's top left, y pointing down. Whoever lists them says
//! everything there is to say: the marks carry their fonts and images.

use std::{ops::Range, sync::Arc};

use parley::FontData;

pub use crate::{
    outline::PathStep,
    paragraph::{Ink, Rect},
};

/// All of the unit square.
pub const WHOLE: Rect = Rect {
    x: 0.,
    y: 0.,
    width: 1.,
    height: 1.,
};

/// One page.
#[derive(Clone, Debug, Default)]
pub struct Page {
    pub width: f32,
    pub height: f32,
    pub marks: Vec<Mark>,
    pub links: Vec<Link>,
    /// How many pictures could not be shown and are left out.
    pub missing: usize,
}

/// One thing on a page.
#[derive(Clone, Debug)]
pub enum Mark {
    /// A path filled by the nonzero rule.
    Fill {
        path: Vec<PathStep>,
        paint: Paint,
    },
    /// A line along a path, dashed by lengths of line and gap unless there
    /// are none.
    Stroke {
        path: Vec<PathStep>,
        width: f32,
        dash: Vec<f32>,
        ink: Ink,
    },
    Text(Box<Text>),
    Image(Box<Image>),
    Svg(Box<Svg>),
    /// Cuts what follows to a rectangle, until the [`Mark::Unclip`] that
    /// goes with it.
    Clip(Rect),
    Unclip,
}

/// What a path or text is filled with.
#[derive(Clone, Debug, PartialEq)]
pub enum Paint {
    Ink(Ink),
    /// Colors by their place from 0 at `from` to 1 at `to`.
    Gradient {
        from: (f32, f32),
        to: (f32, f32),
        stops: Vec<(f32, Ink)>,
    },
    Pattern(Pattern),
}

/// Eight by eight dots in two colors, repeated.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pattern {
    /// A corner of one of the repeats.
    pub origin: (f32, f32),
    /// The side of a dot.
    pub dot: f32,
    /// One byte per row, top to bottom; the high bit is the left dot.
    pub rows: [u8; 8],
    /// Where bits are set.
    pub foreground: Ink,
    /// Where they are clear.
    pub background: Ink,
}

/// `x' = a·x + c·y + e`, `y' = b·x + d·y + f`, for `[a, b, c, d, e, f]`.
pub type Matrix = [f32; 6];

/// Glyphs of one font that stand alike.
#[derive(Clone, Debug)]
pub struct Text {
    pub font: FontData,
    /// Where the font is set on its variation axes, by their tags.
    pub variations: Vec<([u8; 4], f32)>,
    pub size: f32,
    /// How glyphs are stretched, slanted and turned about their pens.
    pub stand: [f32; 4],
    pub glyphs: Vec<Glyph>,
    /// What it reads.
    pub text: Arc<str>,
    /// An ink or a gradient.
    pub fill: Option<Paint>,
    /// A line along the glyphs' edges, half of it outside them.
    pub stroke: Option<(f32, Ink)>,
    /// Whether the glyphs have their own colors.
    pub colored: bool,
}

#[derive(Clone, Debug)]
pub struct Glyph {
    pub id: u32,
    /// Where its pen is on the page.
    pub pen: (f32, f32),
    /// The bytes of the text it draws.
    pub source: Range<usize>,
}

/// A bitmap in the unit square, its top left at (0, 0), which `place` maps
/// to the page.
#[derive(Clone, Debug)]
pub struct Image {
    pub pixels: Arc<Pixels>,
    pub place: Matrix,
    /// The part of the unit square that shows.
    pub shows: Rect,
    pub opacity: f32,
}

/// The pixels of an image.
#[derive(Clone, Debug)]
pub enum Pixels {
    /// A PNG or JPEG file and a name no other has.
    File(Arc<str>, Arc<[u8]>),
    /// Pixels of red, green, blue and alpha, each a byte.
    Rgba {
        width: u32,
        height: u32,
        bytes: Arc<[u8]>,
    },
}

/// An SVG file stretched over the unit square, which `place` maps to the
/// page.
#[derive(Clone, Debug)]
pub struct Svg {
    pub bytes: Arc<[u8]>,
    /// One color for all of it, in place of its own.
    pub ink: Option<Ink>,
    pub place: Matrix,
    /// The part of the unit square that shows.
    pub shows: Rect,
    pub opacity: f32,
}

/// A place on a page that leads somewhere.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub area: Rect,
    pub to: Target,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Url(Arc<str>),
    Place(Place),
}

/// A point of a document.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// The page, from 0.
    pub page: usize,
    /// How far below the top of the page.
    pub y: f32,
}

/// A heading for the outline of a document.
#[derive(Clone, Debug, PartialEq)]
pub struct Heading {
    /// How deep it is, from 0.
    pub level: usize,
    pub text: String,
    pub at: Place,
}
