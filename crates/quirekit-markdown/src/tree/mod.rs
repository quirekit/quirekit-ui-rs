//! Immutable syntax trees and what an edit leaves usable of them.

mod data;
mod fragment;
mod group;
mod node;

use std::sync::Arc;

pub(crate) use data::{Block, Child, Content, Inline, Item, filter_bit};
pub use fragment::{Change, TreeFragment};
pub(crate) use group::{balance, last_item};
pub use node::{BlockId, Children, Node};

use crate::{NodeKind, reference::Labels};

/// The syntax tree of one document. Cloning is cheap, and trees of successive
/// versions share the blocks that did not change.
#[derive(Clone, Debug)]
pub struct Tree {
    pub(crate) root: Arc<Block>,
    /// The labels the links inside were resolved against.
    pub(crate) labels: Option<Arc<Labels>>,
    /// Whether the parse reached the end of the document.
    pub(crate) complete: bool,
}

impl Tree {
    /// The document node.
    pub fn root(&self) -> Node<'_> {
        Node::root(&self.root)
    }

    /// The length of the text covered, in UTF-16 units.
    pub fn len(&self) -> usize {
        self.root.length as usize
    }

    pub fn is_empty(&self) -> bool {
        self.root.length == 0
    }

    /// Whether the whole document was parsed. A parse that was stopped covers
    /// only its beginning, and its links are not resolved yet.
    pub fn is_complete(&self) -> bool {
        self.complete
    }

    /// The nodes around `position`, from the document down to the innermost
    /// one. Between two nodes the one after the position is taken.
    pub fn path_at(&self, position: usize) -> Vec<Node<'_>> {
        let mut path = vec![self.root()];
        while let Some(next) = path[path.len() - 1].child_around(position) {
            path.push(next);
        }
        path
    }

    /// Visits every node in document order. `enter` returns whether to visit
    /// the node's children.
    pub fn walk<'a>(&'a self, mut enter: impl FnMut(Node<'a>) -> bool) {
        let mut pending = vec![self.root()];
        let mut children = Vec::new();
        while let Some(node) = pending.pop() {
            if enter(node) {
                children.extend(node.children());
                pending.extend(children.drain(..).rev());
            }
        }
    }
}

/// Trees are equal when their nodes are, however those are stored.
impl PartialEq for Tree {
    fn eq(&self, other: &Self) -> bool {
        fn nodes(tree: &Tree) -> Vec<(NodeKind, usize, usize)> {
            let mut nodes = Vec::new();
            tree.walk(|node| {
                nodes.push((node.kind(), node.from(), node.to()));
                true
            });
            nodes
        }
        Arc::ptr_eq(&self.root, &other.root) || nodes(self) == nodes(other)
    }
}
