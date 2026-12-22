//! Character tests with the meaning the web parser's regular expressions give
//! them. Text is UTF-16, so every position equals the public offset.

use crate::punctuation::PUNCTUATION;

/// Space, tab or a line break.
pub(crate) fn is_space(unit: u16) -> bool {
    matches!(unit, 0x20 | 0x09 | 0x0a | 0x0d)
}

pub(crate) fn is_blank(unit: u16) -> bool {
    matches!(unit, 0x20 | 0x09)
}

/// JavaScript's `\s`.
pub(crate) fn is_white(unit: u16) -> bool {
    match unit {
        0x09..=0x0d | 0x20 => true,
        0..=0x9f => false,
        0xa0 | 0x1680 | 0x2000..=0x200a | 0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000 | 0xfeff => {
            true
        }
        _ => false,
    }
}

pub(crate) fn ascii(unit: u16) -> u8 {
    if unit < 0x80 { unit as u8 } else { 0xff }
}

pub(crate) fn is_digit(unit: u16) -> bool {
    ascii(unit).is_ascii_digit()
}

pub(crate) fn is_letter(unit: u16) -> bool {
    ascii(unit).is_ascii_alphabetic()
}

pub(crate) fn is_alphanumeric(unit: u16) -> bool {
    ascii(unit).is_ascii_alphanumeric()
}

/// JavaScript's `\w`.
pub(crate) fn is_word(unit: u16) -> bool {
    is_alphanumeric(unit) || unit == b'_' as u16
}

pub(crate) fn is_punctuation(unit: u16) -> bool {
    if unit < 0x80 {
        return (unit as u8).is_ascii_punctuation();
    }
    // Ideographs, kana and Hangul are the common case in Chinese text.
    if (0x3400..=0x9fff).contains(&unit) && !(0x4dc0..=0x4dff).contains(&unit) {
        return false;
    }
    let at = PUNCTUATION.partition_point(|&(_, last)| last < unit);
    PUNCTUATION.get(at).is_some_and(|&(first, _)| first <= unit)
}

pub(crate) fn unit_at(text: &[u16], at: usize) -> u16 {
    text.get(at).copied().unwrap_or(0)
}

pub(crate) fn skip_space(text: &[u16], mut from: usize) -> usize {
    while from < text.len() && is_space(text[from]) {
        from += 1;
    }
    from
}

pub(crate) fn skip_space_back(text: &[u16], mut at: usize, to: usize) -> usize {
    while at > to && is_space(text[at - 1]) {
        at -= 1;
    }
    at
}

/// The position after the units from `from` on that satisfy `test`.
pub(crate) fn skip_while(text: &[u16], mut from: usize, test: impl Fn(u16) -> bool) -> usize {
    while from < text.len() && test(text[from]) {
        from += 1;
    }
    from
}

pub(crate) fn trim(text: &[u16]) -> &[u16] {
    let from = skip_while(text, 0, is_white);
    &trim_end(text)[from.min(trim_end(text).len())..]
}

pub(crate) fn trim_end(text: &[u16]) -> &[u16] {
    let mut end = text.len();
    while end > 0 && is_white(text[end - 1]) {
        end -= 1;
    }
    &text[..end]
}

pub(crate) fn starts_with(text: &[u16], from: usize, word: &str) -> bool {
    text.get(from..from + word.len())
        .is_some_and(|part| part.iter().zip(word.bytes()).all(|(&a, b)| a == b as u16))
}

/// `word` must be lowercase.
pub(crate) fn starts_with_ignore_case(text: &[u16], from: usize, word: &str) -> bool {
    text.get(from..from + word.len()).is_some_and(|part| {
        part.iter()
            .zip(word.bytes())
            .all(|(&a, b)| ascii(a).to_ascii_lowercase() == b)
    })
}

/// Where `word` first occurs at or after `from`.
pub(crate) fn find(text: &[u16], from: usize, word: &str) -> Option<usize> {
    let first = word.as_bytes()[0] as u16;
    let last = text.len().checked_sub(word.len())?;
    (from..=last).find(|&at| text[at] == first && starts_with(text, at, word))
}

/// A character reference, `&name;` or `&#10;`, without the ampersand. Returns
/// the position after the semicolon.
pub(crate) fn entity_end(text: &[u16], from: usize) -> Option<usize> {
    let end = if unit_at(text, from) == b'#' as u16 {
        let hex = matches!(ascii(unit_at(text, from + 1)), b'x' | b'X');
        let start = from + if hex { 2 } else { 1 };
        let end = skip_while(text, start, |unit| {
            if hex {
                ascii(unit).is_ascii_hexdigit()
            } else {
                is_digit(unit)
            }
        });
        (end > start).then_some(end)?
    } else {
        let end = skip_while(text, from, is_word);
        (end > from).then_some(end)?
    };
    (unit_at(text, end) == b';' as u16).then_some(end + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn punctuation_covers_ascii_and_full_width() {
        for mark in "!~|$^。，“”！（）《》…—·「」€😀"
            .encode_utf16()
            .filter(|unit| !(0xd800..0xe000).contains(unit))
        {
            assert!(is_punctuation(mark), "{mark:x}");
        }
        for letter in "aZ0中あ한é".encode_utf16() {
            assert!(!is_punctuation(letter), "{letter:x}");
        }
        assert!(is_punctuation(0x4dc0));
        assert!(!is_punctuation(0xd83d));
    }
}
