//! Fields that choose from nested nodes, shown level by level or as a tree.
mod cascader;
mod field;
mod tree;

pub use cascader::Cascader;
pub use tree::TreeSelect;

use crate::TreeNode;
use gpui_kit::{App, SharedString, Window};
use std::rc::Rc;

/// Reports the chosen keys. The host keeps them.
type Change = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// A node with everything above it.
struct Entry {
    /// Keys from the top, ending with this node.
    path: Vec<SharedString>,
    /// The names of `path`, joined for display and search.
    text: SharedString,
    leaf: bool,
    /// A node inside a disabled branch is disabled as well.
    disabled: bool,
}

impl Entry {
    fn key(&self) -> &SharedString {
        &self.path[self.path.len() - 1]
    }
}

/// Every node in reading order.
fn entries(nodes: &[TreeNode]) -> Vec<Entry> {
    fn walk(
        nodes: &[TreeNode],
        above: Option<(&[SharedString], &str, bool)>,
        out: &mut Vec<Entry>,
    ) {
        let (keys, names, disabled) = above.unwrap_or((&[], "", false));
        for node in nodes {
            let mut path = keys.to_vec();
            path.push(node.key.clone());
            let text = match names {
                "" => node.label.to_string(),
                _ => format!("{names} / {}", node.label),
            };
            let disabled = disabled || node.disabled;
            out.push(Entry {
                path: path.clone(),
                text: text.clone().into(),
                leaf: node.children.is_empty(),
                disabled,
            });
            walk(&node.children, Some((&path, &text, disabled)), out);
        }
    }
    let mut out = Vec::new();
    walk(nodes, None, &mut out);
    out
}

/// The node with this key, wherever it is.
fn find<'a>(nodes: &'a [TreeNode], key: &SharedString) -> Option<&'a TreeNode> {
    nodes.iter().find_map(|node| {
        if node.key == *key {
            return Some(node);
        }
        find(&node.children, key)
    })
}

/// The names of `keys`. A key without a node keeps its own text.
fn names(nodes: &[TreeNode], keys: &[SharedString], between: &str) -> String {
    let names: Vec<&str> = keys
        .iter()
        .map(|key| find(nodes, key).map_or(key.as_ref(), |node| node.label.as_ref()))
        .collect();
    names.join(between)
}

#[cfg(test)]
pub(super) fn places() -> Rc<[TreeNode]> {
    [
        TreeNode::new("js", "江苏").children([
            TreeNode::new("sz", "苏州")
                .children([TreeNode::new("gs", "姑苏区"), TreeNode::new("wz", "吴中区")]),
            TreeNode::new("nj", "南京"),
        ]),
        TreeNode::new("zj", "浙江")
            .disabled(true)
            .children([TreeNode::new("hz", "杭州")]),
    ]
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_know_their_path_and_inherit_disabled() {
        let nodes = places();
        let entries = entries(&nodes);
        let wz = entries.iter().find(|entry| entry.key() == "wz").unwrap();
        assert_eq!(wz.text, "江苏 / 苏州 / 吴中区");
        assert!(wz.leaf && !wz.disabled);
        let hz = entries.iter().find(|entry| entry.key() == "hz").unwrap();
        assert!(hz.disabled);
        assert_eq!(
            names(&nodes, &["nj".into(), "gone".into()], "、"),
            "南京、gone"
        );
    }
}
