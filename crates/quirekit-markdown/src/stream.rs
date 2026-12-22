use std::ops::Range;
// The clock of the standard library, or of the browser.
use web_time::{Duration, Instant};

use crate::{Change, Parse, Parser, Tree, TreeFragment};

/// A document that keeps its syntax tree up to date while text is added, as an
/// answer arrives, or edited anywhere.
///
/// Line breaks become `\n`; all positions are in the text after that.
pub struct MarkdownStream {
    parser: Parser,
    text: Vec<u16>,
    /// Whether the text added last ended with `\r`, which `\n` may complete.
    after_return: bool,
    tree: Tree,
    fragments: Vec<TreeFragment>,
    parse: Option<Parse>,
    /// Whether `tree` describes the current text.
    current: bool,
}

impl Default for MarkdownStream {
    fn default() -> Self {
        MarkdownStream::new(Parser::default())
    }
}

impl MarkdownStream {
    pub fn new(parser: Parser) -> MarkdownStream {
        let text = Vec::new();
        let tree = parser.parse(&text, &[]);
        MarkdownStream {
            parser,
            text,
            after_return: false,
            fragments: TreeFragment::add_tree(&tree, &[]),
            tree,
            parse: None,
            current: true,
        }
    }

    /// The document as UTF-16.
    pub fn text(&self) -> &[u16] {
        &self.text
    }

    /// The document's text in a range of positions.
    pub fn slice(&self, range: Range<usize>) -> String {
        String::from_utf16_lossy(&self.text[range])
    }

    /// The tree of the last finished parse. It describes the current text
    /// unless the parse is [pending](Self::is_pending).
    pub fn tree(&self) -> &Tree {
        &self.tree
    }

    /// Whether `advance` has work left.
    pub fn is_pending(&self) -> bool {
        !self.current
    }

    /// Adds text at the end.
    pub fn append(&mut self, chunk: &str) {
        let chunk = if self.after_return {
            chunk.strip_prefix('\n').unwrap_or(chunk)
        } else {
            chunk
        };
        if chunk.is_empty() {
            self.after_return = false;
            return;
        }
        self.after_return = chunk.ends_with('\r');
        let at = self.text.len();
        push_text(chunk, &mut self.text);
        self.changed(Change {
            from_a: at,
            to_a: at,
            from_b: at,
            to_b: self.text.len(),
        });
    }

    /// Replaces a range of positions.
    pub fn replace(&mut self, range: Range<usize>, with: &str) {
        let mut inserted = Vec::new();
        push_text(with, &mut inserted);
        if range.is_empty() && inserted.is_empty() {
            return;
        }
        self.after_return = false;
        let change = Change {
            from_a: range.start,
            to_a: range.end,
            from_b: range.start,
            to_b: range.start + inserted.len(),
        };
        self.text.splice(range, inserted);
        self.changed(change);
    }

    /// Makes `content` the document. What both start with is kept, so this
    /// also takes an answer that is delivered as a whole each time.
    pub fn update(&mut self, content: &str) {
        let mut text = Vec::new();
        push_text(content, &mut text);
        let same = self.text.iter().zip(&text).take_while(|(a, b)| a == b);
        let same = same.count();
        self.after_return = content.ends_with('\r');
        if same == self.text.len() && same == text.len() {
            return;
        }
        let change = Change {
            from_a: same,
            to_a: self.text.len(),
            from_b: same,
            to_b: text.len(),
        };
        self.text = text;
        self.changed(change);
    }

    /// Calls `read` with the text and tree the document would have if it went
    /// on with `ending` after position `keep`. The document stays as it is.
    ///
    /// # Panics
    ///
    /// While the parse is [pending](Self::is_pending).
    pub fn with_ending<R>(
        &mut self,
        keep: usize,
        ending: &str,
        read: impl FnOnce(&[u16], &Tree) -> R,
    ) -> R {
        assert!(self.current, "the parse is pending");
        let length = self.text.len();
        let cut = self.text.split_off(keep);
        self.text.extend(ending.encode_utf16());
        let change = Change {
            from_a: keep,
            to_a: length,
            from_b: keep,
            to_b: self.text.len(),
        };
        let fragments = TreeFragment::apply_changes(&self.fragments, &[change]);
        let tree = self.parser.parse(&self.text, &fragments);
        let result = read(&self.text, &tree);
        self.text.truncate(keep);
        self.text.extend(cut);
        result
    }

    /// Parses for about this long. Returns whether the tree is up to date.
    pub fn advance(&mut self, budget: Duration) -> bool {
        let until = Instant::now() + budget;
        self.run(|| Instant::now() >= until)
    }

    /// Parses to the end.
    pub fn finish(&mut self) -> &Tree {
        self.run(|| false);
        &self.tree
    }

    fn run(&mut self, mut pause: impl FnMut() -> bool) -> bool {
        if self.current {
            return true;
        }
        let mut parse = match self.parse.take() {
            Some(parse) => parse,
            None => self.parser.start(&self.text, self.fragments.clone()),
        };
        loop {
            if let Some(tree) = parse.advance(&self.text) {
                self.fragments = TreeFragment::add_tree(&tree, &[]);
                self.tree = tree;
                self.current = true;
                return true;
            }
            if pause() {
                self.parse = Some(parse);
                return false;
            }
        }
    }

    /// Notes a change already made to the text. What an unfinished parse has
    /// done so far is kept.
    fn changed(&mut self, change: Change) {
        if let Some(parse) = self.parse.take() {
            let done = parse.stop(&self.text);
            self.fragments = TreeFragment::add_tree(&done, &self.fragments);
        }
        self.fragments = TreeFragment::apply_changes(&self.fragments, &[change]);
        self.current = false;
    }
}

/// Appends text with every kind of line break as `\n`.
fn push_text(text: &str, into: &mut Vec<u16>) {
    into.reserve(text.len());
    let mut after_return = false;
    for unit in text.encode_utf16() {
        if unit == b'\r' as u16 {
            into.push(b'\n' as u16);
        } else if !(after_return && unit == b'\n' as u16) {
            into.push(unit);
        }
        after_return = unit == b'\r' as u16;
    }
}
