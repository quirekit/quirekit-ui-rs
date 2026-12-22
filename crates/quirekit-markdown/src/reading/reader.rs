use std::{sync::Arc, time::Duration};

use super::{
    ReadBlock,
    ending::Ending,
    facts::{Facts, Resolved, resolve},
    inline::Context,
};
use crate::{BlockId, MarkdownStream, Parser, Tree};

/// A document to show, kept up to date while its text arrives or changes.
/// Blocks that still read the same keep their `Arc`.
#[derive(Default)]
pub struct Reader {
    stream: MarkdownStream,
    entries: Vec<Entry>,
    blocks: Vec<Arc<ReadBlock>>,
    /// Whether more text is expected.
    open: bool,
    stale: bool,
}

/// One top-level block of the syntax tree.
struct Entry {
    id: Option<BlockId>,
    facts: Facts,
    resolved: Resolved,
    block: Option<Arc<ReadBlock>>,
}

impl Reader {
    pub fn new(parser: Parser) -> Reader {
        Reader {
            stream: MarkdownStream::new(parser),
            ..Reader::default()
        }
    }

    pub fn stream(&self) -> &MarkdownStream {
        &self.stream
    }

    pub fn append(&mut self, chunk: &str) {
        self.stream.append(chunk);
        self.stale |= self.stream.is_pending();
    }

    /// Makes `content` the document; see [`MarkdownStream::update`].
    pub fn update(&mut self, content: &str) {
        self.stream.update(content);
        self.stale |= self.stream.is_pending();
    }

    /// Says whether more text is expected. Until then, syntax that has only
    /// begun at the end of the text is shown as if it were complete, or held
    /// back while it may still turn into something else.
    pub fn set_open(&mut self, open: bool) {
        self.stale |= self.open != open;
        self.open = open;
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// The blocks to show, as of the last finished [`advance`](Self::advance).
    pub fn blocks(&self) -> &[Arc<ReadBlock>] {
        &self.blocks
    }

    /// Whether `advance` has work left.
    pub fn is_stale(&self) -> bool {
        self.stale
    }

    /// Parses for about this long. Returns whether the blocks are up to date.
    pub fn advance(&mut self, budget: Duration) -> bool {
        if !self.stale {
            return true;
        }
        if !self.stream.advance(budget) {
            return false;
        }
        self.stale = false;
        let entries = std::mem::take(&mut self.entries);
        let ending = self
            .open
            .then(|| Ending::of(self.stream.text(), self.stream.tree()));
        self.entries = match ending {
            Some(ending) if ending != Ending::none(self.stream.text()) => {
                let read = |text: &[u16], tree: &Tree| read(entries, text, tree);
                self.stream.with_ending(ending.keep, &ending.add, read)
            }
            _ => read(entries, self.stream.text(), self.stream.tree()),
        };
        self.blocks = self
            .entries
            .iter()
            .filter_map(|entry| entry.block.clone())
            .collect();
        true
    }
}

/// Reads `tree`, taking what did not change from `old`.
fn read(old: Vec<Entry>, text: &[u16], tree: &Tree) -> Vec<Entry> {
    let nodes: Vec<_> = tree.root().children().collect();
    let ids: Vec<_> = nodes.iter().map(|node| node.block_id()).collect();
    let same = |(entry, id): &(&Entry, &Option<BlockId>)| id.is_some() && entry.id == **id;
    let first = old.iter().zip(&ids).take_while(same).count();
    let rest = old[first..].iter().rev().zip(ids[first..].iter().rev());
    let last = rest.take_while(same).count();
    let end = nodes.len() - last;
    let mut kept: Vec<Option<Entry>> = old.into_iter().map(Some).collect();
    let old_end = kept.len() - last;

    // Text before a change may read as before even where its block is new.
    let mut entries: Vec<Entry> = Vec::with_capacity(nodes.len());
    let mut again = vec![false; nodes.len()];
    for (index, node) in nodes.iter().enumerate() {
        let known = match index {
            _ if index < first => kept[index].take(),
            _ if index >= end => kept[index - end + old_end].take(),
            _ => None,
        };
        entries.push(known.unwrap_or_else(|| {
            again[index] = true;
            let before = kept.get_mut(index).filter(|_| index < old_end);
            Entry {
                id: ids[index].clone(),
                facts: Facts::of(*node, text),
                resolved: Resolved::default(),
                block: before.and_then(Option::take).and_then(|entry| entry.block),
            }
        }));
    }
    let resolved = resolve(entries.iter().map(|entry| &entry.facts));
    for (index, (entry, resolved)) in entries.iter_mut().zip(resolved).enumerate() {
        if !again[index] && entry.resolved == resolved {
            continue;
        }
        entry.resolved = resolved;
        let context = Context {
            text,
            base: nodes[index].from(),
            resolved: &entry.resolved,
        };
        let block = context.block(nodes[index]);
        if block.as_ref() != entry.block.as_deref() {
            entry.block = block.map(Arc::new);
        }
    }
    entries
}
