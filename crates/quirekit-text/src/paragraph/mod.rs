//! One paragraph laid out into lines: what the editor measures, hit-tests,
//! moves the caret through and paints.
//!
//! Every offset in this interface is a UTF-16 index into the paragraph's
//! text, which is how the document counts positions; the UTF-8 byte indices
//! parley works in stay inside this module.

mod atoms;
mod cjk;
mod emphasis;
mod engine;
mod fitted;
mod geometry;
mod grouped;
mod marker;
mod markup;
mod offsets;
mod punctuation;
mod runs;
mod script;
mod tabs;
mod transform;
mod types;
mod underline;
mod upright;
mod wrap;

#[cfg(test)]
mod tests;

pub use engine::{Fonts, TextEngine};
pub use geometry::{CARET_ASCENT_EM, CARET_DESCENT_EM};
pub use grouped::{GroupForm, Grouped, GuideAlign};
pub use markup::{Bar, LineBar, Markup, MarkupLine};
pub use runs::{GlyphRun, Stroke};
pub use types::{
    Align, Caps, Caret, CjkSpacing, Direction, EffectFill, Effects, Emphasis, EmphasisMark,
    Exclusion, GlyphEffects, Ink, InlineObject, LineHeight, LineMove, LineScale, Marker, MarkerGap,
    ObjectBox, Paragraph, ParagraphStyle, Rect, ScriptFace, ScriptFamilies, Span, SpanStyle,
    Strike, TabAlign, TabDefault, TabStop, Tabs, TextEffect, TextShadow, WidthGroup, WrapSide,
};
pub use underline::{SetUnderline, Underline, UnderlinePattern, WaveCurve};
