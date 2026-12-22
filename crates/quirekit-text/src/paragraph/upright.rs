//! Upright characters of vertical text. A vertical line is set as a
//! horizontal one and turned a quarter clockwise when painted; characters
//! of East Asian text then stand back up around their em boxes, while
//! Latin text, brackets and dashes stay turned with the line.

use std::ops::Range;

use skrifa::{FontRef, MetadataProvider};

use super::{
    TextEngine,
    runs::{self, GlyphRun},
    types::Span,
};

/// How far above the baseline the middle of an ideograph's em box lies, in
/// ems.
const CENTER_RAISE: f32 = 0.38;

/// The code points that stand upright in vertical text: those UAX #50
/// classes `U` or `Tu`, within the blocks East Asian text uses. Sorted.
#[rustfmt::skip]
const UPRIGHT: &[(u32, u32)] = &[
    (0x00a7, 0x00a7), (0x00a9, 0x00a9), (0x00ae, 0x00ae), (0x00b1, 0x00b1), (0x00bc, 0x00be),
    (0x00d7, 0x00d7), (0x00f7, 0x00f7), (0x1100, 0x11ff), (0x1401, 0x167f), (0x18b0, 0x18ff),
    (0x2016, 0x2016), (0x2020, 0x2021), (0x2030, 0x2031), (0x203b, 0x203c), (0x2042, 0x2042),
    (0x2047, 0x2049), (0x2051, 0x2051), (0x2100, 0x2101), (0x2103, 0x2109), (0x210f, 0x210f),
    (0x2113, 0x2114), (0x2116, 0x2117), (0x211e, 0x2123), (0x2125, 0x2125), (0x2127, 0x2127),
    (0x2129, 0x2129), (0x212e, 0x212e), (0x2135, 0x213f), (0x2145, 0x214a), (0x214c, 0x214d),
    (0x214f, 0x2189), (0x218c, 0x218f), (0x221e, 0x221e), (0x2234, 0x2235), (0x2300, 0x2307),
    (0x230c, 0x231f), (0x2322, 0x2328), (0x232b, 0x232b), (0x237d, 0x239a), (0x23be, 0x23cd),
    (0x23cf, 0x23cf), (0x23d1, 0x23db), (0x23e2, 0x2422), (0x2424, 0x24ff), (0x25a0, 0x2619),
    (0x2620, 0x2767), (0x2776, 0x2793), (0x2b12, 0x2b2f), (0x2b50, 0x2b59), (0x2bb8, 0x2bff),
    (0x2e80, 0x3007), (0x3012, 0x3013), (0x3020, 0x302f), (0x3031, 0x309f), (0x30a1, 0x30fb),
    (0x30fd, 0xa4cf), (0xa960, 0xa97f), (0xac00, 0xd7ff), (0xe000, 0xfaff), (0xfe10, 0xfe1f),
    (0xfe30, 0xfe48), (0xfe50, 0xfe57), (0xfe5f, 0xfe62), (0xfe64, 0xfe6f), (0xff01, 0xff07),
    (0xff0a, 0xff0c), (0xff0e, 0xff19), (0xff1f, 0xff3a), (0xff3c, 0xff3c), (0xff3e, 0xff3e),
    (0xff40, 0xff5a), (0xffe0, 0xffe2), (0xffe4, 0xffe7), (0x1f000, 0x1faff), (0x20000, 0x3fffd),
];

/// Whether `character` stands upright in vertical text.
fn stands(character: char) -> bool {
    let code = character as u32;
    let index = UPRIGHT.partition_point(|&(_, last)| last < code);
    UPRIGHT.get(index).is_some_and(|&(first, _)| first <= code)
}

/// The form `character` takes in vertical text when it has one of its own:
/// punctuation that sits in another corner of its em box there.
fn vertical_form(character: char) -> Option<char> {
    Some(match character {
        '，' | '﹐' => '\u{fe10}',
        '、' | '﹑' => '\u{fe11}',
        '。' | '﹒' => '\u{fe12}',
        '！' => '\u{fe15}',
        '？' => '\u{fe16}',
        _ => return None,
    })
}

/// The first character of `text` in each of `ranges`, and its byte.
pub(super) fn characters(ranges: &[Range<usize>], text: &str) -> Vec<(char, usize)> {
    let first = |range: &Range<usize>| {
        let character = text[range.start..].chars().next().unwrap_or(' ');
        (character, range.start)
    };
    ranges.iter().map(first).collect()
}

/// A character whose own font has no glyph for its vertical form.
pub(super) struct Missing {
    /// Its run among the paragraph's, and its glyph there.
    run: usize,
    glyph: usize,
    form: char,
    byte: usize,
}

/// Marks the glyphs of `run`, the paragraph's `number`th, that stand
/// upright, drawing the characters `characters` from pens `advances` wide;
/// those with a vertical form are drawn as it, or listed in `missing` when
/// the font has none.
pub(super) fn stand(
    run: &mut GlyphRun,
    number: usize,
    characters: &[(char, usize)],
    advances: &[f32],
    missing: &mut Vec<Missing>,
) {
    if !characters.iter().any(|&(character, _)| stands(character)) {
        return;
    }
    let font = FontRef::from_index(run.font.data.as_ref(), run.font.index).ok();
    let mut previous: Option<(usize, (f32, f32))> = None;
    for (index, &(character, byte)) in characters.iter().enumerate() {
        let (_, x, y) = run.glyphs[index];
        // The glyphs of one character turn together, around the first's box.
        let center = match previous {
            Some((of, center)) if of == byte => center,
            _ => (
                x + advances[index].min(run.size) / 2.,
                y - run.size * CENTER_RAISE,
            ),
        };
        previous = Some((byte, center));
        let upright = stands(character);
        run.upright.push(upright.then_some(center));
        let Some(form) = vertical_form(character) else {
            continue;
        };
        match font.as_ref().and_then(|font| font.charmap().map(form)) {
            Some(glyph) => run.glyphs[index].0 = glyph.to_u32(),
            None => missing.push(Missing {
                run: number,
                glyph: index,
                form,
                byte,
            }),
        }
    }
}

impl TextEngine {
    /// Draws the characters `missing` lists from `runs` in the fonts the
    /// system has for their vertical forms; `spans` are the text's.
    pub(super) fn stand_missing(
        &mut self,
        runs: &mut Vec<GlyphRun>,
        missing: Vec<Missing>,
        spans: &[Span<'_>],
    ) {
        // From the last glyph on, so that the indices before stay true.
        for gap in missing.into_iter().rev() {
            let mut end = 0;
            let Some(span) = spans.iter().find(|span| {
                end += span.text.len();
                gap.byte < end
            }) else {
                continue;
            };
            let mut buffer = [0; 4];
            let text = &*gap.form.encode_utf8(&mut buffer);
            let line = self.set_line(text, &span.style);
            let Some(mut form) = runs::collect(&line, &mut self.faces, &[], text).pop() else {
                continue;
            };
            let run = &mut runs[gap.run];
            let (_, x, y) = run.glyphs.remove(gap.glyph);
            let center = run.upright.remove(gap.glyph);
            let (start, end) = run.sources.remove(gap.glyph);
            for glyph in &mut form.glyphs {
                (glyph.1, glyph.2) = (x, y);
            }
            form.upright = vec![center; form.glyphs.len()];
            // It still reads as the character written.
            form.text = run.text[start as usize..end as usize].into();
            form.sources = vec![(0, end - start); form.glyphs.len()];
            form.ink = run.ink;
            form.scale = run.scale;
            form.effects = run.effects;
            form.text_effect = run.text_effect.clone();
            form.rect = run.rect;
            form.strikes.clear();
            form.markup.clear();
            form.background = None;
            runs.push(form);
        }
    }
}
