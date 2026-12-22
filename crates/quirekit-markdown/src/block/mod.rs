//! Block structure: which lines belong to which paragraph, list or other
//! block, found one line at a time.

mod code;
mod extension;
mod html;
mod leaf;
mod line;
mod list;
mod reuse;
mod table;

use std::sync::Arc;

use self::{extension::DeferredTerm, line::Line};
use crate::{
    NodeKind, Source, Syntax,
    element::{DEEPEST, Element, flatten},
    inline,
    reference::Labels,
    text::*,
    tree::{Block, Child, Item, balance},
};

/// An open container.
struct Container {
    kind: NodeKind,
    /// The content's indentation for list items, the marker for lists, the
    /// length of the fence for custom containers.
    value: usize,
    from: usize,
    end: usize,
    /// Identifies this container with those around it. Equal contexts treat a
    /// line alike, so blocks move freely between them.
    context: u64,
    children: Vec<Child>,
}

impl Container {
    fn new(kind: NodeKind, value: usize, from: usize, end: usize, parent: u64) -> Container {
        let mixed = (parent ^ ((value as u64) << 8 | kind as u64)).wrapping_add(0x9e37_79b9);
        let mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        Container {
            kind,
            value,
            from,
            end,
            context: mixed ^ (mixed >> 31),
            children: Vec::new(),
        }
    }

    /// `read` is how far the parser has read in the document.
    fn close(self, end: usize, read: usize) -> Arc<Block> {
        let last = self.children.last().map_or(0, Child::to);
        let length = last.max((end - self.from) as u32);
        let read = ((read - self.from) as u32).max(length);
        let children = balance(self.context, self.children);
        Block::nested(self.kind, length, read, self.context, children)
    }
}

/// What trying to start a block on the current line led to.
enum Start {
    Nothing,
    /// A whole block was read, and the line after it is current.
    Finished,
    /// A container was opened; the rest of the line is its content.
    Opened,
}

/// What a parse keeps between steps.
pub(crate) struct State {
    stack: Vec<Container>,
    line: Line,
    /// The line after the current one, once something looked at it.
    peeked: Option<Vec<u16>>,
    line_start: usize,
    line_end: usize,
    at_end: bool,
    length: usize,
    /// One past the last position read, so that the end of the input counts.
    read: usize,
    deferred: Option<DeferredTerm>,
    /// The labels looked up since the last finished leaf block.
    looked_up: Vec<u64>,
}

impl State {
    pub fn new(source: &dyn Source) -> State {
        State {
            stack: vec![Container::new(NodeKind::Document, 0, 0, 0, 0)],
            line: Line::default(),
            peeked: None,
            line_start: 0,
            line_end: 0,
            at_end: false,
            length: source.len(),
            read: 0,
            deferred: None,
            looked_up: Vec::new(),
        }
    }

    /// Up to where the document is parsed.
    pub fn position(&self) -> usize {
        self.line_start
    }
}

pub(crate) struct BlockContext<'a> {
    pub state: &'a mut State,
    pub source: &'a dyn Source,
    pub syntax: &'a Syntax,
    /// The labels links are resolved against, when they are.
    pub labels: Option<&'a Labels>,
}

impl BlockContext<'_> {
    /// Reads the first line.
    pub fn begin(&mut self) {
        self.read_line();
    }

    /// Parses the next leaf block or opens containers. Returns the document
    /// when it is complete.
    pub fn advance(&mut self, reuse: &mut Reuse) -> Option<Arc<Block>> {
        loop {
            self.close_ended();
            if !self.state.line.at_end() {
                break;
            }
            if !self.next_line() {
                return Some(self.finish());
            }
        }
        if self.take_unchanged(reuse) {
            return None;
        }
        loop {
            match self.start_block() {
                Start::Finished => return None,
                Start::Opened => self.state.line.forward(),
                Start::Nothing => break,
            }
        }
        if self.state.line.at_end() {
            return if self.next_line() {
                None
            } else {
                Some(self.finish())
            };
        }
        self.leaf();
        None
    }

    /// Closes the containers that do not continue on this line, and adds the
    /// markup found on it to the container it belongs to.
    fn close_ended(&mut self) {
        let markers = std::mem::take(&mut self.state.line.markers);
        let mut left = markers.iter().peekable();
        loop {
            let ended = self.state.line.depth < self.state.stack.len();
            let end = if ended { self.top().end } else { usize::MAX };
            while let Some(mark) = left.next_if(|mark| mark.from < end) {
                self.add_token(mark.kind, mark.from, mark.to);
            }
            if !ended {
                break;
            }
            self.close_container();
        }
        self.state.line.markers = markers;
        self.state.line.markers.clear();
    }

    fn start_block(&mut self) -> Start {
        let next = self.state.line.next();
        if self.syntax.definitions && matches!(next, b':' | b'~') {
            let start = self.start_description();
            if !matches!(start, Start::Nothing) {
                return start;
            }
        }
        if self.syntax.footnotes && next == b'[' && self.start_footnote() {
            return Start::Opened;
        }
        if self.state.line.is_indented() {
            self.indented_code();
            return Start::Finished;
        }
        let start = match next {
            b':' if self.start_custom_container() => Start::Opened,
            b'`' | b'~' => self.fenced_code(),
            b'>' => self.start_quote(),
            b'$' if self.syntax.math => self.display_math(),
            b'*' | b'-' | b'_' | b'+' => {
                let start = self.frontmatter();
                if matches!(start, Start::Nothing) {
                    self.rule_or_list()
                } else {
                    start
                }
            }
            b'0'..=b'9' => self.start_ordered_list(),
            b'#' => self.atx_heading(),
            b'<' => self.html_block(),
            _ => Start::Nothing,
        };
        if matches!(start, Start::Nothing) && self.syntax.definitions && self.start_term() {
            return Start::Opened;
        }
        start
    }

    fn top(&self) -> &Container {
        &self.state.stack[self.state.stack.len() - 1]
    }

    /// Whether another container may be opened, leaving room for a list to
    /// open its first item.
    fn can_nest(&self) -> bool {
        self.state.stack.len() < DEEPEST as usize
    }

    fn inside(&self, kind: NodeKind) -> bool {
        self.state.stack.iter().any(|open| open.kind == kind)
    }

    /// The document position of `pos` on the current line.
    fn place(&self, pos: usize) -> usize {
        self.state.line_start + pos
    }

    /// Where the previous line ended.
    fn previous_end(&self) -> usize {
        self.state.line_start - usize::from(!self.state.at_end)
    }

    /// Makes the next line current, and returns whether there is one.
    fn next_line(&mut self) -> bool {
        let state = &mut *self.state;
        if state.line_end >= state.length {
            state.line_start = state.line_end;
            state.at_end = true;
            state.peeked = None;
            self.read_line();
            return false;
        }
        state.line_start = state.line_end + 1;
        self.read_line();
        true
    }

    /// The line after the current one, empty at the end of the document.
    fn peek_line(&mut self) -> &[u16] {
        let state = &mut *self.state;
        if state.peeked.is_none() {
            let start = state.line_end + 1;
            let mut text = Vec::new();
            if start < state.length {
                self.source.read_line(start, &mut text);
            }
            state.read = state.read.max(start.min(state.length) + text.len() + 1);
            state.peeked = Some(text);
        }
        state.peeked.as_deref().unwrap_or_default()
    }

    /// Loads the line at `line_start` and lets the open containers take their
    /// markup and indentation from it.
    fn read_line(&mut self) {
        let state = &mut *self.state;
        match state.peeked.take() {
            Some(text) => state.line.text = text,
            None => {
                state.line.text.clear();
                if state.line_start < state.length {
                    self.source
                        .read_line(state.line_start, &mut state.line.text);
                }
            }
        }
        state.line_end = state.line_start + state.line.text.len();
        state.read = state.read.max(state.line_end + 1);
        state.line.reset();
        self.continue_containers();
    }

    fn continue_containers(&mut self) {
        while self.state.line.depth < self.state.stack.len() {
            let depth = self.state.line.depth;
            let marks = self.state.line.markers.len();
            let continues = self.continue_container(depth);
            self.state.line.forward();
            if !continues {
                if let Some(mark) = self.state.line.markers[marks..].last() {
                    self.state.stack[depth].end = mark.to;
                }
                return;
            }
            self.state.line.depth += 1;
        }
    }

    /// Whether the container at `depth` goes on with the current line.
    fn continue_container(&mut self, depth: usize) -> bool {
        match self.state.stack[depth].kind {
            NodeKind::Blockquote => self.continue_quote(depth),
            NodeKind::ListItem => {
                let line = &mut self.state.line;
                let indent = line.base_indent + self.state.stack[depth].value;
                if line.indent < indent && !line.at_end() {
                    return false;
                }
                line.move_base_column(indent);
                true
            }
            NodeKind::BulletList | NodeKind::OrderedList => self.continue_list(depth),
            NodeKind::CustomContainer => self.continue_custom_container(depth),
            NodeKind::DefinitionList => self.continue_definitions(),
            NodeKind::DefinitionDescription | NodeKind::FootnoteDefinition => {
                let line = &mut self.state.line;
                if line.at_end() {
                    return true;
                }
                if !line.is_indented() {
                    return false;
                }
                line.move_base_column(line.base_indent + 4);
                true
            }
            _ => true,
        }
    }

    /// Opens a container that starts at `from` in the document.
    fn open(&mut self, kind: NodeKind, from: usize, value: usize) {
        let state = &mut *self.state;
        let parent = state.stack[state.stack.len() - 1].context;
        let container = Container::new(kind, value, from, state.line_end, parent);
        state.stack.push(container);
    }

    fn close_container(&mut self) {
        if let Some(container) = self.state.stack.pop() {
            let from = container.from;
            let end = container.end;
            let block = container.close(end, self.state.read);
            self.add_block(block, from);
        }
    }

    fn finish(&mut self) -> Arc<Block> {
        while self.state.stack.len() > 1 {
            self.close_container();
        }
        let document = Container::new(NodeKind::Document, 0, 0, 0, 0);
        let document = std::mem::replace(&mut self.state.stack[0], document);
        document.close(self.state.line_start, self.state.read)
    }

    /// Ends the parse before the current line.
    pub fn stop(&mut self) -> Arc<Block> {
        self.finish()
    }

    fn add_block(&mut self, block: Arc<Block>, from: usize) {
        self.add(Item::Block(block), from);
    }

    fn add_token(&mut self, kind: NodeKind, from: usize, to: usize) {
        let length = (to - from) as u32;
        self.add(Item::Token { kind, length }, from);
    }

    fn add(&mut self, item: Item, from: usize) {
        let state = &mut *self.state;
        let parent = state.stack.len() - 1;
        let parent = &mut state.stack[parent];
        let from = (from - parent.from) as u32;
        parent.children.push(Child { from, item });
    }

    /// Adds a block whose content is complete. Everything read so far counts
    /// as examined for it.
    fn add_leaf(&mut self, kind: NodeKind, from: usize, to: usize, content: &[Element]) {
        let labels = std::mem::take(&mut self.state.looked_up);
        let inline = flatten(content, from);
        let read = (self.state.read - from) as u32;
        let block = Block::leaf(kind, (to - from) as u32, read, inline, labels);
        self.add_block(block, from);
    }

    fn start_quote(&mut self) -> Start {
        if !self.can_nest() {
            return Start::Nothing;
        }
        let pos = self.state.line.pos;
        let mark = self.place(pos);
        // Only a space belongs to the marker here, while on later lines any
        // white space does.
        let size = if unit_at(&self.state.line.text, pos + 1) == 0x20 {
            2
        } else {
            1
        };
        self.open(NodeKind::Blockquote, mark, 0);
        self.add_token(NodeKind::QuoteMark, mark, mark + 1);
        self.state.line.move_base(pos + size);
        Start::Opened
    }

    fn continue_quote(&mut self, depth: usize) -> bool {
        let state = &mut *self.state;
        let line = &mut state.line;
        if line.next() != b'>' {
            return false;
        }
        let pos = line.pos;
        let mark = state.line_start + pos;
        line.markers
            .push(Element::token(NodeKind::QuoteMark, mark, mark + 1));
        let spaced = line.text.get(pos + 1).is_some_and(|&unit| is_space(unit));
        line.move_base(pos + if spaced { 2 } else { 1 });
        state.stack[depth].end = state.line_end;
        true
    }
}

/// Parses the text of a block, which starts at `offset` in the document.
fn parse_inline(
    syntax: &Syntax,
    labels: Option<&Labels>,
    looked_up: &mut Vec<u64>,
    text: &[u16],
    offset: usize,
) -> Vec<Element> {
    inline::parse(syntax, labels, looked_up, text, offset)
}

pub(crate) use reuse::Reuse;
