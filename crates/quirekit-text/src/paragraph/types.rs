//! The paragraph's inputs and results.

use std::{ops::Range, sync::Arc};

use parley::{Affinity, Layout};

use super::{
    grouped::Grouped,
    markup::{LineBar, Markup},
    offsets::Offsets,
    runs::{GlyphRun, Paint},
    underline::{SetUnderline, Underline},
};

/// A color as `0xRRGGBBAA`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Ink(pub u32);

/// How a span of text is set.
#[derive(Clone, Debug, PartialEq)]
pub struct SpanStyle {
    /// A CSS font-family list.
    pub family: Arc<str>,
    /// How tall a line of this span's text is, when the paragraph's lines
    /// follow the font metrics.
    pub line_scale: LineScale,
    /// The weight the font's own name asks for, as in `Calibri Light`.
    pub face_weight: Option<f32>,
    /// Families for East Asian and complex-script text, in place of
    /// `family` for the characters of their script.
    pub scripts: ScriptFamilies,
    /// Font size in logical pixels.
    pub size: f32,
    /// Weight, 100–900.
    pub weight: f32,
    /// Whether the text is italic.
    pub italic: bool,
    /// Text color.
    pub ink: Ink,
    /// Underline, strikes, fill, raising, case and hiding.
    pub effects: Effects,
}

/// One uninterrupted string, possibly across several styles, set to a given width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WidthGroup {
    /// Distinguishes adjacent groups of the same width.
    pub id: i64,
    /// Requested advance of the whole string, in logical pixels.
    pub width: f32,
}

/// What a span's text has besides its font and color.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Effects {
    /// A line under the text.
    pub underline: Option<Underline>,
    /// Lines through the text.
    pub strike: Strike,
    /// A fill behind the text.
    pub background: Option<Ink>,
    /// How far the text is raised above the baseline, in logical pixels;
    /// negative lowers it.
    pub shift: f32,
    /// How letters are cased.
    pub caps: Caps,
    /// The text takes no space and is not drawn.
    pub hidden: bool,
    /// The text shown in place of the span's one character (U+FFFC), as
    /// one unit for the caret: a field's result.
    pub atom: Option<Arc<str>>,
    /// Marks set over or under each character.
    pub emphasis: Emphasis,
    /// How much wider the glyphs are drawn than shaped, their advances
    /// with them; `None` draws them as shaped.
    pub scale: Option<f32>,
    /// Runs sharing a target advance, with separate caret stops inside.
    pub fit: Option<WidthGroup>,
    /// Space added after each character, in logical pixels; negative
    /// tightens.
    pub letter_spacing: f32,
    /// How the glyphs are drawn: hollow, shadowed or in relief.
    pub glyph: GlyphEffects,
    /// WordArt fill, outline and shadow, drawn in place of the glyph
    /// effects.
    pub text_effect: Option<Arc<TextEffect>>,
    /// What marks the text apart from its formatting.
    pub markup: Option<Arc<Markup>>,
    /// An object, such as a picture, set in place of the span's one
    /// character (U+FFFC) as a box of its size.
    pub object: Option<InlineObject>,
    /// Text that is one unit, set in place of the span's one character
    /// (U+FFFC), which stands for as many offsets as it says.
    pub grouped: Option<Arc<Grouped>>,
}

/// An object set in a line of text as a box standing on the baseline, or
/// reaching `depth` below it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InlineObject {
    /// An identifier of the caller's choosing, given back with the box.
    pub id: u64,
    /// Width in logical pixels.
    pub width: f32,
    /// Height in logical pixels.
    pub height: f32,
    /// How much of its height is below the baseline.
    pub depth: f32,
}

/// Where an inline object was set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjectBox {
    /// The object's identifier.
    pub id: u64,
    /// UTF-16 offset of its character.
    pub offset: usize,
    /// Its box in paragraph coordinates.
    pub rect: Rect,
}

/// A WordArt effect on text: how its glyphs are filled, outlined and
/// shadowed. Lengths are in logical pixels.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextEffect {
    /// How the glyphs are filled.
    pub fill: EffectFill,
    /// A line along the glyph edges: its color and width.
    pub outline: Option<(Ink, f32)>,
    /// A shadow cast by the fill and outline.
    pub shadow: Option<TextShadow>,
}

/// How WordArt glyphs are filled.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum EffectFill {
    /// In the text color.
    #[default]
    Plain,
    /// Not at all: only the outline shows.
    None,
    /// A gradient over the run's font box: color stops by position from 0
    /// to 1, along `angle` degrees clockwise from left to right, or spread
    /// from the center when `radial`.
    Gradient {
        /// Direction of a linear gradient.
        angle: f32,
        /// Whether the gradient spreads from the center.
        radial: bool,
        /// Positions and colors.
        stops: Vec<(f32, Ink)>,
    },
}

/// The shadow of WordArt text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextShadow {
    /// Color, with its opacity.
    pub ink: Ink,
    /// Blur radius.
    pub blur: f32,
    /// How far the shadow falls from the text.
    pub distance: f32,
    /// Which way it falls, in degrees clockwise from the right.
    pub direction: f32,
}

/// Word's drawing effects on glyphs, which change only how they are
/// painted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlyphEffects {
    /// A hairline in the text color around a white face.
    pub outline: bool,
    /// A light grey copy down and to the right.
    pub shadow: bool,
    /// Raised: a grey and a black copy, the face up and to the left.
    pub emboss: bool,
    /// Pressed in: a black and a grey copy, the face down and to the right.
    pub imprint: bool,
}

impl GlyphEffects {
    /// Whether any effect is on.
    pub fn any(self) -> bool {
        self.outline || self.shadow || self.emboss || self.imprint
    }
}

/// Marks set over or under each character of East Asian text to
/// emphasize it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Emphasis {
    /// None.
    #[default]
    None,
    /// A dot over each character.
    Dot,
    /// A dot under each character, as Simplified Chinese sets it.
    UnderDot,
    /// A small comma over each character.
    Comma,
    /// A small circle over each character.
    Circle,
}

/// One emphasis mark, in paragraph coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmphasisMark {
    /// Its shape.
    pub kind: Emphasis,
    /// The box it fills: the dot or circle's bounds, or the comma's.
    pub rect: Rect,
    /// The baseline of the character it marks, which decides whether it shows.
    pub baseline: f32,
    /// Its color, the character's.
    pub ink: Ink,
}

/// Lines through text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Strike {
    /// None.
    #[default]
    None,
    /// One line.
    Single,
    /// Two lines.
    Double,
}

/// How letters are cased.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Caps {
    /// As written.
    #[default]
    Normal,
    /// Every letter in capitals.
    All,
    /// Small letters as smaller capitals.
    Small,
}

/// Fonts for particular scripts. A script without one uses the span's
/// own family and line scale.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScriptFamilies {
    /// Han, kana, Hangul, Yi and full-width forms.
    pub east_asian: Option<ScriptFace>,
    /// Right-to-left and South and Southeast Asian scripts: Arabic,
    /// Hebrew, Devanagari, Thai and the like.
    pub complex: Option<ScriptFace>,
}

/// The font one script is set in.
#[derive(Clone, Debug, PartialEq)]
pub struct ScriptFace {
    /// A CSS font-family list.
    pub family: Arc<str>,
    /// As [`SpanStyle::line_scale`], for this script's characters.
    pub line_scale: LineScale,
    /// As [`SpanStyle::face_weight`], for this script's characters.
    pub face_weight: Option<f32>,
}

/// How tall a font's own line is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum LineScale {
    /// Its ascent, descent and line gap.
    #[default]
    Font,
    /// This many times its ascent and descent, without its line gap.
    Face(f32),
    /// This many times the font size, whatever font stands in for it.
    Size(f32),
}

/// A run of text and how it is set.
#[derive(Clone, Debug)]
pub struct Span<'a> {
    /// The text.
    pub text: &'a str,
    /// Its style.
    pub style: SpanStyle,
}

/// How the paragraph as a whole is set.
#[derive(Clone, Debug, PartialEq)]
pub struct ParagraphStyle {
    /// The style of text not covered by a span, and of an empty paragraph's
    /// line.
    pub base: SpanStyle,
    /// The style of its end, which takes room in the last line as a
    /// character would. Without one it takes none.
    pub end: Option<Arc<SpanStyle>>,
    /// How tall its lines are.
    pub line_height: LineHeight,
    /// The height of one line of the grid its lines go by, in logical
    /// pixels. Lines of an exact height and lines sized by the font size
    /// keep off it.
    pub line_grid: Option<f32>,
    /// The width lines break at, in logical pixels.
    pub width: f32,
    /// How lines sit between the edges.
    pub align: Align,
    /// How far the first line starts in from the start edge; negative
    /// for a hanging first line.
    pub first_line: f32,
    /// A mark set where the first line starts, such as a list number; the
    /// first line's text then starts after it.
    pub marker: Option<Arc<Marker>>,
    /// Where tabs in the text go; without them, every half inch.
    pub tabs: Option<Arc<Tabs>>,
    /// Automatic space where ideographs meet Latin letters or digits.
    pub cjk_spacing: CjkSpacing,
    /// Regions its lines keep out of, such as floating objects.
    pub exclusions: Vec<Exclusion>,
    /// Which way its text runs; the start edge follows it.
    pub direction: Direction,
    /// Its lines are painted turned a quarter clockwise, in which East Asian
    /// characters stand upright, punctuation in its vertical form.
    pub upright: bool,
}

/// A region a paragraph's lines keep out of, in paragraph coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exclusion {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
    /// The side lines beside it take; without one, lines go below it.
    pub side: Option<WrapSide>,
}

/// Which side of an exclusion lines take.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WrapSide {
    Both,
    Left,
    Right,
    Largest,
}

/// Automatic space where ideographs meet Latin letters or digits, as
/// fractions of the ideograph's font size; zero for none.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CjkSpacing {
    /// Between an ideograph and a Latin letter.
    pub latin: f32,
    /// Between an ideograph and an ASCII digit.
    pub numeric: f32,
    /// Let a line use the trailing bearing of full-width Chinese punctuation.
    pub compress_punctuation: bool,
}

/// A paragraph's tab stops, in paragraph coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct Tabs {
    /// The stops, in any order.
    pub stops: Vec<TabStop>,
    /// The distance between default stops, used past the last stop.
    pub interval: f32,
    /// Where default stops are counted from.
    pub origin: f32,
}

impl Default for Tabs {
    /// Default stops every half inch from the paragraph's start edge.
    fn default() -> Self {
        Self {
            stops: Vec::new(),
            interval: 48.,
            origin: 0.,
        }
    }
}

/// One tab stop.
#[derive(Clone, Debug, PartialEq)]
pub struct TabStop {
    /// Where it is.
    pub position: f32,
    /// How the text after the tab sits on it.
    pub align: TabAlign,
    /// The character repeated across the tab's space, if any.
    pub leader: Option<char>,
}

/// How the text after a tab sits on its stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabAlign {
    /// It starts at the stop.
    Start,
    /// It is centered on the stop.
    Center,
    /// It ends at the stop.
    End,
    /// Its decimal point is at the stop.
    Decimal,
}

/// A mark before a paragraph's first line, set apart from its text: it
/// takes no positions and the caret never enters it.
#[derive(Clone, Debug, PartialEq)]
pub struct Marker {
    /// What it reads.
    pub text: Arc<str>,
    /// How it is set.
    pub style: SpanStyle,
    /// Where it sits from the point where the first line would start:
    /// negative to hang it into the space before the paragraph.
    pub offset: f32,
    /// How it sits on that point.
    pub align: Align,
    /// What separates it from the text.
    pub gap: MarkerGap,
}

/// What separates a marker from its paragraph's text.
#[derive(Clone, Debug, PartialEq)]
pub enum MarkerGap {
    /// The text starts at the first of `stops` (paragraph coordinates, in
    /// any order) at or past the marker's end, else as `default` says.
    Tab {
        /// Tab stops.
        stops: Vec<f32>,
        /// Where the text starts when no stop is past the marker.
        default: TabDefault,
    },
    /// One space.
    Space,
    /// The text starts right after the marker.
    Nothing,
}

/// Where a marker's tab goes when no tab stop is past the marker.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TabDefault {
    /// To the next multiple of `interval` counted from `origin`.
    Grid {
        /// The distance between default tab stops.
        interval: f32,
        /// Where default tab stops are counted from.
        origin: f32,
    },
    /// One space past the marker.
    Space,
}

/// How tall a paragraph's lines are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineHeight {
    /// A multiple of each span's font size, as CSS's unitless
    /// `line-height`; no line is lower than the paragraph's base style
    /// makes it. The other rules go by the text of the line alone.
    FontSize(f32),
    /// A multiple of each span's font line height: ascent, descent and
    /// line gap, as Word's multiple line spacing, not rounded to pixels.
    Metrics(f32),
    /// Exactly this many logical pixels.
    Exact(f32),
    /// The font line height, but at least this many logical pixels, for
    /// every line of the paragraph alike.
    AtLeast(f32),
}

/// Which way a paragraph's text runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Direction {
    /// From its first strong character.
    #[default]
    Auto,
    /// Left to right.
    Ltr,
    /// Right to left.
    Rtl,
}

/// How lines sit between the start and end edges.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    /// Against the start edge.
    #[default]
    Start,
    /// Centered.
    Center,
    /// Against the end edge.
    End,
    /// Stretched to both edges, except the last line and lines that end
    /// at a line break.
    Justify,
    /// Stretched to both edges, the last line too.
    Distribute,
}

/// A rectangle in paragraph coordinates: logical pixels from the
/// paragraph's top left.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    /// Left edge.
    pub x: f32,
    /// Top edge.
    pub y: f32,
    /// Width.
    pub width: f32,
    /// Height.
    pub height: f32,
}

/// A caret: an offset and, where a line breaks softly, which side of the
/// break it is drawn on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caret {
    /// UTF-16 offset into the paragraph's text.
    pub offset: usize,
    /// At a soft line break, `Upstream` draws the caret at the end of the
    /// earlier line, `Downstream` at the start of the next.
    pub affinity: Affinity,
}

impl Caret {
    /// A caret at `offset` drawn after the character before it.
    pub fn new(offset: usize) -> Self {
        Self {
            offset,
            affinity: Affinity::Downstream,
        }
    }
}

/// The result of moving a caret up or down by lines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineMove {
    /// The caret moved to another line of this paragraph.
    Moved(Caret),
    /// The move leaves the paragraph; the next paragraph places the caret
    /// at this horizontal position on its first or last line.
    Out {
        /// The horizontal position to keep, in paragraph coordinates.
        goal_x: f32,
    },
}

/// A laid-out paragraph.
pub struct Paragraph {
    pub(super) layout: Layout<Paint>,
    pub(super) offsets: Offsets,
    pub(super) runs: Vec<GlyphRun>,
    /// The lines under its text.
    pub(super) underlines: Vec<SetUnderline>,
    /// Emphasis marks over or under characters.
    pub(super) marks: Vec<EmphasisMark>,
    /// Bars beside its lines.
    pub(super) bars: Vec<LineBar>,
    /// What the owner of each bar marks, in UTF-16 units.
    pub(super) barred: Vec<(Range<usize>, u64)>,
    /// Inline objects and where they were set.
    pub(super) objects: Vec<ObjectBox>,
    /// Where its marker starts and how wide it is.
    pub(super) marker: Option<(f32, f32)>,
    /// Whether the text is empty: the layout then holds one space so that
    /// the line has a height and the caret a place.
    pub(super) empty: bool,
}
