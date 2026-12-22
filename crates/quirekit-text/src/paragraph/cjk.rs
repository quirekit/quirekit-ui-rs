//! Gaps between characters of East Asian text: automatic space where
//! ideographs meet Latin letters or digits, and justification between
//! ideographs, kana and Hangul. The layout applies them between the
//! characters of a line, never before its first.

use super::types::{CjkSpacing, Span};

/// The gap before each character of `text` and whether justification may
/// widen it, for `spans` covering `text`; none when no character has one.
pub(super) fn char_gaps(
    text: &str,
    spans: &[Span<'_>],
    spacing: CjkSpacing,
    justify: bool,
) -> Option<(Vec<f32>, Vec<bool>)> {
    if spacing.latin <= 0. && spacing.numeric <= 0. && !justify {
        return None;
    }
    let sizes = spans.iter().flat_map(|span| {
        span.text
            .chars()
            .map(|_| (span.style.size, span.style.effects.fit))
    });
    let mut before: Vec<f32> = Vec::new();
    let mut justifiable: Vec<bool> = Vec::new();
    // The previous character, its size, and the last one that is not a
    // combining mark: a mark belongs to the letter before it.
    let mut previous: Option<(char, f32)> = None;
    let mut base: Option<(char, f32)> = None;
    let mut last_fit = None;
    for (index, (character, (size, fit))) in text.chars().zip(sizes).enumerate() {
        let inside = fit.is_some() && fit == last_fit;
        last_fit = fit;
        if let (Some((left, left_size)), Some((last, _))) = (base, previous)
            && !inside
        {
            let gap = auto_space(left, left_size, character, size, spacing);
            if gap > 0. {
                before.resize(index, 0.);
                before.push(gap);
            }
            if justify && is_cjk_letter(last) && is_cjk_letter(character) {
                justifiable.resize(index, false);
                justifiable.push(true);
            }
        }
        previous = Some((character, size));
        if !is_combining(character) {
            base = Some((character, size));
        }
    }
    (!before.is_empty() || !justifiable.is_empty()).then_some((before, justifiable))
}

/// The automatic space between `left` and `right`, each with its font
/// size: a fraction of the ideograph's size where an ideograph meets a
/// Latin letter or an ASCII digit.
fn auto_space(
    left: char,
    left_size: f32,
    right: char,
    right_size: f32,
    spacing: CjkSpacing,
) -> f32 {
    let ratio = |other: char| {
        if is_latin(other) {
            spacing.latin
        } else if other.is_ascii_digit() {
            spacing.numeric
        } else {
            0.
        }
    };
    if is_han(left) {
        ratio(right) * left_size
    } else if is_han(right) {
        ratio(left) * right_size
    } else {
        0.
    }
}

/// Whether `character` is a Han ideograph.
fn is_han(character: char) -> bool {
    matches!(character as u32,
        0x3400..=0x4dbf | 0x4e00..=0x9fff | 0xf900..=0xfaff | 0x20000..=0x323af)
}

/// Whether `character` is a letter of Chinese, Japanese or Korean text:
/// a Han ideograph, kana or Hangul, not punctuation.
fn is_cjk_letter(character: char) -> bool {
    is_han(character)
        || matches!(character as u32,
            0x3040..=0x30ff | 0x31f0..=0x31ff | 0xff66..=0xff9f
            | 0x1100..=0x11ff | 0x3130..=0x318f | 0xac00..=0xd7af)
}

/// Whether `character` is a Latin letter, not a full-width form.
fn is_latin(character: char) -> bool {
    character.is_ascii_alphabetic()
        || matches!(character as u32,
            0xc0..=0xd6 | 0xd8..=0xf6 | 0xf8..=0x24f | 0x1e00..=0x1eff)
}

/// Whether `character` is a combining mark of Latin text.
fn is_combining(character: char) -> bool {
    matches!(character as u32, 0x300..=0x36f)
}
