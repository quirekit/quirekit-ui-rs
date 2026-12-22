//! What blocks say about each other: link definitions and footnotes. They are
//! kept per top-level block, so that a change in one only looks at the others'
//! notes.

use std::{collections::HashMap, sync::Arc};

use super::{
    Destination,
    inline::{definition, used_label},
};
use crate::{Node, NodeKind};

/// The definitions and uses in one top-level block. Positions are relative to
/// its start.
#[derive(Default)]
pub(super) struct Facts {
    definitions: Vec<(String, Arc<Destination>)>,
    links: Vec<String>,
    notes: Vec<Note>,
}

enum Note {
    Reference { label: String, at: usize },
    Definition { label: String, at: usize },
    Inline { at: usize },
}

/// What the uses in one block mean in the whole document.
#[derive(PartialEq, Default, Clone)]
pub(super) struct Resolved {
    pub links: HashMap<String, Arc<Destination>>,
    /// The numbers of footnotes by the position they are used or defined at.
    pub notes: HashMap<usize, u32>,
}

impl Facts {
    pub fn of(block: Node, text: &[u16]) -> Facts {
        let mut facts = Facts::default();
        facts.collect(block, block.from(), text);
        facts
    }

    fn collect(&mut self, node: Node, base: usize, text: &[u16]) {
        let at = node.from() - base;
        let footnote = || {
            let label = node.child(NodeKind::FootnoteLabel)?;
            Some(
                String::from_utf16_lossy(&text[label.range()])
                    .to_lowercase()
                    .to_uppercase(),
            )
        };
        match node.kind() {
            NodeKind::LinkReference => {
                self.definitions.extend(definition(node, text));
                return;
            }
            NodeKind::Link | NodeKind::Image => {
                self.links.extend(used_label(node, text));
            }
            NodeKind::FootnoteReference => {
                let label = footnote();
                self.notes
                    .extend(label.map(|label| Note::Reference { label, at }));
                return;
            }
            NodeKind::FootnoteDefinition => {
                let label = footnote();
                self.notes
                    .extend(label.map(|label| Note::Definition { label, at }));
            }
            NodeKind::InlineFootnote => self.notes.push(Note::Inline { at }),
            _ => {}
        }
        for child in node.children() {
            self.collect(child, base, text);
        }
    }
}

/// Resolves the uses in each of `blocks`. The first definition of a label
/// counts, and footnotes are numbered in the order of their first use.
pub(super) fn resolve<'a>(blocks: impl Iterator<Item = &'a Facts> + Clone) -> Vec<Resolved> {
    let mut links = HashMap::new();
    let mut defined = HashMap::new();
    for (index, facts) in blocks.clone().enumerate() {
        for (label, destination) in &facts.definitions {
            links.entry(label).or_insert(destination);
        }
        for note in &facts.notes {
            if let Note::Definition { label, at } = note {
                defined.entry(label).or_insert((index, *at));
            }
        }
    }
    let (mut numbers, mut last) = (HashMap::new(), 0);
    let mut next = || {
        last += 1;
        last
    };
    let mut resolved: Vec<Resolved> = blocks
        .clone()
        .map(|facts| {
            let used = facts.links.iter();
            let found = used.filter_map(|label| {
                let destination = links.get(label)?;
                Some((label.clone(), Arc::clone(destination)))
            });
            Resolved {
                links: found.collect(),
                notes: HashMap::new(),
            }
        })
        .collect();
    for (index, facts) in blocks.enumerate() {
        for note in &facts.notes {
            let (at, number) = match note {
                Note::Inline { at } => (*at, next()),
                Note::Reference { label, at } if defined.contains_key(label) => {
                    (*at, *numbers.entry(label).or_insert_with(&mut next))
                }
                _ => continue,
            };
            resolved[index].notes.insert(at, number);
        }
    }
    for (label, (index, at)) in defined {
        if let Some(number) = numbers.get(label) {
            resolved[index].notes.insert(at, *number);
        }
    }
    resolved
}
