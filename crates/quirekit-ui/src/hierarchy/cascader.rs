use super::{
    Change, entries,
    field::{Close, EDGE, Field, HEIGHT, PANEL, Panel},
    names,
};
use crate::{Choice, Controls, IconName, Tooltip, TreeNode, handler::Handler, overlay::step};
use gpui_kit::{
    AnyElement, App, Context, ElementId, Entity, FocusHandle, Pixels, Role, ScrollHandle,
    SharedString, Size, Task, TestSupportExt, TextRun, Window,
    component::{Icon, Sizable},
    div, point,
    prelude::*,
    px, size,
};
use std::{rc::Rc, time::Duration};

/// The pointer has to rest this long on a branch before it opens, so that a way
/// across other rows to the next level does not close it.
const REST: Duration = Duration::from_millis(140);
/// Width of a level.
const LEVEL: f32 = 192.;
/// The narrowest list of results.
const RESULTS: f32 = 320.;
/// A narrower window shows one level at a time, with a taller list.
const NARROW: f32 = 768.;
const TALL: f32 = 320.;
/// Height of the row that goes back where there is one level.
const BACK: f32 = 44.;
/// Space around the rows of a level, and inside a row.
const INSET: f32 = 6.;
const ROW: f32 = 8.;
/// Space between rows.
const BETWEEN: f32 = 4.;
/// Icons in a row, and the arrow of a branch.
const ICON: f32 = 16.;
const ARROW: f32 = 12.;
const FONT: f32 = 14.;

/// Chooses a last node by opening one level after another.
#[derive(IntoElement)]
pub struct Cascader {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    nodes: Rc<[TreeNode]>,
    selected: Vec<SharedString>,
    change: Change,
    placeholder: SharedString,
    required: bool,
    disabled: bool,
    width: f32,
}

impl Controls {
    /// `selected` and the value reported are the keys from the top down to the last node.
    pub fn cascader(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        nodes: impl Into<Rc<[TreeNode]>>,
        selected: &[SharedString],
        change: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Cascader {
        Cascader {
            ui: self,
            id: id.into(),
            label: label.into(),
            nodes: nodes.into(),
            selected: selected.to_vec(),
            change: Rc::new(change),
            placeholder: crate::locale().common.placeholder.into(),
            required: false,
            disabled: false,
            width: 240.,
        }
    }
}

impl Cascader {
    setters! {
        /// Leave out the button that clears the field.
        flag required;
        /// Show it as unavailable and ignore input.
        value disabled: bool;
        /// Width in logical pixels.
        value width: f32;
    }

    /// Shown while nothing is chosen.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }
}

/// The levels that are open and the row the keyboard or pointer is on.
struct Browse {
    /// The branch opened in each level.
    trail: Vec<usize>,
    active: Option<usize>,
    /// One for every level.
    scrolls: Vec<ScrollHandle>,
    /// Moves the levels sideways where the window is narrow.
    across: ScrollHandle,
    focus: FocusHandle,
    resting: Option<Task<()>>,
    /// The panel just opened and has not been drawn.
    fresh: bool,
}

impl Browse {
    fn open(&mut self, trail: Vec<usize>, active: Option<usize>, cx: &mut Context<Self>) {
        self.resting = None;
        let kept = self.trail.iter().zip(&trail).take_while(|(a, b)| a == b);
        let kept = kept.count() + 1;
        self.scrolls.truncate(kept);
        self.scrolls.resize_with(trail.len() + 1, ScrollHandle::new);
        if trail.len() != self.trail.len() {
            self.across.scroll_to_item(trail.len());
        }
        self.trail = trail;
        self.active = active;
        cx.notify();
    }

    /// Scrolls every level to its marked row.
    fn reveal(&self) {
        let marked = self.trail.iter().copied().map(Some).chain([self.active]);
        for (scroll, at) in self.scrolls.iter().zip(marked) {
            if let Some(at) = at {
                scroll.scroll_to_item(at);
            }
        }
    }

    /// Puts the marked row of every level in the middle of a list of this height,
    /// if it is below the end.
    fn center(&mut self, row: Pixels, height: Pixels) {
        self.fresh = false;
        let marked = self.trail.iter().copied().map(Some).chain([self.active]);
        for (scroll, at) in self.scrolls.iter().zip(marked) {
            let Some(at) = at else { continue };
            let top = px(INSET) + (row + px(BETWEEN)) * at as f32;
            if top + row > height {
                scroll.set_offset(point(px(0.), (height - row) / 2. - top));
            }
        }
        self.reveal();
    }

    /// The pointer came to a row: mark it, and open or close levels after a moment.
    fn rest(&mut self, level: usize, row: usize, branch: bool, cx: &mut Context<Self>) {
        self.resting = None;
        if self.trail.get(level) == Some(&row) {
            return;
        }
        self.resting = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(REST).await;
            let _ = this.update(cx, |this, cx| this.point(level, row, branch, cx));
        }));
    }

    fn point(&mut self, level: usize, row: usize, branch: bool, cx: &mut Context<Self>) {
        let mut trail = self.trail.clone();
        trail.truncate(level);
        match branch {
            true => {
                trail.push(row);
                self.open(trail, None, cx);
            }
            false => self.open(trail, Some(row), cx),
        }
    }
}

/// The rows of a level.
fn level<'a>(nodes: &'a [TreeNode], trail: &[usize]) -> &'a [TreeNode] {
    trail.iter().fold(nodes, |nodes, &at| {
        nodes.get(at).map_or(&[], |node| &node.children)
    })
}

/// What every level shares.
struct Levels {
    ui: Controls,
    label: SharedString,
    nodes: Rc<[TreeNode]>,
    selected: Vec<SharedString>,
    state: Entity<Browse>,
    choose: Handler<SharedString>,
}

impl Levels {
    /// The levels and how wide they are. `alone` is the width of a level that takes
    /// the place of the one before it.
    fn draw(self, alone: Option<Pixels>, window: &Window, cx: &mut App) -> (AnyElement, Pixels) {
        let back = match alone {
            Some(_) if !self.state.read(cx).trail.is_empty() => px(BACK),
            _ => px(0.),
        };
        let tallest = window.viewport_size().height - self.ui.height() * 2. - px(EDGE * 2.) - back;
        let height = px(alone.map_or(HEIGHT, |_| TALL)).min(tallest);
        if self.state.read(cx).fresh {
            let row = self.row();
            self.state.update(cx, |state, _| state.center(row, height));
        }
        let now = self.state.read(cx);
        let (trail, focus, across) = (now.trail.clone(), now.focus.clone(), now.across.clone());
        let last = trail.len();
        let shown = if alone.is_some() {
            last..last + 1
        } else {
            0..last + 1
        };
        let width = alone.unwrap_or(px(LEVEL));
        let columns: Vec<_> = shown
            .map(|depth| {
                div()
                    .id(("level", depth))
                    .test_support()
                    .flex_none()
                    .w(width)
                    .when(depth > 0 && alone.is_none(), |s| {
                        s.border_l_1().border_color(self.ui.colors.line)
                    })
                    .child(self.list(
                        depth,
                        &trail[..depth],
                        size(width, height),
                        alone.is_some(),
                        window,
                        cx,
                    ))
            })
            .collect();
        let total = width * columns.len() as f32;
        let back = (alone.is_some() && last > 0).then(|| self.back(&trail));
        let mut levels = div()
            .id("across")
            .flex()
            .w_full()
            .overflow_x_scroll()
            .track_scroll(&across)
            .children(columns);
        // A level that scrolls up and down does not move the levels sideways.
        levels.style().restrict_scroll_to_axis = Some(true);
        let levels = div()
            .id("levels")
            .test_support()
            .role(Role::Tree)
            .aria_label(self.label.clone())
            .track_focus(&focus)
            .on_key_down(move |event, window, cx| {
                if self.key(event.keystroke.key.as_str(), window, cx) {
                    cx.stop_propagation();
                }
            })
            .children(back)
            .child(levels);
        (levels.into_any_element(), total)
    }

    /// The least height of a row.
    fn row(&self) -> Pixels {
        self.ui.height().max(px(32.))
    }

    /// Goes back to the level before, where only one is shown.
    fn back(&self, trail: &[usize]) -> AnyElement {
        let (last, before) = trail.split_last().unwrap_or((&0, &[]));
        let name = level(&self.nodes, before)
            .get(*last)
            .map_or_else(SharedString::default, |node| node.label.clone());
        let (colors, state) = (self.ui.colors, self.state.clone());
        let (last, before) = (*last, before.to_vec());
        div()
            .id("back")
            .test_support()
            .role(Role::Button)
            .aria_label((crate::locale().hierarchy.back)(&name))
            .flex()
            .items_center()
            .gap(px(8.))
            .h(px(BACK))
            .px(px(INSET + ROW))
            .border_b_1()
            .border_color(colors.line)
            .text_size(px(FONT))
            .cursor_pointer()
            .hover(|s| s.bg(colors.overlay_hover))
            .on_click(move |_, _, cx| {
                state.update(cx, |state, cx| {
                    state.open(before.clone(), Some(last), cx);
                    state.reveal();
                });
            })
            .child(
                Icon::new(IconName::ChevronLeft)
                    .with_size(px(ICON))
                    .flex_none()
                    .text_color(colors.aside()),
            )
            .child(div().min_w_0().truncate().child(name))
            .into_any_element()
    }

    fn list(
        &self,
        depth: usize,
        trail: &[usize],
        area: Size<Pixels>,
        alone: bool,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let colors = self.ui.colors;
        let now = self.state.read(cx);
        let nodes = level(&self.nodes, trail);
        let keyed = now.focus.is_focused(window);
        let marked = match now.trail.get(depth) {
            Some(&at) => Some(at),
            // A chosen last node shows its check alone, until the keys come to it.
            None => now.active.filter(|&at| {
                let branch = nodes.get(at).is_some_and(|node| !node.children.is_empty());
                now.trail.len() == depth && (keyed || branch)
            }),
        };
        let scroll = now.scrolls.get(depth).cloned().unwrap_or_default();
        let font = window.text_style().font();
        let wide = |text: &SharedString| {
            let run = TextRun {
                len: text.len(),
                font: font.clone(),
                color: self.ui.colors.text.into(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            window
                .text_system()
                .shape_line(text.clone(), px(FONT), &[run], None)
                .width
        };
        let rows = nodes.iter().enumerate().map(|(at, node)| {
            let branch = !node.children.is_empty();
            let chosen = !branch && self.selected.last() == Some(&node.key);
            let (key, choose) = (node.key.clone(), self.choose.clone());
            let (hovered, pressed) = (self.state.clone(), self.state.clone());
            let before = node.icon.map_or(0., |_| ICON + 8.);
            let after = match (branch, chosen) {
                (true, _) => ARROW + 8.,
                (_, true) => ICON + 8.,
                _ => 0.,
            };
            let room = area.width - px((INSET + ROW) * 2. + before + after);
            let cut = !alone && wide(&node.label) > room;
            let row = div()
                .id(node.key.clone())
                .test_support()
                .role(Role::TreeItem)
                .aria_label(node.label.clone())
                .aria_level(depth + 1)
                .aria_selected(chosen)
                .when(branch, |s| {
                    s.aria_expanded(now.trail.get(depth) == Some(&at))
                })
                .flex()
                .flex_none()
                .items_center()
                .gap(px(8.))
                .min_h(self.row())
                .px(px(ROW))
                .rounded(px(4.))
                .text_size(px(FONT))
                .line_height(px(22.))
                .when(marked == Some(at), |s| s.bg(colors.overlay_hover))
                .children(
                    node.icon
                        .map(|icon| Icon::new(icon).with_size(px(ICON)).flex_none()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        // Nothing points at a name on a phone to read the rest of it.
                        .map(|s| match alone {
                            true => s.py(px(5.)),
                            false => s.truncate(),
                        })
                        .child(node.label.clone()),
                )
                .when(branch || chosen, |s| {
                    let (icon, side, ink) = match branch {
                        true => (IconName::ChevronRight, ARROW, colors.aside()),
                        false => (IconName::Check, ICON, colors.accent),
                    };
                    s.child(
                        Icon::new(icon)
                            .with_size(px(side))
                            .flex_none()
                            .text_color(ink),
                    )
                })
                .when(cut, |s| s.tooltip(Tooltip::new(node.label.clone()).build()));
            if node.disabled {
                return row
                    .text_color(colors.choice.disabled_text)
                    .cursor_not_allowed()
                    .into_any_element();
            }
            row.cursor_pointer()
                .on_hover(move |&inside, window, cx| {
                    hovered.update(cx, |state, cx| match inside {
                        true if !alone && !window.last_input_was_keyboard() => {
                            state.rest(depth, at, branch, cx);
                        }
                        _ => state.resting = None,
                    });
                })
                .hover(|s| s.bg(colors.overlay_hover))
                .on_click(move |_, window, cx| match branch {
                    true => pressed.update(cx, |state, cx| state.point(depth, at, true, cx)),
                    false => choose(&key, window, cx),
                })
                .into_any_element()
        });
        div()
            .id(("rows", depth))
            .flex()
            .flex_col()
            .gap(px(BETWEEN))
            .p(px(INSET))
            .h(area.height)
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .children(rows)
            .into_any_element()
    }

    /// Whether the key meant something here.
    fn key(&self, key: &str, window: &mut Window, cx: &mut App) -> bool {
        let now = self.state.read(cx);
        let (trail, active) = (now.trail.clone(), now.active);
        let rows = level(&self.nodes, &trail);
        let enabled: Vec<_> = rows.iter().map(|node| !node.disabled).collect();
        let first = |nodes: &[TreeNode]| nodes.iter().position(|node| !node.disabled);
        let current = active.and_then(|at| Some((at, rows.get(at)?)));
        let (trail, active) = match key {
            "down" | "up" => (trail, step(&enabled, active, key == "down")),
            "home" => (trail, step(&enabled, None, true)),
            "end" => (trail, step(&enabled, None, false)),
            "left" => {
                let mut trail = trail;
                let Some(back) = trail.pop() else { return true };
                (trail, Some(back))
            }
            "right" | "enter" | "space" => match current {
                Some((at, node)) if !node.children.is_empty() => {
                    let mut trail = trail;
                    trail.push(at);
                    (trail, first(&node.children))
                }
                Some((_, node)) if key != "right" => {
                    (self.choose)(&node.key.clone(), window, cx);
                    return true;
                }
                _ => return true,
            },
            _ => return false,
        };
        self.state.update(cx, |state, cx| {
            state.open(trail, active, cx);
            state.reveal();
        });
        true
    }
}

/// The levels that show `path`, and its last row.
fn trail(nodes: &[TreeNode], path: &[SharedString]) -> (Vec<usize>, Option<usize>) {
    let mut trail = Vec::new();
    let mut nodes = nodes;
    for key in path {
        let Some(at) = nodes
            .iter()
            .position(|node| node.key == *key && !node.disabled)
        else {
            break;
        };
        trail.push(at);
        nodes = &nodes[at].children;
    }
    let last = trail.pop();
    (trail, last)
}

impl RenderOnce for Cascader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (ui, nodes, selected, change) = (self.ui, self.nodes, self.selected, self.change);
        let state = window.use_keyed_state((self.id.clone(), "levels"), cx, |_, cx| Browse {
            trail: Vec::new(),
            active: None,
            scrolls: Vec::new(),
            across: ScrollHandle::new(),
            focus: cx.focus_handle(),
            resting: None,
            fresh: false,
        });
        let field = Field {
            ui,
            id: self.id,
            label: self.label.clone(),
            text: names(&nodes, &selected, " / "),
            placeholder: self.placeholder,
            width: self.width,
            disabled: self.disabled,
            clear: (!self.required).then(|| {
                let change = change.clone();
                Rc::new(move |window: &mut Window, cx: &mut App| change(&[], window, cx)) as Close
            }),
            opened: {
                let (state, nodes, selected) = (state.clone(), nodes.clone(), selected.clone());
                Rc::new(move |open, cx| {
                    let (trail, active) = match open {
                        true => trail(&nodes, &selected),
                        false => Default::default(),
                    };
                    state.update(cx, |state, cx| {
                        state.scrolls.clear();
                        state.open(trail, active, cx);
                        state.fresh = open;
                    });
                })
            },
        };
        field.draw(
            move |close, window, cx| {
                let entries = Rc::new(entries(&nodes));
                let found = entries.iter().filter(|entry| entry.leaf).map(|entry| {
                    Choice::new(entry.key().clone(), entry.key().clone(), entry.text.clone())
                        .disabled(entry.disabled)
                });
                let found = found.collect();
                let choose: Handler<SharedString> = Rc::new(move |key, window, cx| {
                    let entry = entries.iter().find(|entry| entry.key() == key);
                    if let Some(entry) = entry.filter(|entry| entry.leaf && !entry.disabled) {
                        close(window, cx);
                        change(&entry.path, window, cx);
                    }
                });
                let focus = state.read(cx).focus.clone();
                // A phone has no room for the levels side by side.
                let view = window.viewport_size().width;
                let alone = (view < px(NARROW))
                    .then(|| px(self.width.max(PANEL)).min(view - px(EDGE * 2.)));
                let levels = Levels {
                    ui,
                    label: self.label,
                    nodes,
                    selected: selected.clone(),
                    state,
                    choose: choose.clone(),
                };
                let (browse, width) = levels.draw(alone, window, cx);
                Panel {
                    browse,
                    width,
                    results: alone.unwrap_or(width.max(px(RESULTS))),
                    height: alone.map_or(HEIGHT, |_| TALL),
                    focus,
                    found,
                    selected: selected.last().cloned().into_iter().collect(),
                    choose,
                }
            },
            window,
            cx,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::super::places;
    use super::*;

    #[test]
    fn a_path_opens_the_levels_around_its_last_node() {
        let nodes = places();
        assert_eq!(
            trail(&nodes, &["js".into(), "sz".into(), "wz".into()]),
            (vec![0, 0], Some(1))
        );
        assert_eq!(trail(&nodes, &[]), (vec![], None));
        assert_eq!(trail(&nodes, &["gone".into()]), (vec![], None));
        assert_eq!(level(&nodes, &[0, 0]).len(), 2);
        assert!(level(&nodes, &[0, 9]).is_empty());
    }
}
