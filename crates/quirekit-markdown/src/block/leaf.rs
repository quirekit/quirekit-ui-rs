use super::{
    BlockContext, Start, code::fence_end, extension::TermWatch, html::HtmlStart, html::html_start,
    list::underline_end, parse_inline, table::TableWatch,
};
use crate::{
    NodeKind,
    element::{Element, inject_marks},
    inline::{Found, link_label, link_title, link_url},
    reference::label_hash,
    text::*,
};

/// A paragraph being collected, which may still turn out to be something
/// else.
pub(super) struct Leaf {
    pub start: usize,
    pub content: Vec<u16>,
    /// Markup of the containers found on the lines after the first.
    pub marks: Vec<Element>,
    pub reference: Option<ReferenceWatch>,
    pub table: Option<TableWatch>,
    pub term: Option<TermWatch>,
    is_task: bool,
}

/// The length of the marks that start a heading.
fn heading_level(text: &[u16]) -> Option<usize> {
    let size = skip_while(text, 0, |unit| unit == b'#' as u16);
    let ended = text.get(size).is_none_or(|&unit| unit == 0x20);
    ((1..=6).contains(&size) && ended).then_some(size)
}

impl BlockContext<'_> {
    pub(super) fn inline(&mut self, text: &[u16], offset: usize) -> Vec<Element> {
        parse_inline(
            self.syntax,
            self.labels,
            &mut self.state.looked_up,
            text,
            offset,
        )
    }

    pub(super) fn atx_heading(&mut self) -> Start {
        let line = &self.state.line;
        let Some(size) = heading_level(line.rest()) else {
            return Start::Nothing;
        };
        let (text, pos) = (&line.text, line.pos);
        let end_of_text = skip_space_back(text, text.len(), pos);
        let mut after = end_of_text;
        while after > pos && text[after - 1] == b'#' as u16 {
            after -= 1;
        }
        if after == end_of_text || after == pos || !is_space(text[after - 1]) {
            after = text.len();
        }
        let from = self.state.line_start + pos;
        let start = (pos + size + 1).min(after);
        let mut content = vec![Element::token(NodeKind::HeaderMark, from, from + size)];
        content.extend(parse_inline(
            self.syntax,
            self.labels,
            &mut self.state.looked_up,
            &text[start..after],
            self.state.line_start + start,
        ));
        if after < text.len() {
            let start = self.state.line_start;
            let (from, to) = (start + after, start + end_of_text);
            content.push(Element::token(NodeKind::HeaderMark, from, to));
        }
        let to = self.state.line_end;
        self.next_line();
        self.add_leaf(NodeKind::atx_heading(size), from, to, &content);
        Start::Finished
    }

    /// Reads a paragraph, or what its lines turn out to be.
    pub(super) fn leaf(&mut self) {
        let start = self.place(self.state.line.pos);
        let content = self.state.line.rest().to_vec();
        let mut leaf = Leaf {
            start,
            marks: Vec::new(),
            reference: (content[0] == b'[' as u16).then(|| ReferenceWatch::new(start, &content)),
            table: self.watch_table(&content),
            term: self.watch_term(start, content.len()),
            is_task: self.syntax.tasks
                && self.top().kind == NodeKind::ListItem
                && is_task_marker(&content),
            content,
        };
        while self.next_line() {
            let line = &self.state.line;
            if line.at_end() || !line.is_indented() && self.interrupts(&leaf) {
                break;
            }
            if self.leaf_line(&mut leaf) {
                return;
            }
            self.state.line.append_to(&mut leaf.content);
            leaf.marks.append(&mut self.state.line.markers);
        }
        self.finish_leaf(leaf);
    }

    /// Whether the current line starts a block that ends a paragraph.
    fn interrupts(&mut self, leaf: &Leaf) -> bool {
        let line = &self.state.line;
        let found = match line.next() {
            b'#' => heading_level(line.rest()).is_some(),
            b'`' | b'~' => fence_end(line).is_some(),
            b'>' => true,
            b'-' | b'+' | b'*' => self.bullet(true).is_some() || self.is_rule(true),
            b'_' => self.is_rule(true),
            b'0'..=b'9' => self.number(true).is_some(),
            b'<' => html_start(line).is_some_and(|start| start != HtmlStart::Tag),
            b':' => self.container_fence().is_some(),
            b'[' => self.syntax.footnotes && self.footnote_label().is_some(),
            _ => false,
        };
        found || self.table_interrupts(leaf) || self.definition_interrupts()
    }

    /// Looks at another line of the paragraph. Returns whether that finished
    /// the block; the line is then consumed only if it belonged to it.
    fn leaf_line(&mut self, leaf: &mut Leaf) -> bool {
        if let Some(watch) = &mut leaf.reference {
            let mut content = std::mem::take(&mut leaf.content);
            let length = content.len();
            self.state.line.append_to(&mut content);
            let end = watch.advance(&content);
            let finished = end.filter(|&end| end < content.len());
            if let Some(end) = finished {
                content.truncate(length.max(end));
                leaf.content = content;
                self.finish_reference(leaf, end);
                return true;
            }
            content.truncate(length);
            leaf.content = content;
        }
        self.table_line(leaf);
        self.underline(leaf)
    }

    fn underline(&mut self, leaf: &mut Leaf) -> bool {
        let line = &self.state.line;
        if line.depth < self.state.stack.len() {
            return false;
        }
        let Some(end) = underline_end(line) else {
            return false;
        };
        let kind = if line.next() == b'=' {
            NodeKind::SetextHeading1
        } else {
            NodeKind::SetextHeading2
        };
        let (from, to) = (self.place(line.pos), self.place(end));
        self.next_line();
        let mut content = self.inline(&leaf.content, leaf.start);
        content.push(Element::token(NodeKind::HeaderMark, from, to));
        self.add_marked(leaf, kind, self.previous_end(), content);
        true
    }

    fn finish_leaf(&mut self, mut leaf: Leaf) {
        let end = leaf.start + leaf.content.len();
        if let Some(watch) = &leaf.reference
            && watch.is_complete(&leaf.content)
        {
            let end = leaf.content.len();
            return self.finish_reference(&mut leaf, end);
        }
        if let Some(rows) = leaf.table.as_mut().and_then(|table| table.rows.take()) {
            return self.add_marked(&mut leaf, NodeKind::Table, end, rows);
        }
        if let Some(term) = &leaf.term
            && self.defer_term(term, &leaf)
        {
            return;
        }
        let mut content = Vec::new();
        let (kind, skipped) = if leaf.is_task {
            let (from, to) = (leaf.start, leaf.start + 3);
            content.push(Element::token(NodeKind::TaskMarker, from, to));
            (NodeKind::Task, 3)
        } else {
            (NodeKind::Paragraph, 0)
        };
        content.extend(self.inline(&leaf.content[skipped..], leaf.start + skipped));
        self.add_marked(&mut leaf, kind, end, content);
    }

    /// Adds the block a leaf became, with the container markup inside it.
    fn add_marked(&mut self, leaf: &mut Leaf, kind: NodeKind, to: usize, content: Vec<Element>) {
        let content = inject_marks(content, &leaf.marks);
        self.add_leaf(kind, leaf.start, to, &content);
    }

    fn finish_reference(&mut self, leaf: &mut Leaf, end: usize) {
        if let Some(watch) = leaf.reference.take() {
            let label = &watch.elements[0];
            let label = &leaf.content[label.from - leaf.start + 1..label.to - leaf.start - 1];
            self.state.looked_up = vec![label_hash(label)];
            let kind = NodeKind::LinkReference;
            self.add_marked(leaf, kind, leaf.start + end, watch.elements);
        }
    }
}

/// Whether the text starts with a task list item's check box.
fn is_task_marker(text: &[u16]) -> bool {
    unit_at(text, 0) == b'[' as u16
        && matches!(ascii(unit_at(text, 1)), b' ' | b'x' | b'X')
        && unit_at(text, 2) == b']' as u16
        && is_blank(unit_at(text, 3))
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Failed,
    Start,
    Label,
    Url,
    Title,
}

/// Reads a link reference definition as its lines come in.
pub(super) struct ReferenceWatch {
    stage: Stage,
    start: usize,
    pos: usize,
    elements: Vec<Element>,
}

impl ReferenceWatch {
    fn new(start: usize, content: &[u16]) -> ReferenceWatch {
        let mut watch = ReferenceWatch {
            stage: Stage::Start,
            start,
            pos: 0,
            elements: Vec::new(),
        };
        watch.advance(content);
        watch
    }

    /// Whether the definition may end with the content.
    fn is_complete(&self, content: &[u16]) -> bool {
        matches!(self.stage, Stage::Url | Stage::Title)
            && skip_space(content, self.pos) == content.len()
    }

    fn take(&mut self, found: Found, next: Stage) -> bool {
        match found {
            Found::Element(element) => {
                self.pos = element.to - self.start;
                self.elements.push(element);
                self.stage = next;
                true
            }
            Found::Nothing => {
                self.stage = Stage::Failed;
                false
            }
            Found::Unfinished => false,
        }
    }

    /// Goes on with the longer `content`. Returns where the definition ends
    /// once that is known.
    fn advance(&mut self, content: &[u16]) -> Option<usize> {
        loop {
            match self.stage {
                Stage::Failed => return None,
                Stage::Start => {
                    let label = link_label(content, self.pos, self.start, true);
                    if !self.take(label, Stage::Label) {
                        return None;
                    }
                    if unit_at(content, self.pos) != b':' as u16 {
                        self.stage = Stage::Failed;
                        return None;
                    }
                    let mark = self.start + self.pos;
                    self.elements
                        .push(Element::token(NodeKind::LinkMark, mark, mark + 1));
                    self.pos += 1;
                }
                Stage::Label => {
                    let url = link_url(content, skip_space(content, self.pos), self.start);
                    if !self.take(url, Stage::Url) {
                        return None;
                    }
                }
                Stage::Url => {
                    let title = skip_space(content, self.pos);
                    let mut end = None;
                    if title > self.pos
                        && let Found::Element(title) = link_title(content, title, self.start)
                    {
                        end = line_end(content, title.to - self.start);
                        if end.is_some() {
                            self.take(Found::Element(title), Stage::Title);
                        }
                    }
                    return end
                        .or_else(|| line_end(content, self.pos))
                        .filter(|&end| end < content.len());
                }
                Stage::Title => return line_end(content, self.pos),
            }
        }
    }
}

/// The end of the line `from` is on, if only white space is left on it.
fn line_end(text: &[u16], from: usize) -> Option<usize> {
    let end = skip_while(text, from, |unit| unit != b'\n' as u16);
    text[from..end]
        .iter()
        .all(|&unit| is_space(unit))
        .then_some(end)
}
