//! Markup: lines and colors drawn over text to say something about it, such
//! as who changed it, apart from the text's own formatting; and bars beside
//! the lines holding such text.

use std::{ops::Range, sync::Arc};

use parley::{Layout, PositionedLayoutItem};

use super::{
    runs::{Paint, Stroke},
    transform::Boxed,
    types::{Effects, Ink, Span, SpanStyle},
};

/// What marks a span of text.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Markup {
    /// The color the text and what is drawn with it take, in place of their
    /// own.
    pub ink: Option<Ink>,
    /// A line under the text.
    pub under: Option<MarkupLine>,
    /// A line through the text.
    pub through: Option<MarkupLine>,
    /// A bar beside every line holding some of the text.
    pub bar: Option<Bar>,
}

/// A line marking text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarkupLine {
    /// Its color.
    pub ink: Ink,
    /// Two thin lines in place of one.
    pub double: bool,
}

/// A bar beside lines of text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar {
    /// Its color where the selection is in what it marks; it is pale
    /// elsewhere.
    pub ink: Ink,
    /// What it marks: spans with the same owner are marked together.
    pub owner: u64,
}

/// A bar beside one line of a paragraph, in paragraph coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineBar {
    /// The line's top.
    pub top: f32,
    /// The line's bottom.
    pub bottom: f32,
    /// The bar.
    pub bar: Bar,
}

/// How thick a single markup line is, in logical pixels.
const SINGLE: f32 = 1.5;
/// How thick each of two markup lines is.
const DOUBLE: f32 = 1.;
/// How far above the baseline a line through text is, in ems.
const THROUGH_EM: f32 = 0.27;

impl SpanStyle {
    /// The color the text is drawn in: its markup's, else its own.
    pub fn shown_ink(&self) -> Ink {
        let markup = self.effects.markup.as_ref();
        markup.and_then(|markup| markup.ink).unwrap_or(self.ink)
    }
}

impl Markup {
    /// Its lines on text `size` tall from `x` over `width`, whose baseline
    /// is at `baseline`.
    pub(super) fn lines(&self, x: f32, width: f32, baseline: f32, size: f32) -> Vec<(Stroke, Ink)> {
        let mut lines = Vec::new();
        let mut line = |line: Option<MarkupLine>, center: &dyn Fn(f32) -> f32| {
            let Some(line) = line else { return };
            let thickness = if line.double { DOUBLE } else { SINGLE };
            let offsets: &[f32] = if line.double { &[-1., 1.] } else { &[0.] };
            for offset in offsets {
                let stroke = Stroke {
                    x,
                    y: center(thickness) + offset - thickness / 2.,
                    width,
                    thickness,
                };
                lines.push((stroke, line.ink));
            }
        };
        line(self.under, &|thickness| baseline + (thickness * 2.).max(2.));
        line(self.through, &|_| baseline - size * THROUGH_EM);
        lines
    }
}

/// The bars beside the lines of `layout`, whose paints number `effects` and
/// whose inline boxes are `boxes`: one for each owner on a line.
pub(super) fn bars(layout: &Layout<Paint>, effects: &[&Effects], boxes: &[Boxed]) -> Vec<LineBar> {
    let bar = |markup: &Option<Arc<Markup>>| markup.as_ref()?.bar;
    if effects.iter().all(|effects| bar(&effects.markup).is_none()) {
        return Vec::new();
    }
    let mut bars: Vec<LineBar> = Vec::new();
    for line in layout.lines() {
        let metrics = line.metrics();
        let first = bars.len();
        for item in line.items() {
            let markup = match item {
                PositionedLayoutItem::GlyphRun(run) => (run.style().brush.effect as usize)
                    .checked_sub(1)
                    .and_then(|index| effects.get(index))
                    .map(|effects| &effects.markup),
                PositionedLayoutItem::InlineBox(inline) => {
                    boxes.get(inline.id as usize).map(|boxed| &boxed.markup)
                }
            };
            let Some(bar) = markup.and_then(bar) else {
                continue;
            };
            if bars[first..].iter().all(|b| b.bar.owner != bar.owner) {
                bars.push(LineBar {
                    top: metrics.block_min_coord,
                    bottom: metrics.block_max_coord.min(layout.height()),
                    bar,
                });
            }
        }
    }
    bars
}

/// The text each bar's owner marks in `spans`, in UTF-16 units.
pub(super) fn barred(spans: &[Span<'_>]) -> Vec<(Range<usize>, u64)> {
    let mut list: Vec<(Range<usize>, u64)> = Vec::new();
    let mut start = 0;
    for span in spans {
        let end = start + span.units();
        if let Some(bar) = span.style.effects.markup.as_ref().and_then(|m| m.bar) {
            match list.last_mut() {
                Some((range, owner)) if *owner == bar.owner && range.end == start => {
                    range.end = end;
                }
                _ => list.push((start..end, bar.owner)),
            }
        }
        start = end;
    }
    list
}
