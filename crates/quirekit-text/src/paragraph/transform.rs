//! Span text as it is set: cased, hidden, or with tabs and atoms made
//! room for.
//! Every change keeps each character's UTF-16 length, so positions in the
//! document still map to the same places in the text.

use std::sync::Arc;

use super::grouped::Grouped;
use super::markup::Markup;
use super::types::{Caps, Effects, InlineObject, Span, SpanStyle, Strike};
use super::underline::split_words;

/// How much smaller small capitals are than capitals.
const SMALL_CAPS_SCALE: f32 = 0.7;

/// The text hidden characters are set as: it draws nothing and takes no
/// space, one per UTF-16 unit.
const HIDDEN: char = '\u{2060}';

/// The character an inline box is set on: parley lays the box out in its
/// place. Tabs and atoms are boxes.
pub(super) const BOX: char = '\u{fffc}';

/// Spans as they are set, and their inline boxes in text order.
pub(super) struct Prepared {
    /// The spans' text and style.
    pub(super) spans: Vec<(String, SpanStyle)>,
    /// Each box; its index is its id in the layout.
    pub(super) boxes: Vec<Boxed>,
}

/// An inline box in the set text.
pub(super) struct Boxed {
    /// Its byte offset in the spans' joined text.
    pub(super) byte: usize,
    /// What it holds.
    pub(super) kind: BoxKind,
    /// What marks it.
    pub(super) markup: Option<Arc<Markup>>,
}

/// What an inline box holds.
pub(super) enum BoxKind {
    /// A tab in text of a style, as wide as the tab stops make it.
    Tab(SpanStyle),
    /// An atom's text, set in the atom span's style.
    Atom(Arc<str>, SpanStyle),
    /// Text that is one unit.
    Grouped(Arc<Grouped>),
    /// An object of a fixed size.
    Object(InlineObject),
}

/// `spans` with casing, hiding, tabs and atoms applied, or `None` when no
/// span has any. Small capitals split a span where its letters change case.
pub(super) fn prepare(spans: &[Span<'_>]) -> Option<Prepared> {
    let changes = |span: &Span<'_>| {
        let effects = &span.style.effects;
        effects.hidden
            || effects.caps != Caps::Normal
            || effects.atom.is_some()
            || effects.object.is_some()
            || effects.grouped.is_some()
            || effects.underline.is_some_and(|line| line.words)
            || span.text.contains('\t')
    };
    if !spans.iter().any(changes) {
        return None;
    }
    let mut spans = split_words(cased(spans));
    let mut boxes = Vec::new();
    let mut offset = 0;
    for (text, style) in &mut spans {
        if style.effects.hidden {
            // Hidden text shows nothing, atoms and tabs included.
        } else if let Some(object) = style.effects.object {
            for (byte, _) in text.char_indices() {
                boxes.push(Boxed {
                    byte: offset + byte,
                    kind: BoxKind::Object(object),
                    markup: style.effects.markup.clone(),
                });
            }
        } else if let Some(grouped) = &style.effects.grouped {
            boxes.push(Boxed {
                byte: offset,
                kind: BoxKind::Grouped(grouped.clone()),
                markup: style.effects.markup.clone(),
            });
        } else if let Some(atom) = &style.effects.atom {
            // An atom is one character in the document, shown as its text.
            for (byte, _) in text.char_indices() {
                boxes.push(Boxed {
                    byte: offset + byte,
                    kind: BoxKind::Atom(atom.clone(), style.clone()),
                    markup: style.effects.markup.clone(),
                });
            }
        } else if text.contains('\t') {
            let mut boxed = String::with_capacity(text.len() + 8);
            for c in text.chars() {
                if c == '\t' {
                    boxes.push(Boxed {
                        byte: offset + boxed.len(),
                        kind: BoxKind::Tab(style.clone()),
                        markup: style.effects.markup.clone(),
                    });
                    boxed.push(BOX);
                } else {
                    boxed.push(c);
                }
            }
            *text = boxed;
        }
        offset += text.len();
    }
    Some(Prepared { spans, boxes })
}

/// `spans` with casing and hiding applied.
fn cased(spans: &[Span<'_>]) -> Vec<(String, SpanStyle)> {
    let mut out: Vec<(String, SpanStyle)> = Vec::new();
    for span in spans {
        let effects = &span.style.effects;
        if effects.hidden {
            let text = span
                .text
                .chars()
                .flat_map(|c| std::iter::repeat_n(HIDDEN, c.len_utf16()))
                .collect();
            out.push((text, span.style.clone()));
            continue;
        }
        match effects.caps {
            Caps::Normal => out.push((span.text.to_owned(), span.style.clone())),
            Caps::All => out.push((span.text.chars().map(upper).collect(), span.style.clone())),
            Caps::Small => {
                let small = SpanStyle {
                    size: span.style.size * SMALL_CAPS_SCALE,
                    ..span.style.clone()
                };
                let mut current: Option<(String, bool)> = None;
                for c in span.text.chars() {
                    let lower = c.is_lowercase() && upper(c) != c;
                    match &mut current {
                        Some((text, was_lower)) if *was_lower == lower => text.push(upper(c)),
                        _ => {
                            if let Some((text, was_lower)) = current.take() {
                                out.push((
                                    text,
                                    if was_lower {
                                        small.clone()
                                    } else {
                                        span.style.clone()
                                    },
                                ));
                            }
                            current = Some((upper(c).to_string(), lower));
                        }
                    }
                }
                if let Some((text, was_lower)) = current {
                    out.push((text, if was_lower { small } else { span.style.clone() }));
                }
            }
        }
    }
    out
}

/// `c` in capitals, when that is one character of the same length.
fn upper(c: char) -> char {
    let mut upper = c.to_uppercase();
    match (upper.next(), upper.next()) {
        (Some(u), None) if u.len_utf8() == c.len_utf8() => u,
        _ => c,
    }
}

/// The effects to draw of `spans`, and for each span its number in them,
/// counted from 1; 0 for none.
pub(super) fn effects<'a>(spans: &'a [Span<'_>]) -> (Vec<&'a Effects>, Vec<u32>) {
    let mut list = Vec::new();
    let numbers = spans
        .iter()
        .map(|span| {
            let effects = &span.style.effects;
            if effects.underline.is_none()
                && effects.strike == Strike::None
                && effects.background.is_none()
                && effects.shift == 0.
                && effects.scale.is_none()
                && !effects.glyph.any()
                && effects.text_effect.is_none()
                && effects.markup.is_none()
            {
                return 0;
            }
            list.push(effects);
            list.len() as u32
        })
        .collect();
    (list, numbers)
}
