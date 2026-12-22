//! A paragraph's marker: set on its own, it decides where the first
//! line's text starts, then joins the paragraph's glyph runs on the first
//! line's baseline.

use parley::Layout;

use super::{
    TextEngine,
    runs::{self, GlyphRun, Paint},
    types::{Align, LineHeight, Marker, MarkerGap, ParagraphStyle, Span, TabDefault},
    underline::{self, SetUnderline},
    wrap::FirstLine,
};

/// Tolerance for a tab stop that sits exactly at the marker's end.
const STOP_SLACK: f32 = 0.01;

/// A marker set, before it is placed on the paragraph.
pub(super) struct SetMarker {
    /// Its glyph runs, from its own left edge and baseline 0.
    runs: Vec<GlyphRun>,
    /// The line under it, from the same place.
    underline: Option<SetUnderline>,
    width: f32,
    /// Its left edge in paragraph coordinates.
    pub(super) left: f32,
    /// Where the first line's text starts, in paragraph coordinates.
    pub(super) text_start: f32,
}

impl TextEngine {
    /// Sets `marker` where a first line indented `first_line` would start.
    pub(super) fn marker(&mut self, marker: &Marker, first_line: f32) -> SetMarker {
        let text: &str = &marker.text;
        let style = ParagraphStyle {
            base: marker.style.clone(),
            line_height: LineHeight::Metrics(1.),
            end: None,
            line_grid: None,
            width: f32::MAX,
            align: Align::Start,
            first_line: 0.,
            marker: None,
            tabs: None,
            cjk_spacing: super::CjkSpacing::default(),
            exclusions: Vec::new(),
            direction: Default::default(),
            upright: false,
        };
        let spans = [Span {
            text,
            style: marker.style.clone(),
        }];
        let layout = self.layout(
            text,
            &spans,
            &[0],
            &[],
            &style,
            FirstLine::default(),
            style.line_height,
        );
        let width = layout.full_width();
        let at = first_line + marker.offset;
        let left = match marker.align {
            Align::Center => at - width / 2.,
            Align::End => at - width,
            _ => at,
        };
        let end = left + width;
        let text_start = match &marker.gap {
            MarkerGap::Nothing => end,
            MarkerGap::Space => end + self.space_width(&style),
            MarkerGap::Tab { stops, default } => match next_stop(end, stops) {
                Some(stop) => stop,
                None => match *default {
                    TabDefault::Grid { interval, origin } => next_grid(end, interval, origin),
                    TabDefault::Space => end + self.space_width(&style),
                },
            },
        };
        let mut runs = runs::collect(&layout, &mut self.faces, &[], text);
        let baseline = first_baseline(&layout) + marker.style.effects.shift;
        for run in &mut runs {
            run.shift(0., -baseline);
        }
        let base = &marker.style;
        let underline = underline::set(&base.effects, base.shown_ink(), base.size, (0., width), 0.);
        SetMarker {
            runs,
            underline,
            width,
            left,
            text_start,
        }
    }

    /// The advance of a space set in `style`'s base style.
    fn space_width(&mut self, style: &ParagraphStyle) -> f32 {
        let spans = [Span {
            text: " ",
            style: style.base.clone(),
        }];
        self.layout(
            " ",
            &spans,
            &[0],
            &[],
            style,
            FirstLine::default(),
            style.line_height,
        )
        .full_width()
    }
}

impl SetMarker {
    /// Moves the marker onto the first line of `layout` and adds its runs
    /// and underline to the paragraph's. Returns where it starts and its
    /// width.
    pub(super) fn place_on(
        self,
        layout: &Layout<Paint>,
        runs: &mut Vec<GlyphRun>,
        underlines: &mut Vec<SetUnderline>,
    ) -> (f32, f32) {
        let baseline = first_baseline(layout);
        // A line beside something it keeps out of takes its marker along.
        let moved = layout.lines().next();
        let left = self.left + moved.map_or(0., |line| line.metrics().inline_min_coord);
        if let Some(mut underline) = self.underline {
            underline.shift(left, baseline);
            underlines.push(underline);
        }
        for mut run in self.runs {
            run.shift(left, baseline);
            runs.push(run);
        }
        (left, self.width)
    }
}

/// The baseline of `layout`'s first line.
pub(super) fn first_baseline(layout: &Layout<Paint>) -> f32 {
    layout
        .lines()
        .next()
        .map_or(0., |line| line.metrics().baseline)
}

/// The first of `stops` at or past `end`.
fn next_stop(end: f32, stops: &[f32]) -> Option<f32> {
    stops
        .iter()
        .copied()
        .filter(|&stop| stop >= end - STOP_SLACK)
        .min_by(f32::total_cmp)
}

/// The first multiple of `interval` from `origin` past `end`.
fn next_grid(end: f32, interval: f32, origin: f32) -> f32 {
    let interval = if interval > 0. { interval } else { 48. };
    origin
        + ((end - origin) / interval)
            .floor()
            .mul_add(interval, interval)
}

#[cfg(test)]
mod tests {
    use super::{next_grid, next_stop};

    #[test]
    fn a_tab_goes_to_the_first_stop_past_the_marker() {
        assert_eq!(next_stop(10., &[30., 5., 20.]), Some(20.));
        assert_eq!(next_stop(20., &[20.]), Some(20.));
        assert_eq!(next_stop(21., &[20.]), None);
        assert_eq!(next_grid(21., 48., 0.), 48.);
        assert_eq!(next_grid(50., 48., -24.), 72.);
    }
}
