//! Hit testing, caret and selection geometry, and caret movement within a
//! paragraph.

use std::ops::Range;

use parley::{Affinity, BoundingBox, Cursor, Layout, PositionedLayoutItem, Selection};

use super::{
    markup::LineBar,
    runs::{GlyphRun, Paint},
    types::{Caret, EmphasisMark, LineMove, ObjectBox, Paragraph, Rect},
    underline::SetUnderline,
};

/// How far the caret reaches above the baseline, in ems: enough for
/// ideographs and Latin ascenders. Binary fractions keep the box exact.
pub const CARET_ASCENT_EM: f32 = 15. / 16.;
/// How far the caret reaches below the baseline, in ems.
pub const CARET_DESCENT_EM: f32 = 1. / 4.;

impl Paragraph {
    /// The length of its text in UTF-16 units.
    pub fn len(&self) -> usize {
        self.offsets.len()
    }

    /// Whether its text is empty.
    pub fn is_empty(&self) -> bool {
        self.empty
    }

    /// The least width its text can be set in without breaking inside a
    /// word, and the width it takes when only its own breaks end lines,
    /// both with the first line's indent.
    pub fn content_widths(&self) -> (f32, f32) {
        if self.empty {
            return (0., 0.);
        }
        let widest = |layout: &Layout<Paint>| {
            let widths = layout.lines().map(|line| {
                let metrics = line.metrics();
                metrics.indent + metrics.advance - metrics.hanging_advance
            });
            widths.fold(0., f32::max)
        };
        let max = if self.layout.len() == 1 {
            widest(&self.layout)
        } else {
            let mut layout = self.layout.clone();
            layout.break_all_lines(None);
            widest(&layout)
        };
        let min = self.layout.calculate_content_widths().min;
        (min.clamp(0., max), max)
    }

    /// Its height in logical pixels, with the space its lines moved down
    /// over.
    pub fn height(&self) -> f32 {
        // The layout's own height is its lines' alone, one above another.
        let height = self.layout.height();
        if self.rows().count() < self.layout.len() {
            let bottoms = self.layout.lines().map(|l| l.metrics().block_max_coord);
            return bottoms.fold(0., f32::max);
        }
        match self.layout.lines().next_back() {
            Some(line) if line.metrics().block_max_coord > height + 1. => {
                line.metrics().block_max_coord
            }
            _ => height,
        }
    }

    /// The layout's lines of each line of the paragraph: more than one
    /// where something its text keeps out of on both sides stands in it.
    fn rows(&self) -> impl Iterator<Item = Range<usize>> + '_ {
        let mut next = 0;
        std::iter::from_fn(move || {
            let start = next;
            let top = self.layout.get(start)?.metrics().block_min_coord;
            next += 1;
            while let Some(line) = self.layout.get(next)
                && line.metrics().block_min_coord <= top
            {
                next += 1;
            }
            Some(start..next)
        })
    }

    /// The bottom of the lines `row` of the layout.
    fn row_bottom(&self, row: Range<usize>) -> f32 {
        row.filter_map(|line| self.layout.get(line))
            .map(|line| line.metrics().block_max_coord)
            .fold(0., f32::max)
    }

    /// The number of lines.
    pub fn line_count(&self) -> usize {
        self.rows().count()
    }

    /// The index of the line holding the character at `offset`, the last
    /// line for the end of the text.
    pub fn line_of(&self, offset: usize) -> usize {
        let byte = self.offsets.byte(offset);
        self.rows()
            .position(|row| {
                let last = self.layout.get(row.end - 1);
                last.is_some_and(|line| byte < line.text_range().end)
            })
            .unwrap_or(self.line_count().saturating_sub(1))
    }

    /// How far the line holding the character at `offset` and those before
    /// it moved down over regions they keep out of.
    pub fn moved_down(&self, offset: usize) -> f32 {
        let (mut end, mut moved) = (0., 0.);
        for row in self.rows().take(self.line_of(offset) + 1) {
            let top = self
                .layout
                .get(row.start)
                .map(|l| l.metrics().block_min_coord);
            // Less is a line's top rounded.
            let gap = top.unwrap_or(end) - end;
            moved += if gap > 1. { gap } else { 0. };
            end = self.row_bottom(row);
        }
        moved
    }

    /// The top and bottom of each line, its line height included. The lines
    /// tile the paragraph: parley rounds each line's top, so a line ends
    /// where the next begins, and the last where the paragraph does. The
    /// space a line moved down over, below something it keeps out of, is
    /// its own.
    pub fn line_extents(&self) -> impl Iterator<Item = (f32, f32)> + '_ {
        let height = self.height();
        let mut rows = self.rows().peekable();
        let mut top = 0.;
        std::iter::from_fn(move || {
            let end = self.row_bottom(rows.next()?);
            let next = rows.peek().and_then(|row| self.layout.get(row.start));
            let bottom = next.map_or(height, |next| {
                let start = next.metrics().block_min_coord;
                if start > end + 1. { end } else { start }
            });
            Some((std::mem::replace(&mut top, bottom), bottom))
        })
    }

    /// The room its marker takes on the first line.
    pub fn marker_rect(&self) -> Option<Rect> {
        let (x, width) = self.marker?;
        let (top, bottom) = self.line_extents().next()?;
        Some(Rect {
            x,
            y: top,
            width,
            height: bottom - top,
        })
    }

    /// Its glyphs, by run.
    pub fn runs(&self) -> &[GlyphRun] {
        &self.runs
    }

    /// The lines under its text.
    pub fn underlines(&self) -> &[SetUnderline] {
        &self.underlines
    }

    /// The emphasis marks over or under its characters.
    pub fn emphasis_marks(&self) -> &[EmphasisMark] {
        &self.marks
    }

    /// The bars beside its lines that mark text on them.
    pub fn bars(&self) -> &[LineBar] {
        &self.bars
    }

    /// The text each bar's owner marks.
    pub fn barred(&self) -> &[(Range<usize>, u64)] {
        &self.barred
    }

    /// Its inline objects and where they were set.
    pub fn objects(&self) -> &[ObjectBox] {
        &self.objects
    }

    /// The caret nearest to the point (`x`, `y`).
    pub fn hit(&self, x: f32, y: f32) -> Caret {
        self.caret_of(Cursor::from_point(&self.layout, x, y))
    }

    /// The caret's rectangle, `width` wide. Its height follows the font
    /// size of the text it stands against, not the line's height: from
    /// [`CARET_ASCENT_EM`] above the baseline to [`CARET_DESCENT_EM`] below,
    /// so that line spacing and font faces do not change it.
    pub fn caret_rect(&self, caret: Caret, width: f32) -> Rect {
        let cursor = self.cursor(caret);
        let bounds = rect(cursor.geometry(&self.layout, width));
        let middle = bounds.y + bounds.height / 2.;
        let on_line = |cluster: &parley::Cluster<'_, Paint>| {
            let metrics = cluster.line().metrics();
            (metrics.block_min_coord..metrics.block_max_coord).contains(&middle)
        };
        // The text before the caret sets its size, unless the caret starts
        // a line: then the text after it does.
        let [before, after] = cursor.logical_clusters(&self.layout);
        let cluster = before
            .filter(|cluster| on_line(cluster) && !cluster.is_hard_line_break())
            .or(after.filter(on_line));
        let Some(cluster) = cluster else {
            return bounds;
        };
        let size = cluster.run().font_size();
        let baseline = cluster.line().metrics().baseline;
        Rect {
            y: baseline - size * CARET_ASCENT_EM,
            height: size * (CARET_ASCENT_EM + CARET_DESCENT_EM),
            ..bounds
        }
    }

    /// Where a glyph at `caret` starts on its baseline, and the size of the
    /// text there.
    pub fn pen(&self, caret: Caret) -> (f32, f32, f32) {
        let rect = self.caret_rect(caret, 0.);
        let size = rect.height / (CARET_ASCENT_EM + CARET_DESCENT_EM);
        (rect.x, rect.y + size * CARET_ASCENT_EM, size)
    }

    /// A `width`-wide mark at `caret` as tall as its line, as the line's
    /// selection is: what shows a selection running on past a paragraph's
    /// end.
    pub fn line_mark_rect(&self, caret: Caret, width: f32) -> Rect {
        let rect = self.caret_rect(caret, width);
        let middle = rect.y + rect.height / 2.;
        // The line box parley's selection geometry covers.
        let boxes = || {
            self.layout.lines().map(|line| {
                let metrics = line.metrics();
                (metrics.block_min_coord, metrics.block_max_coord)
            })
        };
        let line = boxes()
            .find(|&(top, bottom)| (top..bottom).contains(&middle))
            .or_else(|| boxes().next_back());
        match line {
            Some((top, bottom)) => Rect {
                y: top,
                height: bottom - top,
                ..rect
            },
            None => rect,
        }
    }

    /// The rectangles covering `range`, one per line it touches.
    pub fn selection_rects(&self, range: Range<usize>) -> Vec<Rect> {
        let selection = Selection::new(
            self.cursor(Caret::new(range.start)),
            self.cursor(Caret {
                offset: range.end,
                affinity: Affinity::Upstream,
            }),
        );
        selection
            .geometry(&self.layout)
            .into_iter()
            .map(|(bounds, _)| rect(bounds))
            .collect()
    }

    /// Underlines for `range`, one per line, where the line's font draws
    /// its underline: what marks the text an input method is composing.
    pub fn underline_rects(&self, range: Range<usize>) -> Vec<Rect> {
        self.selection_rects(range)
            .into_iter()
            .map(|rect| {
                let row = self.rows().nth(self.line_at(rect.y + rect.height / 2.));
                let line = row.and_then(|row| self.layout.get(row.start));
                let (y, thickness) = line
                    .and_then(|line| {
                        line.items().find_map(|item| match item {
                            PositionedLayoutItem::GlyphRun(run) => {
                                let metrics = run.run().font_metrics();
                                Some((
                                    run.baseline() - metrics.underline_offset,
                                    metrics.underline_size,
                                ))
                            }
                            PositionedLayoutItem::InlineBox(_) => None,
                        })
                    })
                    .unwrap_or((rect.y + rect.height - 2., 1.));
                Rect {
                    y,
                    height: thickness.max(1.),
                    ..rect
                }
            })
            .collect()
    }

    /// The caret one character to the right on screen, `None` at the end.
    pub fn next_visual(&self, caret: Caret) -> Option<Caret> {
        self.moved(caret, self.cursor(caret).next_visual(&self.layout))
    }

    /// The caret one character to the left on screen, `None` at the start.
    pub fn previous_visual(&self, caret: Caret) -> Option<Caret> {
        self.moved(caret, self.cursor(caret).previous_visual(&self.layout))
    }

    /// The caret after the end of this or the next word, `None` at the end.
    pub fn next_word(&self, caret: Caret) -> Option<Caret> {
        self.moved(caret, self.cursor(caret).next_logical_word(&self.layout))
    }

    /// The caret at the start of this or the previous word, `None` at the
    /// start.
    pub fn previous_word(&self, caret: Caret) -> Option<Caret> {
        self.moved(
            caret,
            self.cursor(caret).previous_logical_word(&self.layout),
        )
    }

    /// The start of the caret's line.
    pub fn line_start(&self, caret: Caret) -> Caret {
        let selection: Selection = self.cursor(caret).into();
        self.caret_of(selection.line_start(&self.layout, false).focus())
    }

    /// The end of the caret's line.
    pub fn line_end(&self, caret: Caret) -> Caret {
        let selection: Selection = self.cursor(caret).into();
        self.caret_of(selection.line_end(&self.layout, false).focus())
    }

    /// The caret `delta` lines (±1) away at `goal_x`, or the caret's own
    /// x when no goal is kept; [`LineMove::Out`] when that leaves the
    /// paragraph.
    pub fn move_line(&self, caret: Caret, delta: isize, goal_x: Option<f32>) -> LineMove {
        let here = self.caret_rect(caret, 0.);
        let goal_x = goal_x.unwrap_or(here.x);
        let line = self.line_at(here.y + here.height / 2.);
        let target = line as isize + delta;
        if target < 0 || target >= self.line_count() as isize {
            return LineMove::Out { goal_x };
        }
        LineMove::Moved(self.caret_on_line(target as usize, goal_x))
    }

    /// The caret at `x` on the first line, or on the last when `last`.
    pub fn enter_line(&self, last: bool, x: f32) -> Caret {
        let line = if last { self.line_count() - 1 } else { 0 };
        self.caret_on_line(line, x)
    }

    /// The word under the point (`x`, `y`).
    pub fn word_at(&self, x: f32, y: f32) -> Range<usize> {
        let range = Selection::word_from_point(&self.layout, x, y).text_range();
        self.utf16(range.start)..self.utf16(range.end)
    }

    fn caret_on_line(&self, line: usize, x: f32) -> Caret {
        let row = self.rows().nth(line).expect("line in range");
        let metrics = *self.layout.get(row.start).expect("a line").metrics();
        let y = (metrics.block_min_coord + metrics.block_max_coord) / 2.;
        self.caret_of(Cursor::from_point(&self.layout, x, y))
    }

    /// The index of the line at height `y`, the nearest when outside.
    fn line_at(&self, y: f32) -> usize {
        self.rows()
            .position(|row| y < self.row_bottom(row))
            .unwrap_or(self.line_count().saturating_sub(1))
    }

    fn cursor(&self, caret: Caret) -> Cursor {
        Cursor::from_byte_index(
            &self.layout,
            self.offsets.byte(caret.offset),
            caret.affinity,
        )
    }

    fn caret_of(&self, cursor: Cursor) -> Caret {
        Caret {
            offset: self.utf16(cursor.index()),
            affinity: cursor.affinity(),
        }
    }

    fn utf16(&self, byte: usize) -> usize {
        if self.empty {
            0
        } else {
            self.offsets.utf16(byte)
        }
    }

    /// `to`, unless it did not move from `from`.
    fn moved(&self, from: Caret, to: Cursor) -> Option<Caret> {
        let to = self.caret_of(to);
        (to.offset != from.offset).then_some(to)
    }
}

fn rect(bounds: BoundingBox) -> Rect {
    Rect {
        x: bounds.x0 as f32,
        y: bounds.y0 as f32,
        width: (bounds.x1 - bounds.x0) as f32,
        height: (bounds.y1 - bounds.y0) as f32,
    }
}
