//! What a syntax tree is made of.
//!
//! Blocks are shared, immutable and positioned relative to their parent, so a
//! new tree keeps every block an edit left alone. The inline content of a
//! block is one flat array: it is always parsed as a whole, so finer sharing
//! would only cost memory.

use std::sync::Arc;

use crate::NodeKind;

/// One node of a block's inline content, in document order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Inline {
    pub kind: NodeKind,
    /// Relative to the block.
    pub from: u32,
    pub to: u32,
    /// The index after this node's last descendant.
    pub end: u32,
}

#[derive(Debug)]
pub(crate) struct Block {
    pub kind: NodeKind,
    pub length: u32,
    /// How far past the block's start the parser read before the block was
    /// complete, counting the line break or end of input it saw. The block can
    /// be reused only where all of that is unchanged.
    pub read: u32,
    /// The labels looked up inside, as a Bloom filter.
    pub references: u64,
    /// Whether link reference definitions occur inside.
    pub defines: bool,
    pub content: Content,
}

#[derive(Debug)]
pub(crate) enum Content {
    /// Inline content, with the hashes of the labels looked up for it. A link
    /// reference definition holds the hash of the label it defines.
    Leaf {
        inline: Box<[Inline]>,
        labels: Box<[u64]>,
    },
    /// Nested blocks. Those in a group belong to the group's parent.
    Nested {
        /// Identifies the chain of containers the children were parsed in.
        context: u64,
        children: Vec<Child>,
    },
}

#[derive(Clone, Debug)]
pub(crate) struct Child {
    /// Relative to the parent.
    pub from: u32,
    pub item: Item,
}

#[derive(Clone, Debug)]
pub(crate) enum Item {
    /// Markup of the parent itself, such as a list marker.
    Token {
        kind: NodeKind,
        length: u32,
    },
    Block(Arc<Block>),
}

impl Item {
    pub fn length(&self) -> u32 {
        match self {
            Item::Token { length, .. } => *length,
            Item::Block(block) => block.length,
        }
    }
}

impl Child {
    pub fn to(&self) -> u32 {
        self.from + self.item.length()
    }
}

pub(crate) fn filter_bit(label: u64) -> u64 {
    1 << (label & 63)
}

impl Block {
    pub fn leaf(
        kind: NodeKind,
        length: u32,
        read: u32,
        inline: Vec<Inline>,
        mut labels: Vec<u64>,
    ) -> Arc<Block> {
        labels.sort_unstable();
        labels.dedup();
        let defines = kind == NodeKind::LinkReference;
        Arc::new(Block {
            kind,
            length,
            read,
            references: if defines {
                0
            } else {
                labels
                    .iter()
                    .fold(0, |bits, &label| bits | filter_bit(label))
            },
            defines,
            content: Content::Leaf {
                inline: inline.into(),
                labels: labels.into(),
            },
        })
    }

    pub fn nested(
        kind: NodeKind,
        length: u32,
        read: u32,
        context: u64,
        children: Vec<Child>,
    ) -> Arc<Block> {
        let (mut references, mut defines) = (0, false);
        for child in &children {
            if let Item::Block(block) = &child.item {
                references |= block.references;
                defines |= block.defines;
            }
        }
        Arc::new(Block {
            kind,
            length,
            read,
            references,
            defines,
            content: Content::Nested { context, children },
        })
    }

    pub fn children(&self) -> &[Child] {
        match &self.content {
            Content::Nested { children, .. } => children,
            Content::Leaf { .. } => &[],
        }
    }

    pub fn context(&self) -> Option<u64> {
        match &self.content {
            Content::Nested { context, .. } => Some(*context),
            Content::Leaf { .. } => None,
        }
    }
}
