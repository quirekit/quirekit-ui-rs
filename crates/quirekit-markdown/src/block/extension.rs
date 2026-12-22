//! QuireKit's block constructs: custom containers, footnotes, definitions,
//! frontmatter and display math.

use super::{BlockContext, Start, leaf::Leaf};
use crate::{NodeKind, element::Element, text::*};

/// A paragraph of one line before a blank one, which is a term if a
/// description follows that.
pub(super) struct TermWatch {
    /// The end of the paragraph's first line.
    end: usize,
    /// Where the text starts on its line.
    prefix: usize,
    /// The length of the blank line.
    blank: usize,
}

/// A term found to have a description at `description`.
pub(super) struct DeferredTerm {
    from: usize,
    text: Vec<u16>,
    description: usize,
}

pub(super) struct Fence {
    colons: usize,
    name: (usize, usize),
    title: (usize, usize),
}

fn is_prefix(unit: u16) -> bool {
    is_blank(unit) || unit == b'>' as u16
}

/// The length of a `:` or `~` with the white space after it.
fn description_mark(text: &[u16]) -> Option<usize> {
    let end = skip_while(text, 1, is_blank);
    (matches!(ascii(unit_at(text, 0)), b':' | b'~') && end > 1).then_some(end)
}

/// Whether a description starts on a line at `base`, after only containers'
/// markup.
fn describes(line: &[u16], base: usize) -> bool {
    let base = base.min(line.len());
    let (before, text) = line.split_at(base);
    let indent = skip_while(text, 0, |unit| unit == 0x20);
    before.iter().all(|&unit| is_prefix(unit))
        && indent <= 3
        && description_mark(&text[indent..]).is_some()
}

impl BlockContext<'_> {
    /// Adds a one-line token after which the container's content starts.
    fn add_mark(&mut self, kind: NodeKind, from: usize, to: usize) {
        let (from, to) = (self.place(from), self.place(to));
        self.add_token(kind, from, to);
    }

    /// The fence of a custom container on the current line.
    pub(super) fn container_fence(&self) -> Option<Fence> {
        let text = self.state.line.rest();
        let colons = skip_while(text, 0, |unit| unit == b':' as u16);
        if colons < 3 || self.state.line.is_indented() {
            return None;
        }
        let name = skip_while(text, colons, is_blank);
        let name_end = skip_while(
            text,
            name,
            |unit| matches!(ascii(unit), b'a'..=b'z' | b'0'..=b'9' | b'-'),
        );
        let accepted = self.syntax.containers.iter();
        if !accepted
            .filter(|accepted| accepted.len() == name_end - name)
            .any(|accepted| starts_with(text, name, accepted))
        {
            return None;
        }
        let title = skip_while(text, name_end, is_blank);
        let mut end = text.len();
        while end > title && is_blank(text[end - 1]) {
            end -= 1;
        }
        if end > title && title == name_end
            || text[title..end]
                .iter()
                .any(|unit| matches!(unit, 0x0a | 0x0d | 0x2028 | 0x2029))
        {
            return None;
        }
        Some(Fence {
            colons,
            name: (name, name_end),
            title: (title, end),
        })
    }

    pub(super) fn start_custom_container(&mut self) -> bool {
        let Some(fence) = self.container_fence() else {
            return false;
        };
        if !self.can_nest() {
            return false;
        }
        let pos = self.state.line.pos;
        self.open(NodeKind::CustomContainer, self.place(pos), fence.colons);
        self.add_mark(NodeKind::ContainerMark, pos, pos + fence.colons);
        let (from, to) = fence.name;
        self.add_mark(NodeKind::ContainerName, pos + from, pos + to);
        let (from, to) = fence.title;
        if from < to {
            self.add_mark(NodeKind::ContainerTitle, pos + from, pos + to);
        }
        self.state.line.move_base(self.state.line.text.len());
        true
    }

    /// A fence at least as long as the opening one closes the container.
    pub(super) fn continue_custom_container(&mut self, depth: usize) -> bool {
        let state = &mut *self.state;
        let line = &mut state.line;
        let colons = skip_while(line.rest(), 0, |unit| unit == b':' as u16);
        let closes = colons >= 3
            && colons >= state.stack[depth].value
            && !line.is_indented()
            && line.rest()[colons..].iter().all(|&unit| is_blank(unit));
        if closes {
            let (from, to) = (state.line_start + line.pos, state.line_end);
            line.markers
                .push(Element::token(NodeKind::ContainerMark, from, to));
            line.move_base(line.text.len());
        }
        !closes
    }

    /// The label of a footnote definition that starts the line, as its end.
    pub(super) fn footnote_label(&self) -> Option<usize> {
        let text = self.state.line.rest();
        if self.state.line.is_indented() || !starts_with(text, 0, "[^") {
            return None;
        }
        let end = skip_while(text, 2, |unit| unit != b']' as u16 && !is_white(unit));
        (end > 2 && starts_with(text, end, "]:")).then_some(end)
    }

    pub(super) fn start_footnote(&mut self) -> bool {
        let Some(label) = self.footnote_label() else {
            return false;
        };
        if !self.can_nest() {
            return false;
        }
        let pos = self.state.line.pos;
        let content = skip_while(self.state.line.rest(), label + 2, is_blank);
        self.open(NodeKind::FootnoteDefinition, self.place(pos), 0);
        self.add_mark(NodeKind::FootnoteLabel, pos + 2, pos + label);
        self.state.line.move_base(pos + content);
        true
    }

    fn is_term(&mut self) -> bool {
        let base = self.state.line.base;
        describes(self.peek_line(), base)
    }

    pub(super) fn continue_definitions(&mut self) -> bool {
        let line = &self.state.line;
        line.at_end()
            || line.is_indented()
            || description_mark(line.rest()).is_some()
            || self.is_term()
    }

    pub(super) fn definition_interrupts(&mut self) -> bool {
        self.top().kind == NodeKind::DefinitionDescription
            && (description_mark(self.state.line.rest()).is_some() || self.is_term())
    }

    pub(super) fn start_description(&mut self) -> Start {
        let line = &self.state.line;
        let Some(mark) = description_mark(line.rest()) else {
            return Start::Nothing;
        };
        if let Some(term) = self
            .state
            .deferred
            .take_if(|term| term.description == self.state.line_start)
            && self.can_nest()
        {
            self.open(NodeKind::DefinitionList, term.from, 0);
            self.add_term(term.from, &term.text);
            return Start::Opened;
        }
        let line = &self.state.line;
        if line.is_indented() || self.top().kind != NodeKind::DefinitionList || !self.can_nest() {
            return Start::Nothing;
        }
        let pos = line.pos;
        self.open(NodeKind::DefinitionDescription, self.place(pos), 0);
        self.add_mark(NodeKind::DefinitionMark, pos, pos + mark);
        self.state.line.move_base(pos + mark);
        Start::Opened
    }

    fn add_term(&mut self, from: usize, text: &[u16]) {
        let content = self.inline(text, from);
        self.add_leaf(NodeKind::DefinitionTerm, from, from + text.len(), &content);
    }

    /// A line right before a description is its term.
    pub(super) fn start_term(&mut self) -> bool {
        let line = &self.state.line;
        if line.is_indented() || line.at_end() || !self.is_term() || !self.can_nest() {
            return false;
        }
        let from = self.place(self.state.line.pos);
        if self.top().kind != NodeKind::DefinitionList {
            self.open(NodeKind::DefinitionList, from, 0);
        }
        let text = self.state.line.rest().to_vec();
        self.add_term(from, &text);
        self.state.line.move_base(self.state.line.text.len());
        true
    }

    pub(super) fn watch_term(&mut self, start: usize, length: usize) -> Option<TermWatch> {
        if !self.syntax.definitions {
            return None;
        }
        let prefix = start - self.state.line_start;
        let next = self.peek_line();
        next.iter()
            .all(|&unit| is_prefix(unit))
            .then_some(TermWatch {
                end: start + length,
                prefix,
                blank: next.len(),
            })
    }

    /// Holds a term back until its description opens the list for both.
    pub(super) fn defer_term(&mut self, term: &TermWatch, leaf: &Leaf) -> bool {
        if leaf.content.contains(&(b'\n' as u16)) || self.state.line_start != term.end + 1 {
            return false;
        }
        if !describes(self.peek_line(), term.prefix) || !self.can_nest() {
            return false;
        }
        self.state.deferred = Some(DeferredTerm {
            from: leaf.start,
            text: leaf.content.clone(),
            description: self.state.line_start + term.blank + 1,
        });
        true
    }

    pub(super) fn frontmatter(&mut self) -> Start {
        if !self.syntax.frontmatter || self.state.line_start != 0 || self.state.stack.len() != 1 {
            return Start::Nothing;
        }
        let kinds = [
            NodeKind::Frontmatter,
            NodeKind::FrontmatterMark,
            NodeKind::FrontmatterText,
        ];
        let marker = trim_end(self.state.line.rest());
        if ["---", "+++"]
            .iter()
            .any(|fence| marker.len() == 3 && starts_with(marker, 0, fence))
        {
            self.fenced_lines(kinds)
        } else {
            Start::Nothing
        }
    }

    pub(super) fn display_math(&mut self) -> Start {
        let text = trim_end(self.state.line.rest());
        if !starts_with(text, 0, "$$") {
            return Start::Nothing;
        }
        let kinds = [
            NodeKind::DisplayMath,
            NodeKind::DisplayMathMark,
            NodeKind::DisplayMathText,
        ];
        if text.len() == 2 {
            return self.fenced_lines(kinds);
        }
        let end = text.len() - 2;
        if end < 3 || !starts_with(text, end, "$$") {
            return Start::Nothing;
        }
        let body = &text[2..end];
        let backslashes = body
            .iter()
            .rev()
            .take_while(|&&unit| unit == b'\\' as u16)
            .count();
        if trim(body).is_empty() || find(body, 0, "$$").is_some() || backslashes % 2 == 1 {
            return Start::Nothing;
        }
        let from = self.place(self.state.line.pos);
        let to = from + text.len();
        let content = [
            Element::token(NodeKind::DisplayMathMark, from, from + 2),
            Element::token(NodeKind::DisplayMathText, from + 2, to - 2),
            Element::token(NodeKind::DisplayMathMark, to - 2, to),
        ];
        self.next_line();
        self.add_leaf(NodeKind::DisplayMath, from, to, &content);
        Start::Finished
    }

    /// Reads everything up to a line equal to the first one.
    fn fenced_lines(&mut self, [kind, mark, text]: [NodeKind; 3]) -> Start {
        let line = &self.state.line;
        let marker = trim_end(line.rest()).to_vec();
        let from = self.place(line.pos);
        let mut end = self.state.line_end;
        let base_indent = line.base_indent;
        let mut content = vec![Element::token(mark, from, end)];
        let quotes = self
            .state
            .stack
            .iter()
            .filter(|open| open.kind == NodeKind::Blockquote)
            .count();
        let in_list = self.inside(NodeKind::ListItem);
        while self.next_line() {
            let start = self.state.line_start;
            let line = &mut self.state.line;
            let quoted = line
                .markers
                .iter()
                .filter(|mark| mark.kind == NodeKind::QuoteMark)
                .count();
            let blank = line.text.iter().all(|&unit| is_white(unit));
            if quoted < quotes || in_list && !blank && line.base_indent < base_indent {
                break;
            }
            end = self.state.line_end;
            content.append(&mut line.markers);
            if trim(line.rest()) == marker && !line.is_indented() {
                content.push(Element::token(mark, start + line.pos, end));
                self.next_line();
                break;
            }
            content.push(Element::token(text, start + line.base, end));
        }
        self.add_leaf(kind, from, end, &content);
        Start::Finished
    }
}
