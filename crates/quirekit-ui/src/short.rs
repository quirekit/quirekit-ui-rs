//! Text that ends in an ellipsis where it has no more room.

use std::{ops::Range, rc::Rc};

use gpui_kit::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, HighlightStyle,
    InspectorElementId, InteractiveText, IntoElement, LayoutId, Pixels, SharedString, Size, Style,
    StyledText, TextRun, TextStyle, WhiteSpace, Window, WrappedLine, div, prelude::*, size,
};

type Open = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Text in one line, or in as many as `line_clamp` lets it have, that is cut
/// where it is too wide as it is drawn. The framework adds up characters
/// measured alone to find where to cut, and CJK punctuation alone is half as
/// wide as after a character, so what it leaves does not fit.
pub(crate) struct ShortText {
    text: SharedString,
    marks: Vec<(Range<usize>, HighlightStyle)>,
    links: Option<(Vec<Range<usize>>, Open)>,
}

pub(crate) fn short(text: impl Into<SharedString>) -> ShortText {
    ShortText {
        text: text.into(),
        marks: Vec::new(),
        links: None,
    }
}

impl ShortText {
    /// How parts of it look, in order.
    pub(crate) fn marks(
        mut self,
        marks: impl IntoIterator<Item = (Range<usize>, HighlightStyle)>,
    ) -> Self {
        self.marks = marks.into_iter().collect();
        self
    }

    /// What can be pressed in it, and what that does with its place there.
    pub(crate) fn links(
        mut self,
        links: Vec<Range<usize>>,
        open: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.links = Some((links, Rc::new(open)));
        self
    }

    fn fit(&self, style: &TextStyle, window: &Window) -> Fit {
        Fit {
            text: self.text.clone(),
            runs: runs(&self.text, style, &self.marks),
            font_size: style.font_size.to_pixels(window.rem_size()),
            wraps: style.white_space == WhiteSpace::Normal,
            most: match style.white_space {
                WhiteSpace::Normal => style.line_clamp,
                WhiteSpace::Nowrap => Some(1),
            },
        }
    }
}

fn runs(text: &str, style: &TextStyle, marks: &[(Range<usize>, HighlightStyle)]) -> Vec<TextRun> {
    let (mut runs, mut from) = (Vec::new(), 0);
    for (range, mark) in marks {
        runs.push(style.to_run(range.start - from));
        runs.push(style.clone().highlight(*mark).to_run(range.len()));
        from = range.end;
    }
    runs.push(style.to_run(text.len() - from));
    runs
}

/// The runs of the first `end` bytes with the ellipsis after them.
fn cut_runs(runs: &[TextRun], end: usize) -> Vec<TextRun> {
    let mut left = end;
    let mut cut = Vec::with_capacity(runs.len());
    for run in runs {
        let len = run.len.min(left);
        left -= len;
        cut.push(TextRun { len, ..run.clone() });
        if left == 0 {
            break;
        }
    }
    if let Some(last) = cut.last_mut() {
        last.len += ELLIPSIS.len();
    }
    cut
}

const ELLIPSIS: &str = "…";

/// The text with what its size depends on.
struct Fit {
    text: SharedString,
    runs: Vec<TextRun>,
    font_size: Pixels,
    wraps: bool,
    most: Option<usize>,
}

impl Fit {
    fn shape(
        &self,
        text: &SharedString,
        runs: &[TextRun],
        width: Option<Pixels>,
        window: &Window,
    ) -> Vec<WrappedLine> {
        let width = width.filter(|_| self.wraps);
        let lines =
            window
                .text_system()
                .shape_text(text.clone(), self.font_size, runs, width, None);
        lines.map(|lines| lines.into_vec()).unwrap_or_default()
    }

    /// Whether `lines` have room in `width`.
    fn holds(&self, lines: &[WrappedLine], width: Pixels) -> bool {
        let rows: usize = lines
            .iter()
            .map(|line| line.wrap_boundaries().len() + 1)
            .sum();
        self.most.is_none_or(|most| rows <= most)
            && (self.wraps || lines.iter().all(|line| line.width() <= width))
    }

    /// The text as it is shown in `width`, when that is less than all of it.
    fn cut(&self, width: Pixels, window: &Window) -> Option<SharedString> {
        let lines = self.shape(&self.text, &self.runs, Some(width), window);
        if self.holds(&lines, width) {
            return None;
        }
        // The last line there is room for, from where it starts.
        let (mut from, mut above) = (0, self.most? - 1);
        let mut end = self.text.len();
        for line in &lines {
            let shaped = &line.unwrapped_layout;
            let rows = line.wrap_boundaries().len();
            if above > rows {
                above -= rows + 1;
                from += line.len() + 1;
                continue;
            }
            let start = above.checked_sub(1).map_or(Pixels::ZERO, |above| {
                let at = line.wrap_boundaries()[above];
                shaped.runs[at.run_ix].glyphs[at.glyph_ix].position.x
            });
            let most = shaped.index_for_x(start + width).unwrap_or(line.len());
            end = from + most;
            break;
        }
        while end > 0 {
            let kept = trimmed(&self.text[..end]);
            let text = SharedString::from(format!("{kept}{ELLIPSIS}"));
            let runs = cut_runs(&self.runs, kept.len());
            if self.holds(&self.shape(&text, &runs, Some(width), window), width) {
                return Some(text);
            }
            end = kept.char_indices().next_back().map_or(0, |(at, _)| at);
        }
        Some(ELLIPSIS.into())
    }
}

fn trimmed(text: &str) -> &str {
    text.trim_end_matches(|one: char| one.is_whitespace() || one.is_ascii_punctuation())
}

impl Element for ShortText {
    type RequestLayoutState = ();
    type PrepaintState = AnyElement;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, ()) {
        let style = window.text_style();
        let fit = self.fit(&style, window);
        let line_height = style
            .line_height
            .to_pixels(style.font_size, window.rem_size());
        let measure = move |known: Size<Option<Pixels>>,
                            room: Size<AvailableSpace>,
                            window: &mut Window,
                            _: &mut App| {
            let width = known.width.or(match room.width {
                AvailableSpace::Definite(width) => Some(width),
                _ => None,
            });
            let cut = width.and_then(|width| fit.cut(width, window));
            if let (Some(_), Some(width), Some(most)) = (cut, width, fit.most) {
                return size(width, line_height * most);
            }
            let lines = fit.shape(&fit.text, &fit.runs, width, window);
            let mut all = Size::<Pixels>::default();
            for line in &lines {
                let line = line.size(line_height);
                all.width = all.width.max(line.width).ceil();
                all.height += line.height;
            }
            all
        };
        (
            window.request_measured_layout(Style::default(), measure),
            (),
        )
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let width = bounds.size.width;
        let style = window.text_style();
        let cut = self.fit(&style, window).cut(width, window);
        let end = cut
            .as_ref()
            .map_or(self.text.len(), |cut| cut.len() - ELLIPSIS.len());
        let text = cut.unwrap_or_else(|| self.text.clone());
        let within = |range: &Range<usize>| range.start.min(end)..range.end.min(end);
        let marks = self
            .marks
            .iter()
            .map(|(range, mark)| (within(range), *mark));
        let marks = marks.filter(|(range, _)| !range.is_empty());
        let shown = StyledText::new(text).with_highlights(marks.collect::<Vec<_>>());
        let shown = match &self.links {
            Some((links, open)) => {
                let open = open.clone();
                InteractiveText::new("text", shown)
                    .on_click(links.iter().map(within).collect(), move |at, window, cx| {
                        open(at, window, cx);
                    })
                    .into_any_element()
            }
            None => shown.into_any_element(),
        };
        let mut shown = div()
            .w(width)
            // One more than there are, which leaves nothing to cut.
            .when_some(style.line_clamp, |s, most| s.line_clamp(most + 1))
            .child(shown)
            .into_any_element();
        let room = size(width, bounds.size.height).map(AvailableSpace::Definite);
        shown.prepaint_as_root(bounds.origin, room, window, cx);
        shown
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        shown: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        shown.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{TestAppContext, px};

    /// What is shown of `text` in `most` lines of `width`, and whether it fits.
    fn shown(text: &str, most: usize, width: f32, cx: &mut TestAppContext) -> (String, bool) {
        let cx = cx.add_empty_window();
        cx.update(|window, _| {
            let mut style = window.text_style();
            match most {
                1 => style.white_space = WhiteSpace::Nowrap,
                _ => style.line_clamp = Some(most),
            }
            let fit = short(text.to_owned()).fit(&style, window);
            let text = fit.cut(px(width), window).unwrap_or(fit.text.clone());
            let runs = runs(&text, &style, &[]);
            let lines = fit.shape(&text, &runs, Some(px(width)), window);
            (text.to_string(), fit.holds(&lines, px(width)))
        })
    }

    #[gpui_kit::test]
    fn what_is_left_fits_with_the_ellipsis(cx: &mut TestAppContext) {
        let long =
            "第1段：甲，乙，丙，丁。再来一句，也有标点；\n还有一行 and some words, too. ".repeat(4);
        for most in 1..4 {
            for width in [20., 90., 133., 260.] {
                let (text, fits) = shown(&long, most, width, cx);
                assert!(fits && text.ends_with(ELLIPSIS), "{most} {width} {text}");
                let kept = text.trim_end_matches(ELLIPSIS);
                assert!(long.starts_with(kept), "{text}");
                // With the next two characters and what was trimmed it does not.
                let more = kept.chars().count() + 4;
                let more: String = long.chars().take(more).collect();
                assert!(
                    shown(&more, most, width, cx).0 != more,
                    "{most} {width} {text}"
                );
            }
        }
        assert_eq!(shown("短", 1, 200., cx), ("短".into(), true));
    }
}
