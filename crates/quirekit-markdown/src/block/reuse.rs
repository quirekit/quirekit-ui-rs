//! Taking over unchanged blocks from an earlier tree.

use std::sync::Arc;

use super::BlockContext;
use crate::{
    NodeKind,
    tree::{Block, Child, Item, TreeFragment, last_item},
};

/// The earlier trees, in the order of the text they still describe.
pub(crate) struct Reuse {
    fragments: Vec<TreeFragment>,
    at: usize,
}

/// A place among the children of a container or of a group in it.
struct Level<'a> {
    /// Where the container starts in the earlier document.
    base: usize,
    children: &'a [Child],
    at: usize,
}

impl Reuse {
    pub fn new(fragments: Vec<TreeFragment>) -> Reuse {
        Reuse { fragments, at: 0 }
    }
}

/// Finds the first block at or after `position` that was parsed in `context`.
fn find(root: &Arc<Block>, position: usize, context: u64) -> Option<Vec<Level<'_>>> {
    let mut levels: Vec<Level> = Vec::new();
    let (mut block, mut base) = (root, 0);
    loop {
        let children = block.children();
        let local = (position - base) as u32;
        let at = children.partition_point(|child| child.to() <= local);
        let child = children.get(at)?;
        // After a group come the siblings that follow it in its parent.
        if block.kind != NodeKind::Group {
            levels.clear();
        } else if let Some(parent) = levels.last_mut() {
            parent.at += 1;
        }
        levels.push(Level { base, children, at });
        let Item::Block(next) = &child.item else {
            return None;
        };
        if child.from >= local && block.context() == Some(context) {
            return Some(levels);
        }
        // A position inside a block is not where one starts, except within a
        // container that starts there too.
        block = next;
        base += child.from as usize;
        if base > position {
            return None;
        }
    }
}

impl BlockContext<'_> {
    /// Adds the blocks that start here and are unchanged, and moves past them.
    pub(super) fn take_unchanged(&mut self, reuse: &mut Reuse) -> bool {
        // The term before this line decides what it means.
        if self.state.deferred.is_some() {
            return false;
        }
        let start = self.state.line_start;
        while reuse
            .fragments
            .get(reuse.at)
            .is_some_and(|fragment| fragment.to <= start)
        {
            reuse.at += 1;
        }
        let Some(fragment) = reuse.fragments.get(reuse.at) else {
            return false;
        };
        let earlier = start.wrapping_add_signed(fragment.offset);
        // The line must have been a line before, and the first line of a
        // document is special.
        let was_line = if start == 0 {
            fragment.from == 0 && earlier == 0
        } else {
            fragment.from < start && earlier != 0
        };
        if !was_line {
            return false;
        }
        let position = earlier + self.state.line.base;
        let Some(levels) = find(&fragment.tree.root, position, self.top().context) else {
            return false;
        };
        let until = fragment.to.wrapping_add_signed(fragment.offset);
        self.take(levels, earlier, until, fragment.offset)
    }

    /// Adds blocks from `levels` on as long as all they depended on lies
    /// before `until`, a position in the earlier document like all others
    /// here. `offset` leads there from the current one.
    fn take(
        &mut self,
        mut levels: Vec<Level<'_>>,
        line_start: usize,
        until: usize,
        offset: isize,
    ) -> bool {
        let line_end = line_start + self.state.line.text.len();
        let parent = self.top().from;
        let before = self.top().children.len();
        let (mut taken, mut end, mut read) = (before, line_start, 0);
        while let Some(level) = levels.last_mut() {
            let Some(child) = level.children.get(level.at) else {
                levels.pop();
                continue;
            };
            level.at += 1;
            let from = level.base + child.from as usize;
            if end == line_start && from > line_end {
                break;
            }
            let item = match &child.item {
                Item::Block(block) => {
                    let fits = from + block.read as usize <= until;
                    // What is taken must end in a block, not in markup.
                    let whole = block.kind != NodeKind::Group
                        || matches!(last_item(block), Some(Item::Block(_)));
                    if !fits || !whole {
                        if block.kind != NodeKind::Group {
                            break;
                        }
                        levels.push(Level {
                            base: from,
                            children: block.children(),
                            at: 0,
                        });
                        continue;
                    }
                    read = from + block.read as usize;
                    true
                }
                Item::Token { .. } => false,
            };
            let place = from.wrapping_add_signed(-offset);
            let to = from + child.item.length() as usize;
            self.add(child.item.clone(), place);
            if item {
                taken = self.top().children.len();
                end = to;
            }
            debug_assert!(place >= parent);
        }
        let top = self.state.stack.len() - 1;
        self.state.stack[top].children.truncate(taken);
        if taken == before {
            return false;
        }
        let state = &mut *self.state;
        state.read = state.read.max(read.wrapping_add_signed(-offset));
        state.line_end = end.wrapping_add_signed(-offset);
        state.peeked = None;
        self.next_line();
        true
    }
}
