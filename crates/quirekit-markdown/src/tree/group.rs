//! Groups long runs of siblings, so that a document of any length is updated
//! by replacing the few groups around the edit.

use std::sync::Arc;

use super::data::{Block, Child, Item};
use crate::NodeKind;

const GROUP: usize = 16;
const MOST: usize = 2 * GROUP;

fn height(child: &Child) -> u32 {
    let mut height = 0;
    let mut item = &child.item;
    while let Item::Block(block) = item
        && block.kind == NodeKind::Group
        && let Some(first) = block.children().first()
    {
        height += 1;
        item = &first.item;
    }
    height
}

fn group(context: u64, children: &[Child]) -> Child {
    let from = children[0].from;
    let to = children.last().map_or(from, Child::to);
    let mut read = 0;
    let children: Vec<Child> = children
        .iter()
        .map(|child| {
            let at = child.from - from;
            if let Item::Block(block) = &child.item {
                read = read.max(at + block.read);
            }
            Child {
                from: at,
                item: child.item.clone(),
            }
        })
        .collect();
    Child {
        from,
        item: Item::Block(Block::nested(
            NodeKind::Group,
            to - from,
            read.max(to - from),
            context,
            children,
        )),
    }
}

/// Leaves the order of the children and the groups already there unchanged.
/// Only runs of smaller items next to each other are put into new groups.
pub(crate) fn balance(context: u64, mut children: Vec<Child>) -> Vec<Child> {
    let mut level = 0;
    while children.len() > MOST {
        let mut result: Vec<Child> = Vec::with_capacity(children.len() / GROUP + MOST);
        let mut start = 0;
        while start < children.len() {
            let tall = height(&children[start]) > level;
            let end = children[start..]
                .iter()
                .position(|child| (height(child) > level) != tall)
                .map_or(children.len(), |count| start + count);
            let run = &children[start..end];
            if tall || run.len() < GROUP {
                result.extend_from_slice(run);
            } else {
                let groups = run.len() / GROUP;
                let size = run.len().div_ceil(groups).max(GROUP);
                result.extend(run.chunks(size).map(|chunk| group(context, chunk)));
            }
            start = end;
        }
        level += 1;
        children = result;
    }
    children
}

/// The last item a group ends with, inside nested groups.
pub(crate) fn last_item(block: &Arc<Block>) -> Option<&Item> {
    let mut block = block;
    loop {
        match &block.children().last()?.item {
            Item::Block(inner) if inner.kind == NodeKind::Group => block = inner,
            item => return Some(item),
        }
    }
}
