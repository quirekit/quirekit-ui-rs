use super::Tree;

/// Replaces `from_a..to_a` of the old text with what is now at `from_b..to_b`
/// of the new text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Change {
    pub from_a: usize,
    pub to_a: usize,
    pub from_b: usize,
    pub to_b: usize,
}

/// A stretch of the current text that is unchanged since `tree` was parsed.
#[derive(Clone, Debug)]
pub struct TreeFragment {
    pub(crate) from: usize,
    /// One past the end of the document when that is unchanged too.
    pub(crate) to: usize,
    pub(crate) tree: Tree,
    /// What to add to a position in the current text to get one in the tree.
    pub(crate) offset: isize,
}

impl TreeFragment {
    /// The fragments to reuse after parsing `tree`. When that parse was
    /// stopped, those of `earlier` that lie beyond it are kept.
    pub fn add_tree(tree: &Tree, earlier: &[TreeFragment]) -> Vec<TreeFragment> {
        let to = tree.len() + usize::from(tree.complete);
        let mut result = vec![TreeFragment {
            from: 0,
            to,
            tree: tree.clone(),
            offset: 0,
        }];
        if !tree.complete {
            result.extend(earlier.iter().filter(|old| old.to > to).cloned());
        }
        result
    }

    /// Cuts out what `changes` touched. They are ordered, do not overlap, and
    /// their `a` positions are in the text the fragments describe.
    pub fn apply_changes(fragments: &[TreeFragment], changes: &[Change]) -> Vec<TreeFragment> {
        if changes.is_empty() {
            return fragments.to_vec();
        }
        let mut result = Vec::with_capacity(fragments.len() + changes.len());
        let (mut first, mut position, mut shift) = (0, 0, 0isize);
        for at in 0..=changes.len() {
            let change = changes.get(at);
            let next = change.map_or(usize::MAX, |change| change.from_a);
            while let Some(fragment) = fragments.get(first)
                && fragment.from < next
            {
                let from = fragment.from.max(position);
                let to = fragment.to.min(next);
                if from < to {
                    result.push(TreeFragment {
                        from: from.wrapping_add_signed(-shift),
                        to: to.wrapping_add_signed(-shift),
                        tree: fragment.tree.clone(),
                        offset: fragment.offset + shift,
                    });
                }
                if fragment.to > next {
                    break;
                }
                first += 1;
            }
            if let Some(change) = change {
                position = change.to_a;
                shift = change.to_a as isize - change.to_b as isize;
            }
        }
        result
    }
}
