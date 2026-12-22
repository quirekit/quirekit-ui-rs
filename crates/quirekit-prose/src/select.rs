//! Places in the text, and what lies between two of them.

use super::{Placed, layout::Leaf, text::TextSystem};

/// A place in the text: block, leaf of the block and UTF-16 offset.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) struct Position {
    pub block: usize,
    pub leaf: usize,
    pub offset: usize,
}

/// The beginning and the end of the text.
pub(super) fn ends(placed: &[Placed]) -> Option<(Position, Position)> {
    let first = placed
        .iter()
        .position(|placed| !placed.laid.leaves.is_empty())?;
    let last = placed
        .iter()
        .rposition(|placed| !placed.laid.leaves.is_empty())?;
    let leaves = &placed[last].laid.leaves;
    let from = Position {
        block: first,
        leaf: 0,
        offset: 0,
    };
    let to = Position {
        block: last,
        leaf: leaves.len() - 1,
        offset: leaves.last()?.len(),
    };
    Some((from, to))
}

/// The part of a leaf between two places, if it is between them.
pub(super) fn part(
    (block, leaf): (usize, usize),
    length: usize,
    from: Position,
    to: Position,
) -> Option<std::ops::Range<usize>> {
    let at = (block, leaf);
    let (first, last) = ((from.block, from.leaf), (to.block, to.leaf));
    if at < first || at > last {
        return None;
    }
    let start = if at == first {
        from.offset.min(length)
    } else {
        0
    };
    let end = if at == last {
        to.offset.min(length)
    } else {
        length
    };
    Some(start..end.max(start))
}

/// The text between two places.
pub(super) fn copied(placed: &[Placed], from: Position, to: Position) -> String {
    let mut result = String::new();
    let blocks = placed
        .iter()
        .enumerate()
        .take(to.block + 1)
        .skip(from.block);
    for (block, placed) in blocks {
        for (index, leaf) in placed.laid.leaves.iter().enumerate() {
            if let Some(range) = part((block, index), leaf.len(), from, to) {
                if (block, index) != (from.block, from.leaf) {
                    result.push_str(leaf.gap);
                }
                result.push_str(&leaf.copied(range));
            }
        }
    }
    result
}

/// How far a point is from a leaf: up or down first, then sideways.
fn distance(leaf: &Leaf, x: f32, y: f32) -> (f32, f32) {
    let outside = |at: f32, from: f32, length: f32| (from - at).max(at - from - length).max(0.);
    let rect = leaf.rect;
    (
        outside(y, rect.y, rect.height),
        outside(x, rect.x, rect.width),
    )
}

/// The leaf nearest to a point of the block, whose wide parts are scrolled by
/// `offset`.
pub(super) fn nearest(
    leaves: &[Leaf],
    x: f32,
    y: f32,
    offset: impl Fn(Option<usize>) -> f32,
) -> Option<usize> {
    let far = |leaf: &Leaf| distance(leaf, x + offset(leaf.scroll), y);
    let order = |a: &(f32, f32), b: &(f32, f32)| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1));
    let leaves = leaves.iter().enumerate();
    let nearest = leaves.min_by(|(_, a), (_, b)| order(&far(a), &far(b)));
    nearest.map(|(index, _)| index)
}

/// The offsets of the word, or with `all` of the whole leaf, around a point.
pub(super) fn around(
    leaf: &Leaf,
    all: bool,
    x: f32,
    y: f32,
    system: &mut TextSystem,
) -> std::ops::Range<usize> {
    match all {
        true => 0..leaf.len(),
        false => leaf.paragraph(system).word_at(x, y),
    }
}
