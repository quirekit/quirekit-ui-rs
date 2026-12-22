use std::sync::Arc;

use crate::{
    Syntax, Tree, TreeFragment,
    block::{BlockContext, Reuse, State},
    reference::{Labels, affected},
    tree::Block,
};

/// Text to parse, in UTF-16 units. An editor implements this for the structure
/// its document is stored in.
pub trait Source {
    fn len(&self) -> usize;

    /// Appends the text from `from` up to the next `\n` or the end.
    fn read_line(&self, from: usize, line: &mut Vec<u16>);

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Source for [u16] {
    fn len(&self) -> usize {
        self.len()
    }

    fn read_line(&self, from: usize, line: &mut Vec<u16>) {
        let rest = &self[from..];
        let end = rest.iter().position(|&unit| unit == b'\n' as u16);
        line.extend_from_slice(&rest[..end.unwrap_or(rest.len())]);
    }
}

impl Source for Vec<u16> {
    fn len(&self) -> usize {
        self.len()
    }

    fn read_line(&self, from: usize, line: &mut Vec<u16>) {
        self.as_slice().read_line(from, line);
    }
}

/// Parses Markdown into syntax trees.
#[derive(Clone, Debug, Default)]
pub struct Parser {
    syntax: Arc<Syntax>,
}

impl Parser {
    pub fn new(syntax: Syntax) -> Parser {
        Parser {
            syntax: Arc::new(syntax),
        }
    }

    pub fn syntax(&self) -> &Syntax {
        &self.syntax
    }

    /// Parses the whole text. Blocks that `fragments` show to be unchanged are
    /// taken from there; the result equals that of parsing without them.
    pub fn parse(&self, source: &dyn Source, fragments: &[TreeFragment]) -> Tree {
        let mut parse = self.start(source, fragments.to_vec());
        loop {
            if let Some(tree) = parse.advance(source) {
                return tree;
            }
        }
    }

    /// Starts a parse that can be spread over time.
    pub fn start(&self, source: &dyn Source, fragments: Vec<TreeFragment>) -> Parse {
        let labels = self
            .syntax
            .references
            .then(|| match fragments.first() {
                Some(fragment) => fragment.tree.labels.clone(),
                None => None,
            })
            .map(Option::unwrap_or_default);
        // Links in trees parsed with other labels may be wrong here.
        let fragments = fragments
            .into_iter()
            .filter(|fragment| fragment.tree.labels == labels)
            .collect();
        let mut parse = Parse {
            syntax: self.syntax.clone(),
            labels,
            state: State::new(source),
            reuse: Reuse::new(fragments),
            finished: false,
        };
        parse.context(source).begin();
        parse
    }
}

/// A parse in progress. Every call takes the same source.
pub struct Parse {
    syntax: Arc<Syntax>,
    /// The labels assumed to be defined, until the definitions are read.
    labels: Option<Arc<Labels>>,
    state: State,
    reuse: Reuse,
    finished: bool,
}

impl Parse {
    fn context<'a>(&'a mut self, source: &'a dyn Source) -> BlockContext<'a> {
        BlockContext {
            state: &mut self.state,
            source,
            syntax: &self.syntax,
            labels: self.labels.as_deref(),
        }
    }

    /// Parses one more block. Returns the tree once the document is complete.
    ///
    /// # Panics
    ///
    /// When called again after that.
    pub fn advance(&mut self, source: &dyn Source) -> Option<Tree> {
        assert!(!self.finished, "the parse is finished");
        let mut context = BlockContext {
            state: &mut self.state,
            source,
            syntax: &self.syntax,
            labels: self.labels.as_deref(),
        };
        let root = context.advance(&mut self.reuse)?;
        self.resolve(root, source)
    }

    /// Up to where blocks are parsed. After reading definitions that change
    /// earlier links, the position starts over.
    pub fn position(&self) -> usize {
        self.state.position()
    }

    /// Ends the parse and returns the tree of the part done so far. Use it
    /// with [`TreeFragment::add_tree`] to go on later, or after an edit.
    pub fn stop(mut self, source: &dyn Source) -> Tree {
        Tree {
            root: self.context(source).stop(),
            labels: self.labels,
            complete: false,
        }
    }

    /// Finishes the tree if its links were read with the right labels, and
    /// goes back to the blocks where they were not.
    fn resolve(&mut self, root: Arc<Block>, source: &dyn Source) -> Option<Tree> {
        let changes = match &self.labels {
            None => Vec::new(),
            Some(assumed) => {
                let labels = Labels::of(&root);
                if labels == **assumed {
                    Vec::new()
                } else {
                    let changes = affected(&root, assumed, &labels);
                    self.labels = Some(Arc::new(labels));
                    changes
                }
            }
        };
        let tree = Tree {
            root,
            labels: self.labels.clone(),
            complete: true,
        };
        if changes.is_empty() {
            self.finished = true;
            return Some(tree);
        }
        let fragments = TreeFragment::add_tree(&tree, &[]);
        let fragments = TreeFragment::apply_changes(&fragments, &changes);
        self.reuse = Reuse::new(fragments);
        self.state = State::new(source);
        self.context(source).begin();
        None
    }
}
