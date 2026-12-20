//! What changed between two versions of a text.
mod parse;
mod window;

use crate::{Choice, Colors, ControlSize, Controls, IconName, Tone, theme::mix};
use gpui_kit::{
    AnyElement, App, Div, ElementId, ListHorizontalSizingBehavior, ListSizingBehavior, Role,
    SharedString, TestSupportExt, UniformListScrollHandle, Window,
    component::{
        ActiveTheme, Icon, Sizable,
        scroll::{ScrollableElement, ScrollbarAxis},
    },
    div,
    prelude::*,
    px, uniform_list,
};
use parse::{Hunk, Kind, Line, Part, Patch, parse};
use std::{collections::HashSet, rc::Rc};
use window::window;

/// All rows are equally high, so that only those in view are built.
const ROW: f32 = 24.;

/// A unified diff to read, by change or as its source.
#[derive(IntoElement)]
pub struct DiffViewer {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    patch: SharedString,
    height: f32,
    lines: usize,
}

/// A row of the list. `At` is the place of a part, then of a line in it.
#[derive(Clone, Copy)]
enum Row {
    Meta(usize),
    Head(usize),
    Line(usize, usize),
    /// Lines left out before or after those that show.
    Hidden(usize, End, usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
    Before,
    After,
}

struct Reading {
    source: SharedString,
    patch: Option<Rc<Patch>>,
    /// The hunks that show only their heading.
    closed: HashSet<usize>,
    /// The hunks that show every line.
    whole: HashSet<usize>,
    /// The most lines of a hunk that show at first.
    limit: usize,
    raw: bool,
    rows: Rc<Vec<Row>>,
    scroll: UniformListScrollHandle,
}

impl Reading {
    fn new(source: SharedString, limit: usize) -> Self {
        let mut reading = Self {
            patch: parse(&source).map(Rc::new),
            source,
            closed: HashSet::new(),
            whole: HashSet::new(),
            limit,
            raw: false,
            rows: Rc::default(),
            scroll: UniformListScrollHandle::new(),
        };
        reading.lay_out();
        reading
    }

    fn lay_out(&mut self) {
        let mut rows = Vec::new();
        for (at, part) in self
            .patch
            .iter()
            .flat_map(|patch| patch.parts.iter().enumerate())
        {
            match part {
                Part::Meta(_) => rows.push(Row::Meta(at)),
                Part::Hunk(hunk) => {
                    rows.push(Row::Head(at));
                    if !self.closed.contains(&at) {
                        let shown = match self.whole.contains(&at) {
                            true => 0..hunk.lines.len(),
                            false => window(&hunk.lines, self.limit),
                        };
                        let after = hunk.lines.len() - shown.end;
                        if shown.start > 0 {
                            rows.push(Row::Hidden(at, End::Before, shown.start));
                        }
                        rows.extend(shown.map(|line| Row::Line(at, line)));
                        if after > 0 {
                            rows.push(Row::Hidden(at, End::After, after));
                        }
                    }
                }
            }
        }
        self.rows = Rc::new(rows);
    }

    fn toggle(&mut self, at: usize) {
        if !self.closed.remove(&at) {
            self.closed.insert(at);
        }
        self.lay_out();
    }
}

impl Controls {
    /// Text that is not a whole unified diff is shown as it is.
    pub fn diff_viewer(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        patch: impl Into<SharedString>,
    ) -> DiffViewer {
        DiffViewer {
            ui: self,
            id: id.into(),
            label: label.into(),
            patch: patch.into(),
            height: 480.,
            lines: 120,
        }
    }
}

impl DiffViewer {
    setters! {
        /// Tallest list in logical pixels.
        value height: f32;
        /// Lines of a change that show until the rest is asked for.
        value lines: usize;
    }
}

impl RenderOnce for DiffViewer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        let state = window.use_keyed_state((self.id.clone(), "reading"), cx, |_, _| {
            Reading::new(self.patch.clone(), self.lines)
        });
        let known = state.read(cx);
        if known.source != self.patch || known.limit != self.lines {
            let next = Reading::new(self.patch.clone(), self.lines);
            state.update(cx, |state, _| *state = next);
        }
        let now = state.read(cx);
        let (patch, raw, scroll) = (now.patch.clone(), now.raw, now.scroll.clone());
        let rows = now.rows.clone();
        let closed = now.closed.clone();
        let views = [
            Choice::new("diff", false, crate::locale().diff.diff),
            Choice::new("source", true, crate::locale().diff.source),
        ];
        let small = ui.sized(ControlSize::Xs);
        let switched = state.clone();
        let bar = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .min_h(px(40.))
            .pl(px(12.))
            .pr(px(8.))
            .child(match &patch {
                // A group starts at the top of a row on its own.
                Some(_) => div()
                    .flex()
                    .child(small.segmented(
                        "view",
                        crate::locale().said(&self.label, crate::locale().diff.view),
                        views,
                        &raw,
                        {
                            move |&raw, _, cx| {
                                switched.update(cx, |state, cx| {
                                    state.raw = raw;
                                    cx.notify();
                                });
                            }
                        },
                    ))
                    .into_any_element(),
                None => ui.note(crate::locale().diff.broken).into_any_element(),
            })
            .child(div().flex_1())
            .children(
                patch
                    .as_ref()
                    .map(|patch| ui.note(count(patch.added, patch.removed))),
            )
            .child(ui.copy_button("copy", crate::locale().diff.copy, self.patch.clone()));
        let font = cx.theme().font_family.clone();
        let mono = cx.theme().mono_font_family.clone();
        let list = match patch.filter(|_| !raw) {
            Some(patch) => {
                let widest = widest(&rows, |row| match row {
                    Row::Meta(at) | Row::Head(at) => match &patch.parts[at] {
                        Part::Meta(text) => text.len(),
                        Part::Hunk(hunk) => hunk.header.len(),
                    },
                    Row::Line(at, line) => match &patch.parts[at] {
                        Part::Hunk(hunk) => hunk.lines[line].text.len() + 12,
                        Part::Meta(_) => 0,
                    },
                    Row::Hidden(..) => 0,
                });
                let digits = patch.last.to_string().len();
                uniform_list("lines", rows.len(), move |range, _, _| {
                    range
                        .map(|at| match rows[at] {
                            Row::Meta(part) => meta(colors, &patch.parts[part]),
                            Row::Head(part) => {
                                let Part::Hunk(hunk) = &patch.parts[part] else {
                                    return div().into_any_element();
                                };
                                let (state, open) = (state.clone(), !closed.contains(&part));
                                head(ui, part, hunk, open, font.clone())
                                    .on_click(move |_, _, cx| {
                                        state.update(cx, |state, cx| {
                                            state.toggle(part);
                                            cx.notify();
                                        });
                                    })
                                    .into_any_element()
                            }
                            Row::Line(part, line) => {
                                let Part::Hunk(hunk) = &patch.parts[part] else {
                                    return div().into_any_element();
                                };
                                draw(colors, &hunk.lines[line], digits)
                            }
                            Row::Hidden(part, end, count) => {
                                let state = state.clone();
                                hidden(ui, part, end, count)
                                    .on_click(move |_, _, cx| {
                                        state.update(cx, |state, cx| {
                                            state.whole.insert(part);
                                            state.lay_out();
                                            cx.notify();
                                        });
                                    })
                                    .into_any_element()
                            }
                        })
                        .collect::<Vec<_>>()
                })
                .with_width_from_item(widest)
            }
            None => {
                let lines: Rc<Vec<SharedString>> = Rc::new(
                    self.patch
                        .lines()
                        .map(|line| line.to_owned().into())
                        .collect(),
                );
                let widest = widest(&lines, |line: SharedString| line.len());
                uniform_list("lines", lines.len(), move |range, _, _| {
                    range
                        .map(|at| {
                            row()
                                .px(px(12.))
                                .child(lines[at].clone())
                                .into_any_element()
                        })
                        .collect::<Vec<_>>()
                })
                .with_width_from_item(widest)
            }
        };
        div()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(self.label)
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .rounded(px(6.))
            .border_1()
            .border_color(colors.rule())
            .bg(colors.choice.page)
            .text_color(colors.text)
            .overflow_hidden()
            .child(bar)
            .child(
                div()
                    .relative()
                    .border_t_1()
                    .border_color(colors.rule())
                    .font_family(mono)
                    .text_size(px(13.))
                    .line_height(px(22.))
                    .child(
                        list.with_sizing_behavior(ListSizingBehavior::Infer)
                            .with_horizontal_sizing_behavior(
                                ListHorizontalSizingBehavior::Unconstrained,
                            )
                            .track_scroll(&scroll)
                            .w_full()
                            .max_h(px(self.height)),
                    )
                    .scrollbar(&scroll, ScrollbarAxis::Both),
            )
    }
}

/// The row with the most text. Its width decides how far the list scrolls sideways.
fn widest<T: Clone>(rows: &[T], length: impl Fn(T) -> usize) -> Option<usize> {
    (0..rows.len()).max_by_key(|&at| length(rows[at].clone()))
}

fn count(added: usize, removed: usize) -> String {
    format!("+{added} −{removed}")
}

fn row() -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .min_w_full()
        .h(px(ROW))
        .whitespace_nowrap()
}

fn meta(colors: Colors, part: &Part) -> AnyElement {
    let Part::Meta(text) = part else {
        return div().into_any_element();
    };
    row()
        .px(px(12.))
        .text_color(colors.aside())
        .child(text.clone())
        .into_any_element()
}

fn head(
    ui: Controls,
    at: usize,
    hunk: &Hunk,
    open: bool,
    font: SharedString,
) -> impl StatefulInteractiveElement + IntoElement + use<> {
    let colors = ui.colors;
    row()
        .id(("hunk", at))
        .test_support()
        .role(Role::Button)
        .aria_label(crate::locale().said(&hunk.header, &count(hunk.added, hunk.removed)))
        .aria_expanded(open)
        .tab_index(0)
        .gap(px(8.))
        .px(px(12.))
        .border_t_1()
        .border_color(colors.rule())
        .text_color(colors.menu_ink())
        .cursor_pointer()
        .hover(|s| s.text_color(colors.accent))
        .focus_visible(|s| s.shadow(colors.inner_ring()))
        .child(
            Icon::new(match open {
                true => IconName::ChevronDown,
                false => IconName::ChevronRight,
            })
            .with_size(px(14.)),
        )
        .child(hunk.header.clone())
        .child(div().flex_1())
        .child(ui.note(count(hunk.added, hunk.removed)).font_family(font))
}

/// Asks for the lines that are left out.
fn hidden(
    ui: Controls,
    at: usize,
    end: End,
    count: usize,
) -> impl StatefulInteractiveElement + IntoElement + use<> {
    let colors = ui.colors;
    let (id, words) = match end {
        End::Before => ("before", (crate::locale().diff.before)(count)),
        End::After => ("after", (crate::locale().diff.after)(count)),
    };
    row()
        .id((id, at))
        .test_support()
        .role(Role::Button)
        .aria_label(words.clone())
        .tab_index(0)
        .px(px(12.))
        .bg(colors.tone(Tone::Neutral).soft)
        .text_color(colors.menu_ink())
        .cursor_pointer()
        .hover(|s| s.text_color(colors.accent))
        .focus_visible(|s| s.shadow(colors.inner_ring()))
        .child(words)
}

fn draw(colors: Colors, line: &Line, digits: usize) -> AnyElement {
    let (tone, sign, name) = match line.kind {
        Kind::Added => (
            Some(colors.tone(Tone::Success)),
            "+",
            crate::locale().diff.added,
        ),
        Kind::Removed => (
            Some(colors.tone(Tone::Danger)),
            "−",
            crate::locale().diff.removed,
        ),
        Kind::Context | Kind::Note => (None, "", crate::locale().diff.unchanged),
    };
    let quiet = colors.aside();
    let face = tone.as_ref().map_or(colors.choice.page, |tone| tone.soft);
    let number = |number: Option<u32>| {
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_end()
            .h_full()
            .w(px(digits as f32 * 7.8 + 16.))
            .px(px(8.))
            .bg(mix(face, quiet, 0.12))
            .text_color(quiet)
            .children(number.map(|number| number.to_string()))
    };
    row()
        .id("line")
        .aria_label(crate::locale().said(name, &line.text))
        .when(tone.is_some(), |s| s.bg(face))
        .child(number(line.old))
        .child(number(line.new))
        .child(
            div()
                .flex_none()
                .w(px(24.))
                .pl(px(8.))
                .text_color(tone.map_or(quiet, |tone| tone.text))
                .child(sign),
        )
        .child(
            div()
                .pr(px(12.))
                .when(line.kind == Kind::Note, |s| s.text_color(quiet))
                .child(line.text.clone()),
        )
        .into_any_element()
}
