//! Emphasis marks: dots, commas or circles set over or under each
//! character. The line makes room for them on their side; they are placed
//! from the caret positions around each character, so they follow spacing
//! and justification.

use parley::{Cluster, Layout};

use super::{
    runs::Paint,
    types::{Caret, Emphasis, EmphasisMark, Paragraph, Rect, Span},
};

/// The room above and below each character that the marks of `spans`
/// need, by character index; none when no span has marks.
pub(super) fn extents(spans: &[Span<'_>]) -> Option<Vec<(f32, f32)>> {
    if spans
        .iter()
        .all(|span| span.style.effects.emphasis == Emphasis::None)
    {
        return None;
    }
    let mut extents = Vec::new();
    for span in spans {
        let room = room(span.style.effects.emphasis, span.style.size);
        extents.extend(span.text.chars().map(|character| {
            if character.is_whitespace() {
                (0., 0.)
            } else {
                room
            }
        }));
    }
    Some(extents)
}

/// The room a mark of `kind` needs on its side of text `size` pixels tall:
/// (above, below).
fn room(kind: Emphasis, size: f32) -> (f32, f32) {
    let extent = (size * if kind == Emphasis::Comma { 0.31 } else { 0.22 }).max(3.);
    match kind {
        Emphasis::None => (0., 0.),
        Emphasis::UnderDot => (0., extent),
        _ => (extent, 0.),
    }
}

/// The marks of `spans` in `paragraph`, which was set from them.
pub(super) fn marks(paragraph: &Paragraph, spans: &[Span<'_>]) -> Vec<EmphasisMark> {
    let mut marks = Vec::new();
    let mut offset = 0;
    for span in spans {
        let kind = span.style.effects.emphasis;
        if kind == Emphasis::None {
            offset += span.units();
            continue;
        }
        for character in span.text.chars() {
            let width = character.len_utf16();
            if !character.is_whitespace()
                && let Some(mark) = mark(paragraph, offset, width, kind, span)
            {
                marks.push(mark);
            }
            offset += width;
        }
    }
    marks
}

/// The mark of kind `kind` over the character at UTF-16 `offset`, `width`
/// units long, in `span`; none for a character that takes no space.
fn mark(
    paragraph: &Paragraph,
    offset: usize,
    width: usize,
    kind: Emphasis,
    span: &Span<'_>,
) -> Option<EmphasisMark> {
    let start = paragraph.caret_rect(Caret::new(offset), 0.).x;
    let end = paragraph
        .caret_rect(
            Caret {
                offset: offset + width,
                affinity: parley::Affinity::Upstream,
            },
            0.,
        )
        .x;
    if (end - start).abs() <= 0.001 {
        return None;
    }
    let cluster = cluster(&paragraph.layout, paragraph.offsets.byte(offset))?;
    let run = cluster.run();
    let metrics = run.font_metrics();
    let size = run.font_size();
    let baseline = cluster.line().metrics().baseline - span.style.effects.shift;
    let center = (start + end) / 2.;
    let radius = (size * 0.075).clamp(1.1, 2.5);
    let rect = match kind {
        Emphasis::UnderDot => square(center, baseline + metrics.descent - radius, radius),
        Emphasis::Comma => {
            let (width, height) = (size * 0.22, size * 0.24);
            // The comma ends about 0.93em above the baseline whatever the
            // font's ascent says.
            let top = (baseline - metrics.ascent).max(baseline - size * 1.17);
            Rect {
                x: center - width / 2.,
                y: top,
                width,
                height,
            }
        }
        _ => square(center, baseline - metrics.ascent + radius, radius),
    };
    Some(EmphasisMark {
        kind,
        rect,
        baseline,
        ink: span.style.shown_ink(),
    })
}

/// The square of a circle of `radius` centered at (`x`, `y`).
fn square(x: f32, y: f32, radius: f32) -> Rect {
    Rect {
        x: x - radius,
        y: y - radius,
        width: 2. * radius,
        height: 2. * radius,
    }
}

/// The cluster holding byte `index` of the layout's text.
fn cluster(layout: &Layout<Paint>, index: usize) -> Option<Cluster<'_, Paint>> {
    Cluster::from_byte_index(layout, index)
}
