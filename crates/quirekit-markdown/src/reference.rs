//! Link references. `[text]` is a link only when its label is defined, and a
//! definition may come anywhere, so blocks remember the labels they looked up
//! and only those are parsed again when a definition appears or goes.

use std::{
    hash::{DefaultHasher, Hash, Hasher},
    sync::Arc,
};

use crate::{
    NodeKind,
    text::is_space,
    tree::{Block, Change, Content, Item, filter_bit},
};

/// The longest label that can be defined.
pub(crate) const LONGEST_LABEL: usize = 999;

/// The normalized form two matching labels share: runs of white space become
/// one space, and letter case is ignored.
pub fn normalize_label(label: &[u16]) -> String {
    let mut spaced = Vec::with_capacity(label.len());
    for &unit in label {
        if !is_space(unit) {
            spaced.push(unit);
        } else if spaced.last() != Some(&0x20) {
            spaced.push(0x20);
        }
    }
    let text = String::from_utf16_lossy(&spaced);
    let text = text.strip_prefix(' ').unwrap_or(&text);
    let text = text.strip_suffix(' ').unwrap_or(text);
    text.to_lowercase().to_uppercase()
}

pub(crate) fn label_hash(label: &[u16]) -> u64 {
    let mut hasher = DefaultHasher::new();
    normalize_label(label).hash(&mut hasher);
    hasher.finish()
}

/// The labels a document defines, as sorted hashes.
#[derive(PartialEq, Eq, Default, Debug)]
pub(crate) struct Labels(Vec<u64>);

impl Labels {
    pub fn contains(&self, label: u64) -> bool {
        self.0.binary_search(&label).is_ok()
    }

    pub fn of(root: &Block) -> Labels {
        fn collect(block: &Block, into: &mut Vec<u64>) {
            match &block.content {
                Content::Leaf { labels, .. } => into.extend_from_slice(labels),
                Content::Nested { children, .. } => {
                    for child in children {
                        if let Item::Block(block) = &child.item
                            && block.defines
                        {
                            collect(block, into);
                        }
                    }
                }
            }
        }
        let mut labels = Vec::new();
        if root.defines {
            collect(root, &mut labels);
        }
        labels.sort_unstable();
        labels.dedup();
        Labels(labels)
    }

    /// The labels defined in only one of the two.
    fn changed(&self, other: &Labels) -> Vec<u64> {
        let only = |a: &Labels, b: &Labels| -> Vec<u64> {
            a.0.iter()
                .copied()
                .filter(|&label| !b.contains(label))
                .collect()
        };
        let mut result = only(self, other);
        result.extend(only(other, self));
        result.sort_unstable();
        result
    }
}

/// The blocks to parse again now that `after` labels are defined instead of
/// `before`, as changes that replace each block by itself.
pub(crate) fn affected(root: &Arc<Block>, before: &Labels, after: &Labels) -> Vec<Change> {
    fn visit(block: &Block, from: u32, changed: &[u64], filter: u64, into: &mut Vec<Change>) {
        if block.references & filter == 0 || block.kind == NodeKind::LinkReference {
            return;
        }
        match &block.content {
            Content::Leaf { labels, .. } => {
                if labels
                    .iter()
                    .any(|label| changed.binary_search(label).is_ok())
                {
                    let (from, to) = (from as usize, (from + block.length) as usize);
                    into.push(Change {
                        from_a: from,
                        to_a: to,
                        from_b: from,
                        to_b: to,
                    });
                }
            }
            Content::Nested { children, .. } => {
                for child in children {
                    if let Item::Block(block) = &child.item {
                        visit(block, from + child.from, changed, filter, into);
                    }
                }
            }
        }
    }
    let changed = before.changed(after);
    let filter = changed
        .iter()
        .fold(0, |bits, &label| bits | filter_bit(label));
    let mut result = Vec::new();
    visit(root, 0, &changed, filter, &mut result);
    result
}
