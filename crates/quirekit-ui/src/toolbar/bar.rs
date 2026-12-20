//! A bar of tools: one stop for the Tab key, with the arrow keys inside it.
use super::{
    fit::{Slot, fitting},
    keys::{CONTEXT, LeaveBack, LeaveForward, go_to_end, inside_a_tool, leave},
    room::in_room,
};
use crate::{Button, Colors, Controls, IconName, ToolStyle, overlay::measure, tool_button};
use gpui_kit::{
    Anchor, AnyElement, App, Axis, ElementId, Entity, Pixels, Role, ScrollHandle, SharedString,
    Window, base, canvas,
    component::{Icon, Sizable},
    div, point,
    prelude::*,
    px,
};

/// Space between the parts of a bar.
const GAP: f32 = 6.;
/// Space between the tools of a group, and between rows.
const GROUP_GAP: f32 = 4.;
/// Width of the buttons that scroll a bar.
const SCROLL: f32 = 16.;
/// The widest panel that holds what does not fit.
const MORE_WIDTH: f32 = 480.;

/// The face behind the tools.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BarLook {
    /// None, for a bar that is part of a page or a header.
    #[default]
    Plain,
    /// A line around it.
    Outlined,
    /// Lifted off what it covers.
    Elevated,
}

/// What a bar does with tools that do not fit.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Overflow {
    Scroll,
    Wrap,
    Collapse,
}

/// How the tools share the width of the bar.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Spread {
    /// One after the other.
    Packed,
    /// As far apart as the width allows.
    Edges,
    /// In equal cells, over several rows.
    Cells,
}

enum Part {
    Tools(AnyElement),
    Separator,
}

/// A named bar of tools. Left and Right move between them, around the ends;
/// Home and End go to the first and the last. Tools that do not fit scroll,
/// with a button at each end.
#[derive(IntoElement)]
pub struct Toolbar {
    id: ElementId,
    label: SharedString,
    style: ToolStyle,
    look: BarLook,
    overflow: Overflow,
    vertical: bool,
    centered: bool,
    spread: Spread,
    rows: Vec<Vec<Part>>,
}

/// `id` keeps how far the bar is scrolled, and `label` names it for screen
/// readers.
pub fn toolbar(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    style: impl Into<ToolStyle>,
) -> Toolbar {
    Toolbar {
        id: id.into(),
        label: label.into(),
        style: style.into(),
        look: BarLook::Plain,
        overflow: Overflow::Scroll,
        vertical: false,
        centered: false,
        spread: Spread::Packed,
        rows: vec![Vec::new()],
    }
}

impl Toolbar {
    setters! {
        /// The face it is drawn with.
        value look: BarLook;
        /// Run from top to bottom; the Up and Down keys move between the tools.
        flag vertical;
        /// Stand in the middle of a wider place.
        flag centered;
    }

    /// Go on in further rows where the tools do not fit.
    pub fn wrap(mut self) -> Self {
        self.overflow = Overflow::Wrap;
        self
    }

    /// Give each tool a cell for a finger, spread over rows that go on as needed.
    pub(super) fn spread(mut self) -> Self {
        self.spread = Spread::Cells;
        self.wrap()
    }

    /// Spread one row of tools over the width of the place.
    pub(super) fn edges(mut self) -> Self {
        self.spread = Spread::Edges;
        self.wrap()
    }

    /// Put the tools that do not fit behind a button at the end. Each child
    /// moves there as a whole. For a bar of one row.
    pub fn collapse(mut self) -> Self {
        self.overflow = Overflow::Collapse;
        self
    }

    /// Add tools that belong together, named by `label`.
    pub fn group(
        self,
        label: impl Into<SharedString>,
        tools: impl IntoIterator<Item = impl IntoElement>,
    ) -> Self {
        let label = label.into();
        let group = div()
            .id(label.clone())
            .role(Role::Group)
            .aria_label(label)
            .flex()
            .flex_none()
            .when(self.vertical, |s| s.flex_col())
            .items_center()
            .gap(px(GROUP_GAP))
            .children(tools);
        self.child(group)
    }

    /// Draw a line before the next tools. One at the start of a row is left out.
    pub fn separator(mut self) -> Self {
        let row = self.row();
        if matches!(row.last(), Some(Part::Tools(_))) {
            row.push(Part::Separator);
        }
        self
    }

    /// Begin another row.
    pub fn line_break(mut self) -> Self {
        self.rows.push(Vec::new());
        self
    }

    fn row(&mut self) -> &mut Vec<Part> {
        self.rows.last_mut().expect("a bar has a row")
    }
}

impl ParentElement for Toolbar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.row().extend(elements.into_iter().map(Part::Tools));
    }
}

#[derive(Default)]
struct Laid {
    scroll: ScrollHandle,
    /// Whether the tools need more room than the whole bar has.
    overflows: bool,
    /// The room for the tools, and the width each part last had.
    room: Option<f32>,
    widths: Vec<Option<f32>>,
}

impl Laid {
    /// How many of `parts` show in a bar that collapses; all until they are
    /// measured.
    fn showing(&self, parts: &[Part], more: Pixels) -> usize {
        let slots = parts.iter().zip(&self.widths).map(|(part, width)| {
            Some(Slot {
                width: (*width)?,
                separator: matches!(part, Part::Separator),
            })
        });
        let slots: Option<Vec<Slot>> = slots.collect();
        match (slots, self.room) {
            (Some(slots), Some(room)) if slots.len() == parts.len() => {
                fitting(&slots, room, GAP, f32::from(more))
            }
            _ => parts.len(),
        }
    }
}

/// Keeps `value` in `slot` of the state, and draws the bar again if it changed.
fn keep<T: PartialEq + 'static>(
    state: &Entity<Laid>,
    cx: &mut App,
    slot: impl FnOnce(&mut Laid) -> Option<&mut T>,
    value: T,
) {
    state.update(cx, |state, cx| {
        if let Some(slot) = slot(state)
            && *slot != value
        {
            *slot = value;
            cx.notify();
        }
    });
}

impl Toolbar {
    /// The button that scrolls back, or on.
    fn scroller(&self, state: &Entity<Laid>, on: bool, cx: &App) -> Button {
        let scroll = state.read(cx).scroll.clone();
        let (offset, most) = (-scroll.offset().x, scroll.max_offset().x);
        let (name, label, icon, ended) = match on {
            true => (
                "forward",
                crate::locale().toolbar.forward,
                IconName::ChevronRight,
                offset >= most - px(0.5),
            ),
            false => (
                "back",
                crate::locale().toolbar.back,
                IconName::ChevronLeft,
                offset <= px(0.5),
            ),
        };
        let state = state.clone();
        Button::tool(
            (self.id.clone(), name).into(),
            label.into(),
            Icon::new(icon).with_size(px(16.)).flex_none(),
        )
        .pointer_only()
        .h(self.style.target)
        .w(px(SCROLL))
        .flex_none()
        .disabled(ended)
        .on_click(move |_, _, cx| {
            let page = scroll.bounds().size.width * 0.8;
            let to = offset + if on { page } else { -page };
            scroll.set_offset(point(-to.clamp(px(0.), most), px(0.)));
            state.update(cx, |_, cx| cx.notify());
        })
    }

    /// Tells `state` whether the tools need more room than the bar has. Goes
    /// after the tools, so that it is laid out when their width is known.
    fn watch_width(state: &Entity<Laid>, cx: &App) -> impl IntoElement + use<> {
        let scroll = state.read(cx).scroll.clone();
        let shown = state.read(cx).overflows;
        let state = state.clone();
        canvas(
            move |_, window, cx| {
                let buttons = if shown { 2. * (SCROLL + GAP) } else { 0. };
                let overflows = scroll.max_offset().x > px(buttons + 0.5);
                if overflows != shown {
                    window.defer(cx, move |_, cx| {
                        keep(&state, cx, |s| Some(&mut s.overflows), overflows);
                    });
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_0()
    }

    fn scrolling(self, rows: Vec<AnyElement>, state: &Entity<Laid>, cx: &App) -> Vec<AnyElement> {
        let shown = state.read(cx).overflows;
        let ends = shown.then(|| [false, true].map(|on| self.scroller(state, on, cx)));
        let [back, forward] = ends.map_or([None, None], |ends| ends.map(Some));
        let tools = div()
            .id("tools")
            .flex()
            // A column would hold its rows to its own width.
            .when(rows.len() > 1, |s| s.flex_col().items_start())
            .when(rows.len() > 1 && self.centered && !shown, |s| {
                s.items_center()
            })
            .flex_initial()
            .min_w_0()
            .gap(px(GROUP_GAP))
            .overflow_x_scroll()
            .track_scroll(&state.read(cx).scroll)
            .children(rows);
        let mut parts = Vec::new();
        parts.extend(back.map(IntoElement::into_any_element));
        parts.push(tools.into_any_element());
        parts.extend(forward.map(IntoElement::into_any_element));
        parts.push(Self::watch_width(state, cx).into_any_element());
        parts
    }

    /// The tools that fit, then the button that holds the others.
    fn collapsing(self, state: &Entity<Laid>, window: &mut Window, cx: &mut App) -> AnyElement {
        let style = self.style;
        let parts: Vec<Part> = self.rows.into_iter().flatten().collect();
        if state.read(cx).widths.len() != parts.len() {
            state.update(cx, |state, _| state.widths = vec![None; parts.len()]);
        }
        let showing = state.read(cx).showing(&parts, style.target);
        let mut shown = Vec::new();
        let mut rest = Vec::new();
        for (at, part) in parts.into_iter().enumerate() {
            if at >= showing {
                rest.extend(match part {
                    Part::Tools(tools) => Some(tools),
                    Part::Separator if rest.is_empty() => None,
                    Part::Separator => Some(line(style.colors, false).into_any_element()),
                });
                continue;
            }
            let state = state.clone();
            shown.push(
                div()
                    .relative()
                    .flex()
                    .flex_none()
                    .items_center()
                    .child(draw(part, style.colors, false))
                    .child(measure(move |bounds, cx| {
                        let width = Some(f32::from(bounds.size.width));
                        keep(&state, cx, |s| s.widths.get_mut(at), width);
                    })),
            );
        }
        let more = (!rest.is_empty()).then(|| overflow_button(&self.id, style, rest, window, cx));
        let state = state.clone();
        div()
            .relative()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .when(self.centered, |s| s.justify_center())
            .gap(px(GAP))
            .overflow_hidden()
            .children(shown)
            .children(more)
            .child(measure(move |bounds, cx| {
                let room = Some(f32::from(bounds.size.width));
                keep(&state, cx, |s| Some(&mut s.room), room);
            }))
            .into_any_element()
    }
}

/// The button at the end of a bar that shows the tools without room in it.
fn overflow_button(
    id: &ElementId,
    style: ToolStyle,
    rest: Vec<AnyElement>,
    window: &Window,
    _: &App,
) -> AnyElement {
    let ui = match style.target > px(40.) {
        true => Controls::touch(style.colors),
        false => Controls::desktop(style.colors),
    };
    let width = px(MORE_WIDTH).min(window.viewport_size().width * 0.9);
    let trigger = tool_button(
        "more-tools",
        crate::locale().common.more,
        IconName::MoreHorizontal,
    )
    .size(style.target);
    ui.popover((id.clone(), "more"), trigger)
        .anchor(Anchor::TopRight)
        .hugging()
        .flush()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(GAP))
                .p(px(GAP))
                .max_w(width)
                .children(rest),
        )
        .into_any_element()
}

/// The line between two parts, across the way they run.
fn line(colors: Colors, vertical: bool) -> impl IntoElement {
    let line = div().flex_none().bg(colors.rule());
    match vertical {
        true => line.h(px(1.)).w(px(20.)),
        false => line.w(px(1.)).h(px(20.)),
    }
}

fn draw(part: Part, colors: Colors, vertical: bool) -> AnyElement {
    match part {
        Part::Tools(tools) => tools,
        Part::Separator => line(colors, vertical).into_any_element(),
    }
}

/// Tools in cells of 40 that fill each row; the last row starts at the left.
fn spread_out(tools: Vec<Part>) -> AnyElement {
    let cells = tools.into_iter().filter_map(|part| match part {
        Part::Tools(tool) => Some(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .min_w(px(40.))
                .h(px(40.))
                .child(tool),
        ),
        Part::Separator => None,
    });
    div()
        .flex()
        .flex_wrap()
        .w_full()
        .justify_between()
        .gap_y(px(GAP))
        .children(cells)
        .child(div().flex_auto())
        .into_any_element()
}

impl RenderOnce for Toolbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let key = self.id.clone();
        let state = window.use_keyed_state((key.clone(), "laid"), cx, |_, _| Laid::default());
        let focus = window
            .use_keyed_state((key.clone(), "focus"), cx, |_, cx| {
                cx.focus_handle().tab_stop(false)
            })
            .read(cx)
            .clone();
        let Self {
            style,
            look,
            overflow,
            vertical,
            centered,
            ref label,
            ..
        } = self;
        let colors = style.colors;
        let label = label.clone();
        let spread = self.spread;
        let mut this = self;
        let content = match overflow {
            Overflow::Collapse if !vertical => vec![this.collapsing(&state, window, cx)],
            _ => {
                let wraps = overflow == Overflow::Wrap;
                let rows = std::mem::take(&mut this.rows).into_iter().map(|row| {
                    if spread == Spread::Cells {
                        return spread_out(row);
                    }
                    div()
                        .flex()
                        .items_center()
                        .gap(px(GAP))
                        .when(vertical, |s| s.flex_col())
                        .when(wraps, |s| s.flex_wrap())
                        .when(spread == Spread::Edges, |s| {
                            s.w_full().gap_0().justify_between()
                        })
                        .when(!wraps, |s| s.flex_none())
                        .children(row.into_iter().map(|part| draw(part, colors, vertical)))
                        .into_any_element()
                });
                let rows: Vec<AnyElement> = rows.collect();
                match vertical || wraps {
                    true => vec![
                        div()
                            .flex()
                            .when(!vertical, |s| s.flex_col())
                            .when(spread != Spread::Packed, |s| s.w_full())
                            .min_w_0()
                            .gap(px(GROUP_GAP))
                            .when(this.centered, |s| s.items_center())
                            .children(rows)
                            .into_any_element(),
                    ],
                    false => this.scrolling(rows, &state, cx),
                }
            }
        };
        let (ends, next, back) = (focus.clone(), focus.clone(), focus.clone());
        let content = div()
            .key_context(CONTEXT)
            .track_focus(&focus)
            .relative()
            .w_full()
            .flex()
            .map(|s| match vertical {
                true => s.flex_col().items_center(),
                // A row would not hold the tools to its own width.
                false if overflow == Overflow::Wrap => s.flex_col().items_start(),
                false => s.items_center(),
            })
            .when(centered, |s| s.items_center().justify_center())
            .gap(px(GAP))
            .on_action(move |_: &LeaveForward, window, cx| leave(&next, true, window, cx))
            .on_action(move |_: &LeaveBack, window, cx| leave(&back, false, window, cx))
            .on_key_down(move |event, window, cx| {
                let key = event.keystroke.key.as_str();
                if !matches!(key, "left" | "right" | "up" | "down" | "home" | "end") {
                    return;
                }
                if inside_a_tool(window) {
                    cx.stop_propagation();
                } else if matches!(key, "home" | "end") {
                    go_to_end(&ends, key == "end", window, cx);
                    cx.stop_propagation();
                }
            })
            .children(content);
        let content = match vertical || overflow == Overflow::Wrap {
            true => content.into_any_element(),
            false => in_room(content, overflow == Overflow::Collapse).into_any_element(),
        };
        base::Toolbar::new(key)
            .axis(if vertical {
                Axis::Vertical
            } else {
                Axis::Horizontal
            })
            .aria_label(label)
            .min_w_0()
            .max_w_full()
            .when(
                overflow == Overflow::Collapse || spread != Spread::Packed,
                |s| s.w_full(),
            )
            .map(|s| match look {
                BarLook::Plain => s,
                BarLook::Outlined => s
                    .p(px(6.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(colors.line)
                    .bg(colors.choice.page),
                BarLook::Elevated => s
                    .p(px(6.))
                    .rounded(px(8.))
                    .bg(colors.overlay)
                    .shadow(colors.raised()),
            })
            .child(content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{Bounds, Context, Render, TestAppContext};
    use std::{cell::Cell, rc::Rc};

    /// A column that takes its own width inside a place of 200.
    struct Place {
        tools: usize,
        style: fn(Toolbar) -> Toolbar,
        seen: Rc<Cell<f32>>,
    }

    impl Render for Place {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let seen = self.seen.clone();
            let bar = toolbar("bar", "Bar", ToolStyle::touch(Colors::current(cx)))
                .children((0..self.tools).map(|_| div().flex_none().size(px(40.))));
            let record = measure(move |bounds: Bounds<Pixels>, _| {
                seen.set(f32::from(bounds.size.width));
            });
            div().w(px(200.)).flex().flex_col().items_center().child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .child((self.style)(bar))
                    .child(record),
            )
        }
    }

    fn width(tools: usize, style: fn(Toolbar) -> Toolbar, cx: &mut TestAppContext) -> f32 {
        let seen = Rc::new(Cell::new(0.));
        let place = Place {
            tools,
            style,
            seen: seen.clone(),
        };
        let (_, cx) = cx.add_window_view(|_, _| place);
        cx.run_until_parked();
        seen.get()
    }

    #[gpui_kit::test]
    fn a_bar_stays_within_its_place(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        for style in [
            |bar| bar,
            |bar: Toolbar| bar.look(BarLook::Outlined),
            Toolbar::wrap,
            Toolbar::collapse,
        ] {
            assert_eq!(width(9, style, cx), 200.);
        }
        assert!(width(2, |bar| bar, cx) < 100.);
        assert!(width(2, Toolbar::wrap, cx) < 100.);
    }
}
