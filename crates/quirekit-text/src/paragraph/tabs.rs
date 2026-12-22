//! Tabs: each is an inline box whose width takes the text after it to the
//! next tab stop. A tab's width depends on where it lands on its line,
//! and so on the tabs before it, so they are placed one by one, left to
//! right, breaking the lines again after each.

use parley::{Cluster, Layout, PositionedLayoutItem};

use super::{
    TextEngine,
    runs::{self, GlyphRun, Paint},
    transform::{BoxKind, Boxed},
    types::{Align, LineHeight, ParagraphStyle, Span, SpanStyle, TabAlign, TabStop, Tabs},
    wrap::FirstLine,
};

/// How far past the tab's start a stop must be to count, so that a tab
/// right on a stop goes on to the next one.
const STOP_SLACK: f32 = 0.01;

/// Room left at a line's end, so that rounding does not break text that
/// just fits.
const FIT_SLACK: f32 = 0.01;

/// Where a tab ended up: its line and the space it takes.
pub(super) struct PlacedTab {
    /// Its line's baseline.
    baseline: f32,
    /// Left edge of its space.
    x: f32,
    /// Width of its space.
    width: f32,
    /// The character drawn across the space, if any.
    leader: Option<char>,
}

/// Sizes the tab boxes among `boxes` of `layout`, set from `text`, by
/// `tabs`, breaking the lines by `style` after each, the first from
/// `first_line`.
pub(super) fn place(
    layout: &mut Layout<Paint>,
    text: &str,
    boxes: &[Boxed],
    tabs: &Tabs,
    style: &ParagraphStyle,
    first_line: FirstLine,
) -> Vec<PlacedTab> {
    let width = style.width;
    let is_tab = |id: u64| {
        boxes
            .get(id as usize)
            .is_some_and(|boxed| matches!(boxed.kind, BoxKind::Tab(_)))
    };
    let mut placed = Vec::new();
    for (index, boxed) in boxes.iter().enumerate() {
        if !is_tab(index as u64) {
            continue;
        }
        let byte = boxed.byte;
        let Some(found) = find_box(layout, index, &is_tab) else {
            continue;
        };
        let stop = next_stop(found.x, tabs);
        // The text the stop aligns: up to the next tab on the line, or the
        // line's end; for a decimal stop, up to its decimal point.
        let segment_end = found.next_box.unwrap_or(found.line_end);
        let aligned_end = match stop.align {
            TabAlign::Decimal => decimal_point(layout, text, byte, segment_end),
            _ => segment_end,
        };
        let segment = (aligned_end - found.x).max(0.);
        // A stop past the line's end stands there, so that the text it
        // aligns, as the page number of a contents line, stays on the line.
        let room = stop.position.min(width - FIT_SLACK) - found.x;
        let space = match stop.align {
            TabAlign::Start => room,
            TabAlign::Center => room - segment / 2.,
            TabAlign::End | TabAlign::Decimal => room - segment,
        }
        .max(0.);
        layout.edit_inline_box(index, |inline| inline.width = space);
        super::wrap::break_lines(layout, width, first_line, &style.exclusions);
        placed.push(PlacedTab {
            baseline: found.baseline,
            x: found.x,
            width: space,
            leader: stop.leader,
        });
    }
    placed
}

/// Where tab box `index` sits before it is sized.
struct FoundBox {
    x: f32,
    baseline: f32,
    /// The left edge of the next tab box on the same line.
    next_box: Option<f32>,
    /// The right edge of the line's content.
    line_end: f32,
}

/// Finds tab box `index` among the lines of `layout`; `is_tab` tells
/// which other boxes are tabs.
fn find_box(
    layout: &Layout<Paint>,
    index: usize,
    is_tab: &dyn Fn(u64) -> bool,
) -> Option<FoundBox> {
    let id = index as u64;
    for line in layout.lines() {
        let mut found: Option<FoundBox> = None;
        let mut line_end: f32 = 0.;
        for item in line.items() {
            match item {
                PositionedLayoutItem::InlineBox(inline) => {
                    line_end = line_end.max(inline.x + inline.width);
                    if inline.id == id {
                        found = Some(FoundBox {
                            x: inline.x,
                            baseline: line.metrics().baseline,
                            next_box: None,
                            line_end: 0.,
                        });
                    } else if inline.id > id
                        && is_tab(inline.id)
                        && let Some(found) = &mut found
                        && found.next_box.is_none()
                    {
                        found.next_box = Some(inline.x);
                    }
                }
                PositionedLayoutItem::GlyphRun(run) => {
                    line_end = line_end.max(run.offset() + run.advance());
                }
            }
        }
        if let Some(mut found) = found {
            found.line_end = line_end;
            return Some(found);
        }
    }
    None
}

/// The first stop past `x`, else the next default stop.
fn next_stop(x: f32, tabs: &Tabs) -> TabStop {
    let explicit = tabs
        .stops
        .iter()
        .filter(|stop| stop.position > x + STOP_SLACK)
        .min_by(|a, b| a.position.total_cmp(&b.position));
    if let Some(stop) = explicit {
        return stop.clone();
    }
    let interval = if tabs.interval > 0. {
        tabs.interval
    } else {
        48.
    };
    let steps = ((x + STOP_SLACK - tabs.origin) / interval).floor() + 1.;
    TabStop {
        position: tabs.origin + steps * interval,
        align: TabAlign::Start,
        leader: None,
    }
}

/// Where the first decimal point after the tab at byte `tab` starts, or
/// `end` when the text up to `end` has none.
fn decimal_point(layout: &Layout<Paint>, text: &str, tab: usize, end: f32) -> f32 {
    let after = tab + super::transform::BOX.len_utf8();
    let rest = &text[after.min(text.len())..];
    let stop = rest
        .find(['\t', super::transform::BOX])
        .unwrap_or(rest.len());
    let Some(point) = rest[..stop].find(['.', ',']) else {
        return end;
    };
    Cluster::from_byte_index(layout, after + point)
        .and_then(|cluster| cluster.visual_offset())
        .map_or(end, |x| x.min(end))
}

impl TextEngine {
    /// Glyph runs repeating each placed tab's leader across its space,
    /// set in `style`, ending at the space's right edge as Word sets them.
    pub(super) fn leaders(&mut self, placed: &[PlacedTab], style: &SpanStyle) -> Vec<GlyphRun> {
        let mut runs = Vec::new();
        for tab in placed {
            let Some(leader) = tab.leader else { continue };
            let one = leader.to_string();
            let advance = self.set_line(&one, style).full_width();
            if advance <= 0. {
                continue;
            }
            let count = (tab.width / advance).floor() as usize;
            if count == 0 {
                continue;
            }
            let line = one.repeat(count);
            let layout = self.set_line(&line, style);
            let left = tab.x + tab.width - advance * count as f32;
            let baseline = layout.lines().next().map_or(0., |l| l.metrics().baseline);
            for mut run in runs::collect(&layout, &mut self.faces, &[], &line) {
                run.shift(left, tab.baseline - baseline);
                runs.push(run);
            }
        }
        runs
    }

    /// `text` set on one unbroken line in `style`.
    pub(super) fn set_line(&mut self, text: &str, style: &SpanStyle) -> Layout<Paint> {
        let spans = [Span {
            text,
            style: style.clone(),
        }];
        self.set_spans(&spans, style, &[0])
    }

    /// `spans`, whose effects `effects` numbers, set on one unbroken line of
    /// base style `base`.
    pub(super) fn set_spans(
        &mut self,
        spans: &[Span<'_>],
        base: &SpanStyle,
        effects: &[u32],
    ) -> Layout<Paint> {
        let text: String = spans.iter().map(|span| span.text).collect();
        let paragraph = ParagraphStyle {
            base: base.clone(),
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
            direction: super::Direction::Auto,
            upright: false,
        };
        self.layout(
            &text,
            spans,
            effects,
            &[],
            &paragraph,
            FirstLine::default(),
            paragraph.line_height,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{TabAlign, TabStop, Tabs, next_stop};

    #[test]
    fn a_tab_goes_to_the_next_stop_or_the_default_grid() {
        let tabs = Tabs {
            stops: vec![TabStop {
                position: 100.,
                align: TabAlign::End,
                leader: Some('.'),
            }],
            interval: 48.,
            origin: -24.,
        };
        assert_eq!(next_stop(10., &tabs).position, 100.);
        assert_eq!(next_stop(100., &tabs).position, 120.);
        assert_eq!(next_stop(130., &tabs).position, 168.);
    }
}
