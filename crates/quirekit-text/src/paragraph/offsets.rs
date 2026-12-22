//! UTF-16 offsets and the UTF-8 byte indices parley uses.

use super::types::Span;

/// The byte index of every UTF-16 offset of a text.
pub(super) struct Offsets {
    /// `bytes[i]` is the byte index of UTF-16 offset `i`; every unit of a
    /// character, as of a surrogate pair, maps to its start. One more entry
    /// than the text has units, for the end.
    bytes: Vec<u32>,
}

impl Span<'_> {
    /// How many UTF-16 offsets it takes up.
    pub(super) fn units(&self) -> usize {
        match &self.style.effects.grouped {
            Some(grouped) => grouped.units,
            None => self.text.encode_utf16().count(),
        }
    }
}

impl Offsets {
    /// The offsets of the joined text of `spans`.
    pub(super) fn new(spans: &[Span<'_>]) -> Self {
        let length: usize = spans.iter().map(|span| span.text.len()).sum();
        let mut bytes = Vec::with_capacity(length + 1);
        let mut start = 0;
        for span in spans {
            if span.style.effects.grouped.is_some() {
                bytes.extend(std::iter::repeat_n(start as u32, span.units()));
            } else {
                for (index, ch) in span.text.char_indices() {
                    for _ in 0..ch.len_utf16() {
                        bytes.push((start + index) as u32);
                    }
                }
            }
            start += span.text.len();
        }
        bytes.push(start as u32);
        Self { bytes }
    }

    /// The number of UTF-16 units.
    pub(super) fn len(&self) -> usize {
        self.bytes.len() - 1
    }

    /// The byte index of `offset`, clamped to the end.
    pub(super) fn byte(&self, offset: usize) -> usize {
        self.bytes[offset.min(self.len())] as usize
    }

    /// The UTF-16 offset of the character starting at byte `index`; a
    /// byte inside a character gives the character's start.
    pub(super) fn utf16(&self, index: usize) -> usize {
        // The first entry at or past `index`, then back over the duplicate
        // entries of its character.
        let at = self.bytes.partition_point(|&b| (b as usize) < index);
        let at = at.min(self.len());
        if self.bytes[at] as usize > index && at > 0 {
            let start = self.bytes[at - 1];
            return self.bytes.partition_point(|&b| b < start);
        }
        at
    }
}
