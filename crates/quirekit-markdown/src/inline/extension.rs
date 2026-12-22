use super::context::{DelimiterKind, InlineContext};
use crate::{NodeKind, text::*};

impl InlineContext<'_> {
    /// Sub- or superscript: text without spaces between two marks.
    pub fn script(
        &mut self,
        mark: u8,
        pos: usize,
        node: NodeKind,
        mark_kind: NodeKind,
    ) -> Option<usize> {
        if self.at(pos + 1) == mark {
            return None;
        }
        let mut content = vec![self.token_element(mark_kind, pos, pos + 1)];
        let mut at = pos + 1;
        while at < self.text.len() {
            let unit = self.text[at];
            if unit == mark as u16 {
                content.push(self.token_element(mark_kind, at, at + 1));
                return Some(self.add(node, pos, at + 1, content));
            }
            if unit == b'\\' as u16 {
                content.push(self.token_element(NodeKind::Escape, at, at + 2));
                at += 1;
            } else if is_space(unit) {
                return None;
            }
            at += 1;
        }
        None
    }

    /// A doubled mark, such as `==`, that is not part of a longer run.
    pub fn pair(&mut self, kind: DelimiterKind, mark: u8, pos: usize) -> Option<usize> {
        let enabled = match kind {
            DelimiterKind::Inserted => self.syntax.inserted,
            _ => self.syntax.highlight,
        };
        let end = pos + 2;
        let before = pos.checked_sub(1).map(|at| self.text[at]);
        if !enabled
            || self.at(pos + 1) != mark
            || self.at(end) == mark
            || before == Some(mark as u16)
        {
            return None;
        }
        let opens = self.text.get(end).is_some_and(|&unit| !is_white(unit));
        let closes = before.is_some_and(|unit| !is_white(unit));
        Some(self.delimiter(kind, pos, end, opens, closes))
    }

    pub fn footnote_reference(&mut self, pos: usize) -> Option<usize> {
        if self.at(pos + 1) != b'^' {
            return None;
        }
        let start = pos + 2;
        let end = skip_while(self.text, start, |unit| {
            unit != b']' as u16 && !is_white(unit)
        });
        if end == start || self.at(end) != b']' {
            return None;
        }
        let label = vec![self.token_element(NodeKind::FootnoteLabel, start, end)];
        Some(self.add(NodeKind::FootnoteReference, pos, end + 1, label))
    }

    /// `$x$` without white space inside the marks. A digit after the closing
    /// one means that both are prices.
    pub fn math(&mut self, pos: usize) -> Option<usize> {
        let mark = b'$' as u16;
        let before = pos.checked_sub(1).map(|at| self.text[at]);
        let after = unit_at(self.text, pos + 1);
        if before == Some(mark) || after == mark || is_white(after) {
            return None;
        }
        let mut end = pos + 1;
        loop {
            let unit = *self.text.get(end)?;
            match ascii(unit) {
                b'\n' => return None,
                b'\\' => end += 2,
                b'$' => break,
                _ => end += 1,
            }
        }
        if is_white(self.text[end - 1]) || self.at(end + 1).is_ascii_digit() {
            return None;
        }
        let marks = vec![
            self.token_element(NodeKind::InlineMathMark, pos, pos + 1),
            self.token_element(NodeKind::InlineMathMark, end, end + 1),
        ];
        Some(self.add(NodeKind::InlineMath, pos, end + 1, marks))
    }
}
