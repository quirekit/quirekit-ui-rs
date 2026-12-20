use super::rows::{come_into_view, page, reveal, rows};
use crate::handler::Handler;
use crate::{Colors, Controls, IconName, form::CheckMark, overlay::step};
use gpui_kit::{
    AnyElement, App, ElementId, FocusHandle, FontWeight, Pixels, Role, ScrollHandle, SharedString,
    TestSupportExt, UniformListScrollHandle, Window,
    accesskit::Toggled,
    base::CheckboxState,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

/// A row and the rows below it. The key stays the same when the label changes.
#[derive(Clone)]
pub struct TreeNode {
    pub(crate) key: SharedString,
    pub(crate) label: SharedString,
    pub(crate) icon: Option<IconName>,
    pub(crate) note: Option<SharedString>,
    pub(crate) disabled: bool,
    pub(crate) children: Vec<TreeNode>,
}

impl TreeNode {
    /// A row without children; `key` is unique in the tree.
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            note: None,
            disabled: false,
            children: Vec::new(),
        }
    }

    setters! {
        /// The icon beside the label.
        some icon: IconName;
        /// Short text at the trailing end, such as a count.
        maybe note: SharedString;
        /// Show it as unavailable and ignore input.
        value disabled: bool;
    }

    /// The rows below it.
    pub fn children(mut self, children: impl IntoIterator<Item = TreeNode>) -> Self {
        self.children = children.into_iter().collect();
        self
    }
}

/// Nested rows. The host owns which branches are open and which row is selected.
#[derive(IntoElement)]
pub struct Tree {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    nodes: Rc<[TreeNode]>,
    open: Vec<SharedString>,
    selected: Option<SharedString>,
    hide_guides: bool,
    ink_only: bool,
    height: Option<f32>,
    follow: Option<ScrollHandle>,
    checks: Option<Rc<HashMap<SharedString, CheckboxState>>>,
    focus: Option<FocusHandle>,
    toggle: Handler<SharedString>,
    select: Handler<SharedString>,
}

/// One row that is not inside a closed branch. It keeps no copy of the rows below it.
struct Flat {
    key: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    note: Option<SharedString>,
    disabled: bool,
    branch: bool,
    level: usize,
    parent: Option<usize>,
    open: bool,
}

/// The rows of the last drawing. They are laid out again only after the nodes or the open
/// branches change.
struct Outline {
    nodes: Rc<[TreeNode]>,
    open: Vec<SharedString>,
    rows: Rc<Vec<Flat>>,
    scroll: UniformListScrollHandle,
    /// Where the arrow keys are, in a tree whose rows are chosen with Enter.
    active: Option<SharedString>,
    /// The selected row that was brought into view.
    seen: Option<SharedString>,
}

impl Controls {
    /// Keep the nodes of a large tree in an `Rc<[TreeNode]>` and pass a clone, so they are
    /// not built again for each drawing.
    pub fn tree(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        nodes: impl Into<Rc<[TreeNode]>>,
        open: &[SharedString],
        toggle: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
        select: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Tree {
        Tree {
            ui: self,
            id: id.into(),
            label: label.into(),
            nodes: nodes.into(),
            open: open.to_vec(),
            selected: None,
            hide_guides: false,
            ink_only: false,
            height: None,
            follow: None,
            checks: None,
            focus: None,
            toggle: Rc::new(toggle),
            select: Rc::new(select),
        }
    }
}

impl Tree {
    setters! {
        /// Leave out the thin line beside the rows of each open branch.
        flag hide_guides;
        /// Mark the selected row with the color of its text alone, as in an outline.
        flag ink_only;
        /// Scroll the rows inside this height and build only those in view.
        some height: f32;
        /// The scrolling area around a tree without a height of its own. Another
        /// selected row comes into view there, as it does in a tree with a height.
        some follow: ScrollHandle;
    }

    /// The key of the selected row.
    pub fn selected(mut self, key: Option<SharedString>) -> Self {
        self.selected = key;
        self
    }
}

fn flatten(
    nodes: &[TreeNode],
    open: &HashSet<&SharedString>,
    level: usize,
    parent: Option<usize>,
    rows: &mut Vec<Flat>,
) {
    for node in nodes {
        let branch = !node.children.is_empty();
        let expanded = branch && open.contains(&node.key);
        let at = rows.len();
        rows.push(Flat {
            key: node.key.clone(),
            label: node.label.clone(),
            icon: node.icon,
            note: node.note.clone(),
            disabled: node.disabled,
            branch,
            level,
            parent,
            open: expanded,
        });
        if expanded {
            flatten(&node.children, open, level + 1, Some(at), rows);
        }
    }
}

fn outline(nodes: &[TreeNode], open: &[SharedString]) -> Rc<Vec<Flat>> {
    let mut rows = Vec::new();
    flatten(nodes, &open.iter().collect(), 0, None, &mut rows);
    Rc::new(rows)
}

/// What every row of one drawing shares.
struct Body {
    ui: Controls,
    colors: Colors,
    rows: Rc<Vec<Flat>>,
    current: Option<usize>,
    active: Option<usize>,
    checks: Option<Rc<HashMap<SharedString, CheckboxState>>>,
    guides: bool,
    ink_only: bool,
    /// Where the selected row comes into view in this drawing.
    follow: Option<ScrollHandle>,
    height: Pixels,
    toggle: Handler<SharedString>,
    select: Handler<SharedString>,
}

impl Body {
    fn row(&self, at: usize, window: &mut Window, cx: &mut App) -> AnyElement {
        let colors = self.colors;
        let row = &self.rows[at];
        let selected = self.current == Some(at);
        let filled = selected && !self.ink_only;
        let disabled = row.disabled;
        let (toggle, select) = (self.toggle.clone(), self.select.clone());
        let (arrow_key, key) = (row.key.clone(), row.key.clone());
        let arrow = div()
            .id("arrow")
            .flex_none()
            .size(px(16.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(4.))
            .text_color(colors.aside())
            .when(row.branch && !disabled, |s| {
                s.hover(|s| s.text_color(colors.text))
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        toggle(&arrow_key, window, cx);
                    })
                    .child(
                        Icon::new(if row.open {
                            IconName::ChevronDown
                        } else {
                            IconName::ChevronRight
                        })
                        .with_size(px(14.)),
                    )
            });
        let check = self.checks.as_ref().map(|checks| {
            let mark = CheckMark {
                id: (ElementId::from(row.key.clone()), "check").into(),
                state: checks
                    .get(&row.key)
                    .copied()
                    .unwrap_or(CheckboxState::Unchecked),
                side: px(16.),
                disabled,
            };
            (mark.state, self.ui.check_mark(mark, window, cx))
        });
        let (checked, check) = check.unzip();
        let active = self.active == Some(at);
        div()
            .id(row.key.clone())
            .test_support()
            .role(Role::TreeItem)
            .aria_label(row.label.clone())
            .aria_level(row.level + 1)
            .aria_selected(selected)
            .when(row.branch, |s| s.aria_expanded(row.open))
            .when_some(checked, |s, state| {
                s.aria_toggled(match state {
                    CheckboxState::Checked => Toggled::True,
                    CheckboxState::Unchecked => Toggled::False,
                    CheckboxState::Indeterminate => Toggled::Mixed,
                })
            })
            .relative()
            .flex()
            .flex_none()
            .w_full()
            .h(self.height)
            .items_center()
            // Indent with one cell per level, so a guide meets the parent's arrow.
            .children((0..row.level).map(|_| {
                div()
                    .flex_none()
                    .w(px(16.))
                    .h_full()
                    .pl(px(13.))
                    .when(self.guides, |s| {
                        s.child(div().w(px(1.)).h_full().bg(colors.rule()))
                    })
            }))
            .child(
                div()
                    .id("face")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .pl(px(5.))
                    .pr(px(8.))
                    .rounded(px(4.))
                    .when(disabled, |s| s.text_color(colors.choice.disabled_text))
                    .when(!disabled, |s| {
                        s.when(!filled, |s| s.hover(|s| s.bg(colors.subtle)))
                            .when(selected && !filled, |s| {
                                s.text_color(colors.accent).font_weight(FontWeight::MEDIUM)
                            })
                    })
                    .when(active, |s| s.bg(colors.subtle))
                    .when(filled, |s| s.bg(colors.rule()))
                    .child(arrow)
                    .children(check)
                    .children(
                        row.icon
                            .map(|icon| Icon::new(icon).with_size(px(16.)).flex_none()),
                    )
                    .child(div().flex_1().min_w_0().truncate().child(row.label.clone()))
                    .children(row.note.clone().map(|note| self.ui.note(note).flex_none())),
            )
            .children(self.follow.clone().filter(|_| selected).map(come_into_view))
            .map(|s| match disabled {
                true => s.cursor_not_allowed(),
                false => s
                    .cursor_pointer()
                    .on_click(move |_, window, cx| select(&key, window, cx)),
            })
            .into_any_element()
    }
}

impl Tree {
    /// Draw a checkbox on each row.
    pub(crate) fn checks(mut self, checks: HashMap<SharedString, CheckboxState>) -> Self {
        self.checks = Some(Rc::new(checks));
        self
    }

    /// Let the arrow keys only point at a row, which Enter then selects.
    pub(crate) fn roving(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
}

impl RenderOnce for Tree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        let height = ui.height().max(px(32.));
        let state = window.use_keyed_state((self.id.clone(), "outline"), cx, |_, _| Outline {
            rows: outline(&self.nodes, &self.open),
            nodes: self.nodes.clone(),
            open: self.open.clone(),
            scroll: UniformListScrollHandle::new(),
            active: None,
            seen: None,
        });
        let (flat, scroll, active, moved) = state.update(cx, |state, _| {
            if !Rc::ptr_eq(&state.nodes, &self.nodes) || state.open != self.open {
                state.rows = outline(&self.nodes, &self.open);
                state.nodes = self.nodes.clone();
                state.open = self.open.clone();
            }
            let moved = state.seen != self.selected;
            state.seen = self.selected.clone();
            (
                state.rows.clone(),
                state.scroll.clone(),
                state.active.clone(),
                moved,
            )
        });
        let current = self
            .selected
            .as_ref()
            .and_then(|key| flat.iter().position(|row| row.key == *key));
        if let Some(at) = current.filter(|_| moved) {
            reveal(&scroll, at);
        }
        let roving = self.focus.is_some();
        let focused = self.focus.as_ref().is_some_and(|it| it.is_focused(window));
        let at = match roving {
            true => active
                .and_then(|key| flat.iter().position(|row| row.key == key))
                .or(current),
            false => current,
        };
        let body = Body {
            active: at.filter(|_| focused),
            checks: self.checks,
            ui,
            colors,
            rows: flat.clone(),
            current,
            guides: !self.hide_guides,
            ink_only: self.ink_only,
            follow: self.follow.filter(|_| moved),
            height,
            toggle: self.toggle.clone(),
            select: self.select.clone(),
        };
        let count = flat.len();
        let draw = Rc::new(move |at, window: &mut Window, cx: &mut App| body.row(at, window, cx));
        let list = rows(count, self.height, &scroll, draw, window, cx);
        let leap = page(self.height, height);
        let (toggle, select) = (self.toggle, self.select);
        div()
            .id(self.id)
            .test_support()
            .role(Role::Tree)
            .aria_label(self.label)
            .tab_index(0)
            .when_some(self.focus, |s, focus| s.track_focus(&focus))
            .w_full()
            .p(px(4.))
            .rounded(px(4.))
            .text_size(ui.font_size())
            .text_color(colors.text)
            .when(!roving, |s| {
                s.focus_visible(|s| s.shadow(colors.inner_ring()))
            })
            .on_key_down(move |event, window, cx| {
                let current = at;
                let row = current.map(|at| &flat[at]);
                let enabled = || flat.iter().map(|row| !row.disabled).collect::<Vec<_>>();
                let at = current.unwrap_or(0);
                let target = match event.keystroke.key.as_str() {
                    "down" => step(&enabled(), current, true),
                    "up" => step(&enabled(), current, false),
                    "home" => step(&enabled(), None, true),
                    "end" => step(&enabled(), None, false),
                    "pagedown" => (at..(at + leap + 1).min(count))
                        .rev()
                        .find(|&at| !flat[at].disabled),
                    "pageup" => (at.saturating_sub(leap)..count).find(|&at| !flat[at].disabled),
                    "right" | "left" => {
                        let opening = event.keystroke.key == "right";
                        let Some(row) = row else { return };
                        cx.stop_propagation();
                        if row.branch && row.open != opening {
                            toggle(&row.key, window, cx);
                            return;
                        }
                        if opening {
                            current.filter(|_| row.open).map(|at| at + 1)
                        } else {
                            row.parent
                        }
                    }
                    "enter" | "space" if roving => {
                        if let Some(row) = row.filter(|row| !row.disabled) {
                            cx.stop_propagation();
                            select(&row.key, window, cx);
                        }
                        return;
                    }
                    _ => return,
                };
                cx.stop_propagation();
                if let Some(at) = target
                    && current != Some(at)
                    && !flat[at].disabled
                {
                    reveal(&scroll, at);
                    if roving {
                        state.update(cx, |state, cx| {
                            state.active = Some(flat[at].key.clone());
                            cx.notify();
                        });
                    } else {
                        select(&flat[at].key, window, cx);
                    }
                }
            })
            .child(list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_branches_hide_everything_below_them() {
        let nodes = [
            TreeNode::new("a", "A").children([
                TreeNode::new("b", "B").children([TreeNode::new("c", "C")]),
                TreeNode::new("d", "D"),
            ]),
            TreeNode::new("e", "E"),
        ];
        let keys = |open: &[&'static str]| {
            let open: Vec<SharedString> = open.iter().map(|key| (*key).into()).collect();
            outline(&nodes, &open)
                .iter()
                .map(|row| format!("{}{}", row.key, row.level))
                .collect::<Vec<_>>()
                .join(" ")
        };
        assert_eq!(keys(&[]), "a0 e0");
        assert_eq!(keys(&["b"]), "a0 e0");
        assert_eq!(keys(&["a"]), "a0 b1 d1 e0");
        assert_eq!(keys(&["a", "b"]), "a0 b1 c2 d1 e0");
        let rows = outline(&nodes, &["a".into(), "b".into()]);
        assert_eq!(rows[2].parent, Some(1));
        assert_eq!(rows[3].parent, Some(0));
    }
}
