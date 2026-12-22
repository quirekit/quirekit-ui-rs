//! The glyphs of a laid-out paragraph, grouped by font, ready to paint.

use std::{collections::HashMap, ops::Range, sync::Arc};

use parley::{FontData, Layout, Line, PositionedLayoutItem};

use super::{
    types::{Effects, GlyphEffects, Ink, Rect, Strike, TextEffect},
    upright,
};
use crate::face::{FaceNames, face_names};

/// The faces read so far, by font blob and index: reading a face's names
/// parses its tables, so each is read once.
pub(super) type FaceCache = HashMap<(u64, u32), Option<Arc<FaceNames>>>;

/// Glyphs of one font, size and color on one line.
#[derive(Clone, Debug)]
pub struct GlyphRun {
    /// The face to draw with.
    pub face: Arc<FaceNames>,
    /// Font size in logical pixels.
    pub size: f32,
    /// Text color.
    pub ink: Ink,
    /// Whether the face draws color glyphs (emoji).
    pub color_glyphs: bool,
    /// How much wider than shaped the glyphs are drawn.
    pub scale: f32,
    /// Whether the text is bold but its face is not: the glyphs are drawn
    /// with their strokes thickened.
    pub embolden: bool,
    /// How far the glyphs lean right per unit of height, where the text is
    /// italic but its face is not; otherwise 0.
    pub slant: f32,
    /// How the glyphs are drawn: hollow, shadowed or in relief.
    pub effects: GlyphEffects,
    /// The run's WordArt fill, outline and shadow.
    pub text_effect: Option<Arc<TextEffect>>,
    /// The run's font box: its advance across, from the font's ascent to
    /// its descent.
    pub rect: Rect,
    /// The font file, for drawing glyph outlines.
    pub font: FontData,
    /// Where the font is set on its variation axes, by their tags; axes left
    /// out are at their defaults.
    pub variations: Vec<([u8; 4], f32)>,
    /// What the run reads.
    pub text: Arc<str>,
    /// The bytes of `text` each glyph draws. Glyphs that draw characters
    /// together have the same.
    pub sources: Vec<(u32, u32)>,
    /// Glyph ids and pen positions (x, baseline y) in paragraph coordinates.
    pub glyphs: Vec<(u32, f32, f32)>,
    /// For each glyph that stands upright when its line is turned a quarter
    /// clockwise, the point it stays upright around; empty when none does.
    pub upright: Vec<Option<(f32, f32)>>,
    /// Lines through the run: none, one or two.
    pub strikes: Vec<Stroke>,
    /// Lines marking the run and their colors.
    pub markup: Vec<(Stroke, Ink)>,
    /// A fill behind the run, from the top of its font to the bottom.
    pub background: Option<(Rect, Ink)>,
}

impl GlyphRun {
    /// Moves the run and all drawn with it by `dx` and `dy`.
    pub(super) fn shift(&mut self, dx: f32, dy: f32) {
        for glyph in &mut self.glyphs {
            glyph.1 += dx;
            glyph.2 += dy;
        }
        for point in self.upright.iter_mut().flatten() {
            point.0 += dx;
            point.1 += dy;
        }
        let markup = self.markup.iter_mut().map(|(stroke, _)| stroke);
        for stroke in self.strikes.iter_mut().chain(markup) {
            stroke.x += dx;
            stroke.y += dy;
        }
        let background = self.background.iter_mut().map(|(rect, _)| rect);
        for rect in background.chain([&mut self.rect]) {
            rect.x += dx;
            rect.y += dy;
        }
    }
}

/// A horizontal line drawn with text, in paragraph coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    /// Left end.
    pub x: f32,
    /// Top of the stroke.
    pub y: f32,
    /// Length.
    pub width: f32,
    /// Thickness.
    pub thickness: f32,
}

/// What text is painted with: its color, and which of the paragraph's
/// effects it has, counted from 1. Spans with different effects differ
/// in paint, so they never share a glyph run.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Paint {
    pub(super) ink: Ink,
    pub(super) effect: u32,
}

/// The glyph runs of `layout`, which was set from `text`, in visual order,
/// with the strikes, fills and raising of `effects`, which its paints number.
pub(super) fn collect(
    layout: &Layout<Paint>,
    faces: &mut FaceCache,
    effects: &[&Effects],
    text: &str,
) -> Vec<GlyphRun> {
    collect_standing(layout, faces, effects, text, false).0
}

/// The glyph runs of `layout` as [`collect`] lists them. In `standing` text
/// East Asian characters are marked as standing upright; those whose font
/// lacks their vertical form are returned too.
pub(super) fn collect_standing(
    layout: &Layout<Paint>,
    faces: &mut FaceCache,
    effects: &[&Effects],
    text: &str,
    standing: bool,
) -> (Vec<GlyphRun>, Vec<upright::Missing>) {
    let (mut runs, mut missing) = (Vec::new(), Vec::new());
    for line in layout.lines() {
        let sources = sources(&line);
        let mut drawn = 0;
        for item in line.items() {
            let PositionedLayoutItem::GlyphRun(glyph_run) = item else {
                continue;
            };
            let run = glyph_run.run();
            let first = drawn;
            drawn += glyph_run.glyphs().count();
            let font = run.font();
            let key = (font.data.id(), font.index);
            let Some(face) = faces
                .entry(key)
                .or_insert_with(|| face_names(font).map(Arc::new))
                .clone()
            else {
                continue;
            };
            let size = run.font_size();
            let style = glyph_run.style();
            let effect = (style.brush.effect as usize)
                .checked_sub(1)
                .and_then(|index| effects.get(index))
                .copied();
            let shift = effect.map_or(0., |effect| effect.shift);
            let baseline = glyph_run.baseline() - shift;
            let (x, width) = (glyph_run.offset(), glyph_run.advance());
            // The font's decoration offsets point up from the baseline.
            let metrics = run.font_metrics();
            let strike = |y: f32| Stroke {
                x,
                y,
                width,
                thickness: metrics.strikethrough_size.max(1.),
            };
            let middle = baseline - metrics.strikethrough_offset;
            let gap = metrics.strikethrough_size.max(1.) * 1.5;
            let strikes = match effect.map_or(Strike::None, |effect| effect.strike) {
                Strike::None => Vec::new(),
                Strike::Single => vec![strike(middle)],
                Strike::Double => vec![strike(middle - gap), strike(middle + gap)],
            };
            let background = effect.and_then(|effect| effect.background).map(|ink| {
                let rect = Rect {
                    x,
                    y: baseline - metrics.ascent,
                    width,
                    height: metrics.ascent + metrics.descent,
                };
                (rect, ink)
            });
            let synthesis = run.synthesis();
            let drawn = sources.get(first..drawn).unwrap_or_default();
            let start = drawn.iter().map(|range| range.start).min().unwrap_or(0);
            let end = drawn.iter().map(|range| range.end).max().unwrap_or(0);
            let within = |range: &Range<usize>| {
                let from = |at: usize| (at - start) as u32;
                (from(range.start), from(range.end))
            };
            let mut run = GlyphRun {
                embolden: synthesis.embolden(),
                slant: synthesis
                    .skew()
                    .map_or(0., |degrees| degrees.to_radians().tan()),
                color_glyphs: face.family.contains("Emoji"),
                scale: effect.and_then(|effect| effect.scale).unwrap_or(1.),
                effects: effect.map_or_else(GlyphEffects::default, |effect| effect.glyph),
                text_effect: effect.and_then(|effect| effect.text_effect.clone()),
                rect: Rect {
                    x,
                    y: baseline - metrics.ascent,
                    width,
                    height: metrics.ascent + metrics.descent,
                },
                font: font.clone(),
                variations: synthesis
                    .variation_settings()
                    .map(|(tag, value)| (tag.to_bytes(), value))
                    .collect(),
                text: text[start..end].into(),
                sources: drawn.iter().map(within).collect(),
                face,
                size,
                ink: style.brush.ink,
                glyphs: glyph_run
                    .positioned_glyphs()
                    .map(|glyph| (glyph.id, glyph.x, glyph.y - shift))
                    .collect(),
                upright: Vec::new(),
                strikes,
                markup: effect
                    .and_then(|effect| effect.markup.as_ref())
                    .map_or_else(Vec::new, |markup| markup.lines(x, width, baseline, size)),
                background,
            };
            if standing {
                let advances: Vec<f32> = glyph_run.glyphs().map(|glyph| glyph.advance).collect();
                let characters = upright::characters(drawn, text);
                upright::stand(&mut run, runs.len(), &characters, &advances, &mut missing);
            }
            runs.push(run);
        }
    }
    (runs, missing)
}

/// The bytes of the text that each glyph of `line` draws, in the order the
/// line's runs list their glyphs.
fn sources(line: &Line<'_, Paint>) -> Vec<Range<usize>> {
    let mut sources: Vec<Range<usize>> = Vec::new();
    for run in line.runs() {
        let first = sources.len();
        // The characters a ligature goes on over have no glyphs; right to
        // left they come before it.
        let mut end = None;
        for cluster in run.visual_clusters() {
            let range = cluster.text_range();
            if cluster.is_ligature_continuation() {
                if run.is_rtl() {
                    end = end.or(Some(range.end));
                } else if let Some(start) = sources[first..].last().map(|last| last.start) {
                    let of_it = sources[first..].iter_mut().rev();
                    for glyph in of_it.take_while(|glyph| glyph.start == start) {
                        glyph.end = range.end;
                    }
                }
                continue;
            }
            let range = range.start..end.take().unwrap_or(range.end);
            sources.extend(cluster.glyphs().map(|_| range.clone()));
        }
    }
    sources
}
