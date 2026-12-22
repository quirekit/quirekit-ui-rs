use std::{fmt, ops::Range, sync::Arc};

use super::data::{Block, Child, Content, Inline, Item};
use crate::NodeKind;

/// One node of a [`Tree`](crate::Tree), with its place in the document.
#[derive(Clone, Copy)]
pub struct Node<'a> {
    from: u32,
    source: Source<'a>,
}

#[derive(Clone, Copy)]
enum Source<'a> {
    Token {
        kind: NodeKind,
        length: u32,
    },
    Block(&'a Arc<Block>),
    /// `index` points into `inline`; `from` of the node is the block's.
    Inline {
        inline: &'a [Inline],
        index: u32,
    },
}

/// Identifies a block across versions of a document: as long as an edit leaves
/// a block alone, its id stays equal, wherever the block moves.
#[derive(Clone)]
pub struct BlockId(Arc<Block>);

impl PartialEq for BlockId {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for BlockId {}

impl fmt::Debug for BlockId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "BlockId({:p})", Arc::as_ptr(&self.0))
    }
}

impl<'a> Node<'a> {
    pub(super) fn root(block: &'a Arc<Block>) -> Self {
        Node {
            from: 0,
            source: Source::Block(block),
        }
    }

    pub fn kind(&self) -> NodeKind {
        match self.source {
            Source::Token { kind, .. } => kind,
            Source::Block(block) => block.kind,
            Source::Inline { inline, index } => inline[index as usize].kind,
        }
    }

    pub fn from(&self) -> usize {
        match self.source {
            Source::Inline { inline, index } => (self.from + inline[index as usize].from) as usize,
            _ => self.from as usize,
        }
    }

    pub fn to(&self) -> usize {
        match self.source {
            Source::Token { length, .. } => (self.from + length) as usize,
            Source::Block(block) => (self.from + block.length) as usize,
            Source::Inline { inline, index } => (self.from + inline[index as usize].to) as usize,
        }
    }

    pub fn range(&self) -> Range<usize> {
        self.from()..self.to()
    }

    /// The block's identity, or `None` inside inline content and for markup.
    pub fn block_id(&self) -> Option<BlockId> {
        match self.source {
            Source::Block(block) => Some(BlockId(block.clone())),
            _ => None,
        }
    }

    pub fn children(&self) -> Children<'a> {
        Children(match self.source {
            Source::Token { .. } => Rest::Inline {
                from: 0,
                inline: &[],
                index: 0,
                end: 0,
            },
            Source::Block(block) => match &block.content {
                Content::Leaf { inline, .. } => Rest::Inline {
                    from: self.from,
                    inline,
                    index: 0,
                    end: inline.len() as u32,
                },
                Content::Nested { children, .. } => Rest::Nested(vec![(self.from, children)]),
            },
            Source::Inline { inline, index } => Rest::Inline {
                from: self.from,
                inline,
                index: index + 1,
                end: inline[index as usize].end,
            },
        })
    }

    /// The first child of this kind.
    pub fn child(&self, kind: NodeKind) -> Option<Node<'a>> {
        self.children().find(|node| node.kind() == kind)
    }

    pub fn children_of(&self, kind: NodeKind) -> impl Iterator<Item = Node<'a>> {
        self.children().filter(move |node| node.kind() == kind)
    }

    /// The child that contains `position`; between two of them, the later one.
    pub(super) fn child_around(&self, position: usize) -> Option<Node<'a>> {
        let Source::Block(block) = self.source else {
            return around(self.children(), position);
        };
        let Content::Nested { children, .. } = &block.content else {
            return around(self.children(), position);
        };
        let (mut base, mut children) = (self.from, children);
        loop {
            let local = u32::try_from(position).ok()?.checked_sub(base)?;
            let next = children.partition_point(|child| child.from <= local);
            let mut found = children[..next].iter().rev().take(2);
            let child = found.find(|child| child.to() >= local)?;
            match &child.item {
                Item::Block(block) if block.kind == NodeKind::Group => {
                    base += child.from;
                    children = match &block.content {
                        Content::Nested { children, .. } => children,
                        Content::Leaf { .. } => return None,
                    };
                }
                _ => return Some(Node::child_of(base, child)),
            }
        }
    }

    fn child_of(base: u32, child: &'a Child) -> Self {
        Node {
            from: base + child.from,
            source: match &child.item {
                Item::Token { kind, length } => Source::Token {
                    kind: *kind,
                    length: *length,
                },
                Item::Block(block) => Source::Block(block),
            },
        }
    }
}

fn around<'a>(children: Children<'a>, position: usize) -> Option<Node<'a>> {
    children
        .take_while(|node| node.from() <= position)
        .filter(|node| node.to() >= position)
        .last()
}

impl fmt::Debug for Node<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}[{}..{}]", self.kind().name(), self.from(), self.to())
    }
}

/// The children of a node, in document order.
pub struct Children<'a>(Rest<'a>);

enum Rest<'a> {
    Inline {
        from: u32,
        inline: &'a [Inline],
        index: u32,
        end: u32,
    },
    /// What is left of the block and of the groups being visited.
    Nested(Vec<(u32, &'a [Child])>),
}

impl<'a> Iterator for Children<'a> {
    type Item = Node<'a>;

    fn next(&mut self) -> Option<Node<'a>> {
        match &mut self.0 {
            Rest::Inline {
                from,
                inline,
                index,
                end,
            } => {
                if index >= end {
                    return None;
                }
                let node = Node {
                    from: *from,
                    source: Source::Inline {
                        inline,
                        index: *index,
                    },
                };
                *index = inline[*index as usize].end;
                Some(node)
            }
            Rest::Nested(levels) => loop {
                let (base, children) = levels.last_mut()?;
                let base = *base;
                let Some((child, rest)) = children.split_first() else {
                    levels.pop();
                    continue;
                };
                *children = rest;
                match &child.item {
                    Item::Block(block) if block.kind == NodeKind::Group => {
                        levels.push((base + child.from, block.children()));
                    }
                    _ => return Some(Node::child_of(base, child)),
                }
            },
        }
    }
}
