use super::{
    Change, Entry, entries,
    field::{Field, HEIGHT, PANEL, Panel},
    names,
};
use crate::{Choice, Controls, TreeNode, handler::Handler};
use gpui_kit::{App, ElementId, SharedString, Window, base::CheckboxState, div, prelude::*, px};
use std::{collections::HashMap, rc::Rc};

/// Chooses one node of a tree, or several of its last nodes.
#[derive(IntoElement)]
pub struct TreeSelect {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    nodes: Rc<[TreeNode]>,
    selected: Vec<SharedString>,
    change: Change,
    placeholder: SharedString,
    multiple: bool,
    leaves_only: bool,
    required: bool,
    disabled: bool,
    width: f32,
}

impl Controls {
    /// The callback receives every chosen key, and none after clearing.
    pub fn tree_select(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        nodes: impl Into<Rc<[TreeNode]>>,
        selected: &[SharedString],
        change: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> TreeSelect {
        TreeSelect {
            ui: self,
            id: id.into(),
            label: label.into(),
            nodes: nodes.into(),
            selected: selected.to_vec(),
            change: Rc::new(change),
            placeholder: crate::locale().common.placeholder.into(),
            multiple: false,
            leaves_only: false,
            required: false,
            disabled: false,
            width: 240.,
        }
    }
}

impl TreeSelect {
    setters! {
        /// Show checkboxes and choose any number of last nodes. A branch checks all below it.
        flag multiple;
        /// Choose only nodes without children. A branch opens instead.
        flag leaves_only;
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

/// The last nodes at or below `key` that may change.
fn below<'a>(entries: &'a [Entry], key: &'a SharedString) -> impl Iterator<Item = &'a Entry> {
    entries
        .iter()
        .filter(move |entry| entry.leaf && !entry.disabled && entry.path.contains(key))
}

/// Check everything below `key`, or uncheck it if all of it is checked.
fn toggle(entries: &[Entry], selected: &[SharedString], key: &SharedString) -> Vec<SharedString> {
    let keys: Vec<_> = below(entries, key)
        .map(|entry| entry.key().clone())
        .collect();
    if keys.iter().all(|key| selected.contains(key)) {
        return selected
            .iter()
            .filter(|key| !keys.contains(key))
            .cloned()
            .collect();
    }
    let added = keys.into_iter().filter(|key| !selected.contains(key));
    selected.iter().cloned().chain(added).collect()
}

/// How many of the last nodes below each node are checked: none, some or all.
fn checks(entries: &[Entry], selected: &[SharedString]) -> HashMap<SharedString, CheckboxState> {
    let mut counts: HashMap<&SharedString, (usize, usize)> = HashMap::new();
    for entry in entries.iter().filter(|entry| entry.leaf) {
        let on = usize::from(selected.contains(entry.key()));
        for key in &entry.path {
            let count = counts.entry(key).or_default();
            *count = (count.0 + on, count.1 + 1);
        }
    }
    counts
        .into_iter()
        .map(|(key, (on, all))| {
            let state = match on {
                0 => CheckboxState::Unchecked,
                on if on == all => CheckboxState::Checked,
                _ => CheckboxState::Indeterminate,
            };
            (key.clone(), state)
        })
        .collect()
}

impl RenderOnce for TreeSelect {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (ui, nodes, selected, change) = (self.ui, self.nodes, self.selected, self.change);
        let (multiple, leaves) = (self.multiple, self.leaves_only || self.multiple);
        let clear = (!self.required).then(|| {
            let change = change.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| change(&[], window, cx)) as _
        });
        let field = Field {
            ui,
            id: self.id.clone(),
            label: self.label.clone(),
            text: names(&nodes, &selected, crate::locale().separator),
            placeholder: self.placeholder,
            width: self.width,
            disabled: self.disabled,
            clear,
            opened: Rc::new(|_, _| ()),
        };
        // The branches around the choice are open at first.
        let opened = window.use_keyed_state((self.id.clone(), "branches"), cx, |_, _| {
            entries(&nodes)
                .into_iter()
                .filter(|entry| selected.contains(entry.key()))
                .flat_map(|mut entry| {
                    entry.path.pop();
                    entry.path
                })
                .collect::<Vec<_>>()
        });
        let focus = window.use_keyed_state((self.id, "tree"), cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone();
        field.draw(
            move |close, _, cx| {
                let entries = Rc::new(entries(&nodes));
                let choices = entries
                    .iter()
                    .filter(|entry| entry.leaf || !leaves)
                    .map(|entry| {
                        Choice::new(entry.key().clone(), entry.key().clone(), entry.text.clone())
                            .disabled(entry.disabled)
                    });
                let found = choices.collect();
                let checks = multiple.then(|| checks(&entries, &selected));
                let flip: Handler<SharedString> = {
                    let opened = opened.clone();
                    Rc::new(move |key, _, cx| {
                        opened.update(cx, |open, cx| {
                            match open.iter().position(|open| open == key) {
                                Some(at) => drop(open.remove(at)),
                                None => open.push(key.clone()),
                            }
                            cx.notify();
                        });
                    })
                };
                let choose: Handler<SharedString> = {
                    let (selected, entries) = (selected.clone(), entries.clone());
                    let flip = flip.clone();
                    Rc::new(move |key, window, cx| {
                        let Some(entry) = entries.iter().find(|entry| entry.key() == key) else {
                            return;
                        };
                        if entry.disabled {
                            return;
                        }
                        if multiple {
                            return change(&toggle(&entries, &selected, key), window, cx);
                        }
                        if leaves && !entry.leaf {
                            return flip(key, window, cx);
                        }
                        close(window, cx);
                        change(std::slice::from_ref(key), window, cx);
                    })
                };
                let open = opened.read(cx).clone();
                let (pick, turn) = (choose.clone(), flip);
                let tree = ui
                    .tree(
                        "tree",
                        self.label,
                        nodes,
                        &open,
                        move |key, window, cx| turn(key, window, cx),
                        move |key, window, cx| pick(key, window, cx),
                    )
                    .hide_guides()
                    .height(HEIGHT)
                    .roving(&focus);
                let tree = match checks {
                    Some(checks) => tree.checks(checks),
                    None => tree.selected(selected.first().cloned()),
                };
                let width = px(self.width.max(PANEL));
                Panel {
                    browse: div().p(px(2.)).child(tree).into_any_element(),
                    width,
                    results: width,
                    height: HEIGHT,
                    focus,
                    found,
                    selected,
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
    fn a_branch_checks_and_unchecks_everything_below_it() {
        let nodes = places();
        let entries = entries(&nodes);
        let one = toggle(&entries, &[], &"wz".into());
        assert_eq!(one, ["wz"]);
        let states = checks(&entries, &one);
        assert_eq!(
            states[&SharedString::from("sz")],
            CheckboxState::Indeterminate
        );
        assert_eq!(states[&SharedString::from("wz")], CheckboxState::Checked);
        let all = toggle(&entries, &one, &"js".into());
        assert_eq!(all, ["wz", "gs", "nj"]);
        assert_eq!(toggle(&entries, &all, &"sz".into()), ["nj"]);
        assert!(toggle(&entries, &[], &"zj".into()).is_empty(), "disabled");
    }
}
