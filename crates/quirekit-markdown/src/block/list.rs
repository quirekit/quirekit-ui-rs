use super::{BlockContext, Start, line::Line};
use crate::{NodeKind, text::*};

/// Whether the line is a setext heading's underline, and where that ends.
pub(super) fn underline_end(line: &Line) -> Option<usize> {
    let mark = line.next();
    if !matches!(mark, b'-' | b'=') || line.is_indented() {
        return None;
    }
    let end = skip_while(&line.text, line.pos, |unit| unit == mark as u16);
    (skip_space(&line.text, end) == line.text.len()).then_some(end)
}

impl BlockContext<'_> {
    pub(super) fn is_rule(&self, breaking: bool) -> bool {
        let line = &self.state.line;
        let mark = line.next();
        if !matches!(mark, b'*' | b'-' | b'_') {
            return false;
        }
        let mut count = 0;
        for &unit in line.rest() {
            if unit == mark as u16 {
                count += 1;
            } else if !is_space(unit) {
                return false;
            }
        }
        // Under a paragraph, dashes make a heading instead.
        let underline = breaking
            && mark == b'-'
            && line.depth == self.state.stack.len()
            && underline_end(line).is_some();
        count >= 3 && !underline
    }

    /// The length of a bullet that starts the line. One that interrupts a
    /// paragraph needs content, unless the paragraph is in a bullet list.
    pub(super) fn bullet(&self, breaking: bool) -> Option<usize> {
        let line = &self.state.line;
        let after = line.pos + 1;
        let found = matches!(line.next(), b'-' | b'+' | b'*')
            && line.text.get(after).is_none_or(|&unit| is_space(unit))
            && (!breaking
                || self.inside(NodeKind::BulletList)
                || skip_space(&line.text, after + 1) < line.text.len());
        found.then_some(1)
    }

    /// The length of a number with its delimiter that starts the line. Only 1
    /// can interrupt a paragraph outside ordered lists.
    pub(super) fn number(&self, breaking: bool) -> Option<usize> {
        let line = &self.state.line;
        let text = &line.text;
        let end = skip_while(text, line.pos, is_digit);
        let digits = end - line.pos;
        let found = (1..=9).contains(&digits)
            && matches!(ascii(unit_at(text, end)), b'.' | b')')
            && text.get(end + 1).is_none_or(|&unit| is_space(unit))
            && (!breaking
                || self.inside(NodeKind::OrderedList)
                || digits == 1 && line.next() == b'1' && skip_space(text, end + 1) < text.len());
        found.then_some(digits + 1)
    }

    pub(super) fn rule_or_list(&mut self) -> Start {
        if self.is_rule(false) {
            let from = self.place(self.state.line.pos);
            self.next_line();
            self.add_leaf(NodeKind::HorizontalRule, from, self.previous_end(), &[]);
            return Start::Finished;
        }
        match self.bullet(false) {
            Some(size) => self.start_item(NodeKind::BulletList, size),
            None => Start::Nothing,
        }
    }

    pub(super) fn start_ordered_list(&mut self) -> Start {
        match self.number(false) {
            Some(size) => self.start_item(NodeKind::OrderedList, size),
            None => Start::Nothing,
        }
    }

    fn start_item(&mut self, list: NodeKind, size: usize) -> Start {
        if !self.can_nest() {
            return Start::Nothing;
        }
        let line = &self.state.line;
        let (pos, start) = (line.pos, self.place(line.base));
        let marker = line.text[pos + size - 1] as usize;
        let content = line.list_indent(pos + size);
        let indent = content - line.base_indent;
        if self.top().kind != list {
            self.open(list, start, marker);
        }
        self.open(NodeKind::ListItem, start, indent);
        let mark = self.place(pos);
        self.add_token(NodeKind::ListMark, mark, mark + size);
        self.state.line.move_base_column(content);
        Start::Opened
    }

    pub(super) fn continue_list(&self, depth: usize) -> bool {
        let line = &self.state.line;
        let open = &self.state.stack;
        if line.at_end()
            || open
                .get(depth + 1)
                .is_some_and(|item| line.indent >= item.value + line.base_indent)
        {
            return true;
        }
        if line.is_indented() {
            return false;
        }
        let list = &open[depth];
        let size = if list.kind == NodeKind::OrderedList {
            self.number(false)
        } else {
            self.bullet(false).filter(|_| !self.is_rule(false))
        };
        size.is_some_and(|size| line.text[line.pos + size - 1] as usize == list.value)
    }
}
