//! Text set as one unit in a line: an atom, one character shown as a string
//! such as a field's result, or grouped text. Each is an
//! inline box whose glyphs are set alone and moved into the box once the
//! lines are broken.

use std::sync::Arc;

use parley::{Layout, PositionedLayoutItem};

use super::{
    TextEngine, marker,
    runs::{self, GlyphRun, Paint},
    transform::{self, BoxKind, Boxed},
    types::{Span, SpanStyle},
    underline::{self, SetUnderline},
};

/// A box's text as set alone, its origin at the left of its baseline.
#[derive(Default)]
pub(super) struct SetAtom {
    pub(super) runs: Vec<GlyphRun>,
    pub(super) underlines: Vec<SetUnderline>,
    pub(super) width: f32,
    /// The room it needs above and below the baseline; 0 to leave the line
    /// as it is.
    pub(super) ascent: f32,
    pub(super) descent: f32,
}

impl TextEngine {
    /// Each box's text set alone, for `upright` text or not; none for
    /// other boxes.
    pub(super) fn atoms(&mut self, boxes: &[Boxed], upright: bool) -> Vec<Option<SetAtom>> {
        boxes
            .iter()
            .map(|boxed| match &boxed.kind {
                BoxKind::Atom(text, style) => {
                    let layout = self.set_line(text, style);
                    let runs = runs::collect(&layout, &mut self.faces, &[], text);
                    let mut set = SetAtom::new(&layout, runs, Vec::new());
                    set.shift(0., -style.effects.shift);
                    (set.ascent, set.descent) = (0., 0.);
                    Some(set)
                }
                BoxKind::Grouped(grouped) => Some(self.grouped(grouped, upright)),
                BoxKind::Tab(_) | BoxKind::Object(_) => None,
            })
            .collect()
    }

    /// `texts` set on one line with all their effects; `base` is the style
    /// of none. In `upright` text East Asian characters stand up.
    pub(super) fn layer(
        &mut self,
        texts: &[(Arc<str>, SpanStyle)],
        base: &SpanStyle,
        upright: bool,
    ) -> SetAtom {
        let spans: Vec<Span<'_>> = texts
            .iter()
            .map(|(text, style)| Span {
                text,
                style: style.clone(),
            })
            .collect();
        let (effects, numbers) = transform::effects(&spans);
        let layout = self.set_spans(&spans, base, &numbers);
        let text: String = spans.iter().map(|span| span.text).collect();
        let (mut runs, missing) =
            runs::collect_standing(&layout, &mut self.faces, &effects, &text, upright);
        self.stand_missing(&mut runs, missing, &spans);
        SetAtom::new(&layout, runs, underline::underlines(&layout, &effects, &[]))
    }
}

impl SetAtom {
    /// The one line of `layout`, whose glyphs are `runs`.
    fn new(layout: &Layout<Paint>, runs: Vec<GlyphRun>, underlines: Vec<SetUnderline>) -> Self {
        let baseline = marker::first_baseline(layout);
        let mut set = Self {
            runs,
            underlines,
            width: layout.full_width(),
            ascent: 0.,
            descent: 0.,
        };
        set.shift(0., -baseline);
        for run in &set.runs {
            set.ascent = set.ascent.max(-run.rect.y);
            set.descent = set.descent.max(run.rect.y + run.rect.height);
        }
        set
    }

    /// Draws what `other` does too.
    pub(super) fn take(&mut self, mut other: Self) {
        self.runs.append(&mut other.runs);
        self.underlines.append(&mut other.underlines);
    }

    /// Moves what it draws by `dx` and `dy`.
    pub(super) fn shift(&mut self, dx: f32, dy: f32) {
        for run in &mut self.runs {
            run.shift(dx, dy);
        }
        for underline in &mut self.underlines {
            underline.shift(dx, dy);
        }
    }
}

/// Moves `atoms` to where `layout` put their boxes and adds what they draw
/// to a paragraph's `runs` and `underlines`.
pub(super) fn place(
    layout: &Layout<Paint>,
    boxes: &[Boxed],
    mut atoms: Vec<Option<SetAtom>>,
    runs: &mut Vec<GlyphRun>,
    underlines: &mut Vec<SetUnderline>,
) {
    if atoms.iter().all(Option::is_none) {
        return;
    }
    for line in layout.lines() {
        let baseline = line.metrics().baseline;
        for item in line.items() {
            let PositionedLayoutItem::InlineBox(inline) = item else {
                continue;
            };
            let id = inline.id as usize;
            let Some(mut atom) = atoms.get_mut(id).and_then(Option::take) else {
                continue;
            };
            atom.shift(inline.x, baseline);
            if let Some(boxed) = boxes.get(id)
                && matches!(boxed.kind, BoxKind::Atom(..))
                && let Some(markup) = &boxed.markup
                && let Some(run) = atom.runs.first_mut()
            {
                run.markup = markup.lines(inline.x, inline.width, baseline, run.size);
            }
            runs.append(&mut atom.runs);
            underlines.append(&mut atom.underlines);
        }
    }
}
