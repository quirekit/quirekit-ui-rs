use super::{BlockContext, Start, line::Line};
use crate::{NodeKind, element::Element, text::*};

/// Where a code fence ends on this line, if one starts it.
pub(super) fn fence_end(line: &Line) -> Option<usize> {
    let mark = line.next();
    if !matches!(mark, b'`' | b'~') {
        return None;
    }
    let mark = mark as u16;
    let end = skip_while(&line.text, line.pos + 1, |unit| unit == mark);
    if end < line.pos + 3 || mark == b'`' as u16 && line.text[end..].contains(&mark) {
        return None;
    }
    Some(end)
}

/// Adds code, joined to the code right before it.
fn add_code(content: &mut Vec<Element>, from: usize, to: usize) {
    match content.last_mut() {
        Some(last) if last.to == from && last.kind == NodeKind::CodeText => last.to = to,
        _ => content.push(Element::token(NodeKind::CodeText, from, to)),
    }
}

impl BlockContext<'_> {
    pub(super) fn indented_code(&mut self) {
        let line = &self.state.line;
        let from = self.place(line.find_column(line.base_indent + 4));
        let mut to = self.state.line_end;
        let mut content = Vec::new();
        // Blank lines belong to the code only when more code follows.
        let mut pending: Vec<Element> = Vec::new();
        add_code(&mut content, from, to);
        while self.next_line() && self.state.line.depth >= self.state.stack.len() {
            let start = self.state.line_start;
            let line = &mut self.state.line;
            if line.at_end() {
                add_code(&mut pending, start - 1, start);
                pending.append(&mut line.markers);
            } else if !line.is_indented() {
                break;
            } else {
                for element in pending.drain(..) {
                    if element.kind == NodeKind::CodeText {
                        add_code(&mut content, element.from, element.to);
                    } else {
                        content.push(element);
                    }
                }
                add_code(&mut content, start - 1, start);
                content.append(&mut line.markers);
                to = self.state.line_end;
                let code = start + line.find_column(line.base_indent + 4);
                if code < to {
                    add_code(&mut content, code, to);
                }
            }
        }
        pending.retain(|element| element.kind != NodeKind::CodeText);
        if !pending.is_empty() {
            self.state.line.markers.splice(0..0, pending);
        }
        self.add_leaf(NodeKind::CodeBlock, from, to, &content);
    }

    pub(super) fn fenced_code(&mut self) -> Start {
        let line = &self.state.line;
        let Some(fence) = fence_end(line) else {
            return Start::Nothing;
        };
        let (from, mark, length) = (self.place(line.pos), line.text[line.pos], fence - line.pos);
        let info = skip_space(&line.text, fence);
        let info_end = skip_space_back(&line.text, line.text.len(), info);
        let mut content = vec![Element::token(NodeKind::CodeMark, from, from + length)];
        if info < info_end {
            let (from, to) = (self.place(info), self.place(info_end));
            content.push(Element::token(NodeKind::CodeInfo, from, to));
        }
        let (mut first, mut empty, mut has_line) = (true, true, false);
        while self.next_line() && self.state.line.depth >= self.state.stack.len() {
            let start = self.state.line_start;
            let line = &mut self.state.line;
            let mut end = line.pos;
            if !line.is_indented() {
                end = skip_while(&line.text, end, |unit| unit == mark);
            }
            if end - line.pos >= length && skip_space(&line.text, end) == line.text.len() {
                content.append(&mut line.markers);
                if empty && has_line {
                    add_code(&mut content, start - 1, start);
                }
                let (from, to) = (start + line.pos, start + end);
                content.push(Element::token(NodeKind::CodeMark, from, to));
                self.next_line();
                break;
            }
            has_line = true;
            if !first {
                add_code(&mut content, start - 1, start);
                empty = false;
            }
            content.append(&mut line.markers);
            let (from, to) = (start + line.base, self.state.line_end);
            if from < to {
                add_code(&mut content, from, to);
                empty = false;
            }
            first = false;
        }
        self.add_leaf(NodeKind::FencedCode, from, self.previous_end(), &content);
        Start::Finished
    }
}
