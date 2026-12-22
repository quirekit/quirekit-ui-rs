//! Lines under text: solid, dashed or wavy, one or two, and where they go
//! on each line. Geometry follows the web renderer's Word underlines.

use parley::{Layout, PositionedLayoutItem};

use super::{
    runs::{Paint, Stroke},
    transform::{BoxKind, Boxed},
    types::{Effects, Ink, SpanStyle},
};

/// A line under text.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Underline {
    /// How it is drawn.
    pub pattern: UnderlinePattern,
    /// Twice as thick.
    pub heavy: bool,
    /// Two lines in place of one.
    pub double: bool,
    /// Under the words only, not the space between them.
    pub words: bool,
    /// Its color; `None` is the text's.
    pub ink: Option<Ink>,
}

/// How an underline is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UnderlinePattern {
    /// Without gaps.
    #[default]
    Solid,
    /// Dots.
    Dotted,
    /// Dashes.
    Dash,
    /// Long dashes.
    LongDash,
    /// A dash and a dot by turns.
    DotDash,
    /// A dash and two dots by turns.
    DotDotDash,
    /// A wave.
    Wave,
}

impl UnderlinePattern {
    /// The lengths drawn and left out by turns, in line widths; none for
    /// lines without gaps.
    fn dashes(self) -> &'static [f32] {
        match self {
            Self::Solid | Self::Wave => &[],
            Self::Dotted => &[1., 2.],
            Self::Dash => &[5., 3.],
            Self::LongDash => &[10., 3.],
            Self::DotDash => &[6., 2., 1., 2.],
            Self::DotDotDash => &[6., 2., 1., 2., 1., 2.],
        }
    }
}

/// An underline as set on one line, in paragraph coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct SetUnderline {
    /// The lines drawn, one above the other. A wave runs along the middle
    /// of its line.
    pub lines: Vec<Stroke>,
    /// The baseline of the text it is under, which decides whether it shows.
    pub baseline: f32,
    /// Its color.
    pub ink: Ink,
    /// What it was set from.
    pub underline: Underline,
    /// The width of a thin line at the text's size, which dashes and waves
    /// are measured in.
    unit: f32,
}

/// A stretch of a wave: a quadratic curve to `to`, bent toward `control`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaveCurve {
    /// Where the curve is bent to.
    pub control: (f32, f32),
    /// Where it ends.
    pub to: (f32, f32),
}

impl SetUnderline {
    fn new(
        underline: Underline,
        (x, width): (f32, f32),
        baseline: f32,
        size: f32,
        ink: Ink,
    ) -> Self {
        let unit = (size / 18.).max(1.);
        let thickness = if underline.heavy { unit * 2. } else { unit };
        let wave = underline.pattern == UnderlinePattern::Wave;
        let gap = unit * if wave { 4. } else { 3. };
        let first = baseline + thickness * 2. - thickness / 2.;
        let lines = (0..if underline.double { 2 } else { 1 })
            .map(|line| Stroke {
                x,
                y: first + line as f32 * gap,
                width,
                thickness,
            })
            .collect();
        Self {
            lines,
            baseline,
            ink,
            underline,
            unit,
        }
    }

    /// The parts of `line` drawn: the whole of it, or its dashes.
    pub fn strokes(&self, line: Stroke) -> impl Iterator<Item = Stroke> + '_ {
        let dashes = self.underline.pattern.dashes();
        let end = line.x + line.width;
        let (mut x, mut step) = (line.x, 0);
        std::iter::from_fn(move || {
            if x >= end {
                return None;
            }
            let Some(&drawn) = dashes.get(step % dashes.len().max(1)) else {
                x = end;
                return Some(line);
            };
            let gap = dashes[(step + 1) % dashes.len()];
            let stroke = Stroke {
                x,
                width: (drawn * self.unit).min(end - x),
                ..line
            };
            x += (drawn + gap) * self.unit;
            step += 2;
            Some(stroke)
        })
    }

    /// The curves of the wave along `line`, which starts at its left end.
    pub fn wave(&self, line: Stroke) -> impl Iterator<Item = WaveCurve> {
        let (step, amplitude) = (self.unit * 4., self.unit * 1.5);
        let (end, middle) = (line.x + line.width, line.y + line.thickness / 2.);
        let (mut x, mut side) = (line.x, amplitude);
        std::iter::from_fn(move || {
            if x >= end {
                return None;
            }
            let next = (x + step).min(end);
            let curve = WaveCurve {
                control: ((x + next) / 2., middle + side),
                to: (next, middle),
            };
            (x, side) = (next, -side);
            Some(curve)
        })
    }
}

/// The underlines of `layout`, whose paints number `effects` and whose
/// inline boxes are `boxes`. Neighbours underlined alike share one line.
pub(super) fn underlines(
    layout: &Layout<Paint>,
    effects: &[&Effects],
    boxes: &[Boxed],
) -> Vec<SetUnderline> {
    let boxed = |boxed: &Boxed| match &boxed.kind {
        BoxKind::Tab(style) | BoxKind::Atom(_, style) => style.effects.underline.is_some(),
        BoxKind::Grouped(_) | BoxKind::Object(_) => false,
    };
    if effects.iter().all(|effects| effects.underline.is_none()) && !boxes.iter().any(boxed) {
        return Vec::new();
    }
    let mut list: Vec<SetUnderline> = Vec::new();
    for line in layout.lines() {
        let first = list.len();
        for item in line.items() {
            let set = match item {
                PositionedLayoutItem::GlyphRun(run) => {
                    let paint = run.style().brush;
                    let effects = (paint.effect as usize)
                        .checked_sub(1)
                        .and_then(|index| effects.get(index));
                    effects.and_then(|effects| {
                        set(
                            effects,
                            paint.ink,
                            run.run().font_size(),
                            (run.offset(), run.advance()),
                            run.baseline(),
                        )
                    })
                }
                PositionedLayoutItem::InlineBox(inline) => {
                    match boxes.get(inline.id as usize).map(|boxed| &boxed.kind) {
                        Some(BoxKind::Tab(style) | BoxKind::Atom(_, style)) => set(
                            &style.effects,
                            style.shown_ink(),
                            style.size,
                            (inline.x, inline.width),
                            line.metrics().baseline,
                        ),
                        _ => None,
                    }
                }
            };
            let Some(set) = set else { continue };
            match list[first..].last_mut() {
                Some(last) if last.continues(&set) => {
                    for (line, more) in last.lines.iter_mut().zip(&set.lines) {
                        line.width = more.x + more.width - line.x;
                    }
                }
                _ => list.push(set),
            }
        }
    }
    list
}

/// The underline `effects` put under text `size` tall, in `ink`, over
/// `span`.
pub(super) fn set(
    effects: &Effects,
    ink: Ink,
    size: f32,
    span: (f32, f32),
    baseline: f32,
) -> Option<SetUnderline> {
    let underline = effects.underline?;
    if span.1 <= 0. {
        return None;
    }
    let marked = effects.markup.as_ref().and_then(|markup| markup.ink);
    let ink = marked.or(underline.ink).unwrap_or(ink);
    Some(SetUnderline::new(
        underline,
        span,
        baseline - effects.shift,
        size,
        ink,
    ))
}

impl SetUnderline {
    /// Moves the underline by `dx` and `dy`.
    pub(super) fn shift(&mut self, dx: f32, dy: f32) {
        for line in &mut self.lines {
            line.x += dx;
            line.y += dy;
        }
        self.baseline += dy;
    }

    /// Whether `next` goes on where this ends, drawn alike.
    fn continues(&self, next: &Self) -> bool {
        let ends = self.lines[0].x + self.lines[0].width;
        self.underline == next.underline
            && self.ink == next.ink
            && self.unit == next.unit
            && self.baseline == next.baseline
            && (ends - next.lines[0].x).abs() < 0.01
    }
}

/// `spans` with the space between words under word underlines cut out of
/// them.
pub(super) fn split_words(spans: Vec<(String, SpanStyle)>) -> Vec<(String, SpanStyle)> {
    let words = |style: &SpanStyle| style.effects.underline.is_some_and(|line| line.words);
    if !spans.iter().any(|(_, style)| words(style)) {
        return spans;
    }
    let mut out = Vec::new();
    for (text, style) in spans {
        if !words(&style) {
            out.push((text, style));
            continue;
        }
        let mut plain = style.clone();
        plain.effects.underline = None;
        let mut rest = text.as_str();
        while let Some(first) = rest.chars().next() {
            let space = first.is_whitespace();
            let end = rest
                .find(|c: char| c.is_whitespace() != space)
                .unwrap_or(rest.len());
            let style = if space { &plain } else { &style };
            out.push((rest[..end].to_owned(), style.clone()));
            rest = &rest[end..];
        }
    }
    out
}
