//! Text set as one unit that the caret steps over as one character: under
//! a guide, as two small lines in one, or turned against its line.

use std::sync::Arc;

use super::{
    TextEngine,
    atoms::SetAtom,
    types::{Rect, ScriptFamilies, SpanStyle},
};

/// How far above the baseline turned text has its middle, in ems: that of
/// an ideograph.
const CENTER_RAISE: f32 = 0.36;
/// How far the lower of two lines is below the baseline, in its font size.
/// The upper is a whole size above it.
const LOWER_LINE: f32 = 0.29;
/// Points in a logical pixel.
const POINTS: f32 = 0.75;

/// Text in runs.
type Texts = Vec<(Arc<str>, SpanStyle)>;

/// Text set as one unit.
#[derive(Clone, Debug, PartialEq)]
pub struct Grouped {
    /// How many UTF-16 offsets it stands for.
    pub units: usize,
    /// The text, in runs.
    pub text: Texts,
    /// The style of none of it.
    pub style: SpanStyle,
    /// How it is set.
    pub form: GroupForm,
}

/// How text that is one unit is set.
#[derive(Clone, Debug, PartialEq)]
pub enum GroupForm {
    /// With a smaller text over it, such as a phonetic guide.
    Guided {
        /// The text over it.
        guide: Box<(Arc<str>, SpanStyle)>,
        /// How far the guide's baseline is above the text's, in logical
        /// pixels.
        raise: f32,
        /// Where the shorter of the two is along the longer.
        align: GuideAlign,
    },
    /// As two lines of half its size, in the height of one.
    TwoLines {
        /// What goes before and after the two, at full size.
        brackets: Option<(char, char)>,
    },
    /// A quarter turn counterclockwise from its line, which in vertical text
    /// makes it horizontal.
    Turned {
        /// Whether it is made as narrow as one character.
        compress: bool,
    },
}

/// Where the shorter of a text and its guide is along the longer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuideAlign {
    /// Its middle.
    #[default]
    Center,
    /// Its left end.
    Left,
    /// Its right end.
    Right,
}

impl TextEngine {
    /// `grouped` set alone; in `upright` text its East Asian characters
    /// stand up.
    pub(super) fn grouped(&mut self, grouped: &Grouped, upright: bool) -> SetAtom {
        match &grouped.form {
            GroupForm::Guided {
                guide,
                raise,
                align,
            } => {
                let text = self.layer(&grouped.text, &grouped.style, upright);
                let guide = self.layer(std::slice::from_ref(&**guide), &guide.1, upright);
                guided(text, guide, *raise, *align)
            }
            GroupForm::TwoLines { brackets } => self.two_lines(grouped, *brackets, upright),
            GroupForm::Turned { compress } => self.turned(grouped, *compress),
        }
    }

    /// The text of `grouped` as Word sets two lines in one: broken where the
    /// upper line has half its width, the shorter line spread to the longer.
    fn two_lines(
        &mut self,
        grouped: &Grouped,
        brackets: Option<(char, char)>,
        upright: bool,
    ) -> SetAtom {
        let full = body(grouped);
        let small: Texts = grouped
            .text
            .iter()
            .map(|(text, style)| (text.clone(), at_half(style)))
            .collect();
        let size = small.iter().fold(0_f32, |size, run| size.max(run.1.size));
        let pieces = pieces(&small);
        let widths: Vec<f32> = pieces
            .iter()
            .map(|piece| self.layer(piece, &grouped.style, upright).width)
            .collect();
        let half = widths.iter().sum::<f32>() / 2.;
        let (mut upper, mut width) = (0, 0.);
        while upper + 1 < pieces.len() && width < half {
            width += widths[upper];
            upper += 1;
        }
        let rows = [pieces[..upper].concat(), pieces[upper..].concat()];
        let set = rows
            .each_ref()
            .map(|row| self.layer(row, &grouped.style, upright));
        let width = set[0].width.max(set[1].width);
        let [mut above, mut below] = [0, 1].map(|row| {
            let gaps = characters(&rows[row]).saturating_sub(1);
            let spare = width - set[row].width;
            let gap = if gaps > 0 { spare / gaps as f32 } else { 0. };
            self.layer(&spread(&rows[row], gap), &grouped.style, upright)
        });
        if upper > 0 {
            above.shift(0., -size);
            below.shift(0., size * LOWER_LINE);
        }

        let mut bracket = |one: Option<char>| {
            let text = one.map(|one| (one.to_string().into(), bracketing(&full)));
            let text: Texts = text.into_iter().collect();
            self.layer(&text, &full, upright)
        };
        let open = bracket(brackets.map(|pair| pair.0));
        let mut close = bracket(brackets.map(|pair| pair.1));
        // The line stays as tall as full text makes it.
        let line = self.layer(&[("国".into(), full.clone())], &full, false);
        let start = if brackets.is_some() { open.width } else { 0. };
        above.shift(start, 0.);
        below.shift(start, 0.);
        close.shift(start + width, 0.);
        let end = if brackets.is_some() { close.width } else { 0. };
        let mut all = SetAtom {
            width: start + width + end,
            ascent: line.ascent,
            descent: line.descent,
            ..SetAtom::default()
        };
        for part in [open, above, below, close] {
            all.take(part);
        }
        all
    }

    /// The text of `grouped` turned to read upwards, its middle where an
    /// ideograph has it.
    fn turned(&mut self, grouped: &Grouped, compress: bool) -> SetAtom {
        let full = body(grouped);
        let mut set = self.layer(&grouped.text, &grouped.style, false);
        let line = self.layer(&[("国".into(), full.clone())], &full, false);
        let em = full.size;
        let squeeze = if compress && set.width > em {
            em / set.width
        } else {
            1.
        };
        let (length, thickness) = (set.width * squeeze, set.ascent + set.descent);
        let center = (thickness / 2., -em * CENTER_RAISE);
        let start = center.0 - length / 2.;
        let baseline = center.1 + (set.ascent - set.descent) / 2.;
        for run in &mut set.runs {
            for glyph in &mut run.glyphs {
                *glyph = (glyph.0, start + glyph.1 * squeeze, baseline + glyph.2);
            }
            run.scale *= squeeze;
            run.upright = vec![Some(center); run.glyphs.len()];
            let end = start + (run.rect.x + run.rect.width) * squeeze;
            run.rect = Rect {
                x: 0.,
                y: center.1 - (end - center.0),
                width: thickness,
                height: run.rect.width * squeeze,
            };
            if let Some((rect, _)) = &mut run.background {
                *rect = run.rect;
            }
            // Lines are only drawn along the paragraph's.
            run.strikes.clear();
            run.markup.clear();
        }
        SetAtom {
            underlines: Vec::new(),
            width: thickness,
            ascent: line.ascent.max(length / 2. - center.1),
            descent: line.descent.max(length / 2. + center.1),
            ..set
        }
    }
}

/// `text` under `guide`, whose baseline is `raise` above it.
fn guided(mut text: SetAtom, mut guide: SetAtom, raise: f32, align: GuideAlign) -> SetAtom {
    let width = text.width.max(guide.width);
    let offset = |layer: f32| match align {
        GuideAlign::Center => (width - layer) / 2.,
        GuideAlign::Left => 0.,
        GuideAlign::Right => width - layer,
    };
    text.shift(offset(text.width), 0.);
    guide.shift(offset(guide.width), -raise);
    let mut all = SetAtom {
        width,
        ascent: text.ascent.max(guide.ascent + raise),
        descent: text.descent.max(guide.descent - raise),
        ..SetAtom::default()
    };
    all.take(text);
    all.take(guide);
    all
}

/// The style of the largest text of `grouped`, which sets the height of its
/// line.
fn body(grouped: &Grouped) -> SpanStyle {
    let mut body = None;
    for (_, style) in &grouped.text {
        if body.is_none_or(|body: &SpanStyle| style.size > body.size) {
            body = Some(style);
        }
    }
    let mut body = body.unwrap_or(&grouped.style).clone();
    body.effects = Default::default();
    body
}

/// `style` at half its size in points, rounded down to a half point.
fn at_half(style: &SpanStyle) -> SpanStyle {
    let points = (style.size * POINTS + 0.001).floor() / 2.;
    SpanStyle {
        size: points / POINTS,
        ..style.clone()
    }
}

/// `full` for brackets, which are in its East Asian font.
fn bracketing(full: &SpanStyle) -> SpanStyle {
    let mut style = full.clone();
    if let Some(face) = style.scripts.east_asian.take() {
        style.family = face.family;
        style.line_scale = face.line_scale;
        style.face_weight = face.face_weight;
    }
    style.scripts = ScriptFamilies::default();
    style
}

/// `texts` cut where a line can break: around each East Asian character and
/// space, not within a word.
fn pieces(texts: &Texts) -> Vec<Texts> {
    let mut pieces: Vec<Texts> = Vec::new();
    let mut before = None;
    for (text, style) in texts {
        for one in text.chars() {
            let cut = breaks(one) || before.is_none_or(breaks);
            before = Some(one);
            let piece = match pieces.last_mut().filter(|_| !cut) {
                Some(piece) => piece,
                None => {
                    pieces.push(Vec::new());
                    pieces.last_mut().expect("just added")
                }
            };
            match piece.last_mut().filter(|run| run.1 == *style) {
                Some(run) => run.0 = format!("{}{one}", run.0).into(),
                None => piece.push((one.to_string().into(), style.clone())),
            }
        }
    }
    pieces
}

/// Whether a line can break beside `one`.
fn breaks(one: char) -> bool {
    one.is_whitespace()
        || matches!(one as u32,
            0x1100..=0x11ff | 0x2e80..=0xa4cf | 0xac00..=0xd7ff | 0xf900..=0xfaff
            | 0xfe30..=0xfe4f | 0xff00..=0xffef | 0x20000..=0x3ffff)
}

fn characters(texts: &Texts) -> usize {
    texts.iter().map(|(text, _)| text.chars().count()).sum()
}

/// `texts` with `gap` more after each character but the last.
fn spread(texts: &Texts, gap: f32) -> Texts {
    let mut spread = Vec::new();
    for (index, (text, style)) in texts.iter().enumerate() {
        let mut wide = style.clone();
        wide.effects.letter_spacing += gap;
        let last = text
            .char_indices()
            .next_back()
            .filter(|_| index + 1 == texts.len() && gap > 0.);
        match last {
            Some((at, _)) => {
                spread.push((text[..at].into(), wide));
                spread.push((text[at..].into(), style.clone()));
            }
            None => spread.push((text.clone(), wide)),
        }
    }
    spread.retain(|(text, _)| !text.is_empty());
    spread
}
