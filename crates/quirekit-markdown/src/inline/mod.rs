//! Inline content: emphasis, links, code and other markup inside a block's
//! text.

mod autolink;
mod context;
mod extension;
mod html;
mod link;

pub(crate) use html::attributes_end;
pub(crate) use link::{Found, link_label, link_title, link_url};

use self::context::{DelimiterKind, InlineContext};
use crate::{NodeKind, Syntax, element::Element, reference::Labels, text::*};

/// Parses `text`, which starts at `offset` in the document. The hashes of the
/// labels looked up are added to `looked_up`.
pub(crate) fn parse(
    syntax: &Syntax,
    labels: Option<&Labels>,
    looked_up: &mut Vec<u64>,
    text: &[u16],
    offset: usize,
) -> Vec<Element> {
    let mut cx = InlineContext::new(syntax, labels, looked_up, text, offset);
    let mut pos = 0;
    while pos < text.len() {
        let unit = text[pos];
        // Most text is letters and ideographs, which start nothing.
        pos = if unit < 0x80 && cx.is_special(unit as u8) {
            cx.token(unit as u8, pos).unwrap_or(pos + 1)
        } else {
            pos + 1
        };
    }
    cx.resolve(0)
}

impl InlineContext<'_> {
    /// Reads the construct that starts at `pos` with `next`, if one does, and
    /// returns where it ends.
    fn token(&mut self, next: u8, pos: usize) -> Option<usize> {
        let syntax = self.syntax;
        match next {
            b'\\' => self.escape(pos),
            b'&' => entity_end(&self.text[..self.text.len().min(pos + 31)], pos + 1)
                .map(|end| self.add(NodeKind::Entity, pos, end, Vec::new())),
            b'`' => self.code(pos),
            b'<' => self.html_tag(pos),
            b'$' => self.math(pos),
            b'*' | b'_' => Some(self.emphasis(next, pos)),
            b'~' => {
                let strike = syntax.strikethrough && self.strikethrough(pos);
                if strike {
                    Some(pos + 2)
                } else {
                    let (node, mark) = (NodeKind::Subscript, NodeKind::SubscriptMark);
                    syntax
                        .subscript
                        .then(|| self.script(next, pos, node, mark))?
                }
            }
            b' ' => self.spaces(pos),
            b'^' => {
                if syntax.footnotes && self.at(pos + 1) == b'[' {
                    return Some(self.delimiter(
                        DelimiterKind::Footnote,
                        pos,
                        pos + 2,
                        true,
                        false,
                    ));
                }
                let (node, mark) = (NodeKind::Superscript, NodeKind::SuperscriptMark);
                syntax
                    .superscript
                    .then(|| self.script(next, pos, node, mark))?
            }
            b'[' => {
                if syntax.footnotes
                    && let Some(end) = self.footnote_reference(pos)
                {
                    return Some(end);
                }
                self.open_bracket(pos);
                Some(self.delimiter(DelimiterKind::Link, pos, pos + 1, true, false))
            }
            b'!' => {
                if self.at(pos + 1) != b'[' {
                    return None;
                }
                self.open_bracket(pos);
                Some(self.delimiter(DelimiterKind::Image, pos, pos + 2, true, false))
            }
            b']' => self.close_bracket(pos),
            b'+' => {
                let link = self.autolink(pos);
                link.or_else(|| self.pair(DelimiterKind::Inserted, next, pos))
            }
            b'=' => self.pair(DelimiterKind::Highlight, next, pos),
            _ => self.autolink(pos),
        }
    }

    fn escape(&mut self, pos: usize) -> Option<usize> {
        let escaped = self.at(pos + 1);
        let kind = match escaped {
            b'\n' => NodeKind::HardBreak,
            _ if escaped.is_ascii_punctuation() => NodeKind::Escape,
            _ => return None,
        };
        Some(self.add(kind, pos, pos + 2, Vec::new()))
    }

    /// Two or more spaces before a line break keep the break.
    fn spaces(&mut self, pos: usize) -> Option<usize> {
        let end = skip_while(self.text, pos, |unit| unit == 0x20);
        if self.at(end) == b'\n' && end >= pos + 2 {
            Some(self.add(NodeKind::HardBreak, pos, end + 1, Vec::new()))
        } else {
            Some(end)
        }
    }

    fn code(&mut self, pos: usize) -> Option<usize> {
        let tick = b'`' as u16;
        if pos > 0 && self.text[pos - 1] == tick {
            return None;
        }
        let start = skip_while(self.text, pos, |unit| unit == tick);
        let size = start - pos;
        let mut at = start;
        loop {
            at += self.text[at..].iter().position(|&unit| unit == tick)?;
            let end = skip_while(self.text, at, |unit| unit == tick);
            if end - at == size {
                let marks = vec![
                    self.token_element(NodeKind::CodeMark, pos, start),
                    self.token_element(NodeKind::CodeMark, at, end),
                ];
                return Some(self.add(NodeKind::InlineCode, pos, end, marks));
            }
            at = end;
        }
    }

    fn emphasis(&mut self, next: u8, pos: usize) -> usize {
        let end = skip_while(self.text, pos, |unit| unit == next as u16);
        let (opens, closes, after_mark, before_mark) = self.flanks(pos, end);
        let star = next == b'*';
        let kind = if star {
            DelimiterKind::Star
        } else {
            DelimiterKind::Underscore
        };
        self.delimiter(
            kind,
            pos,
            end,
            opens && (star || !closes || after_mark),
            closes && (star || !opens || before_mark),
        )
    }

    /// Whether the marks at `from..to` touch the text on their right, the text
    /// on their left, follow punctuation, and precede punctuation.
    fn flanks(&self, from: usize, to: usize) -> (bool, bool, bool, bool) {
        let before = from.checked_sub(1).map(|at| self.text[at]);
        let after = self.text.get(to).copied();
        let mark_before = before.is_some_and(is_punctuation);
        let mark_after = after.is_some_and(is_punctuation);
        let space_before = before.is_none_or(is_white);
        let space_after = after.is_none_or(is_white);
        (
            !space_after && (!mark_after || space_before || mark_before),
            !space_before && (!mark_before || space_after || mark_after),
            mark_before,
            mark_after,
        )
    }

    fn strikethrough(&mut self, pos: usize) -> bool {
        if self.at(pos + 1) != b'~' || self.at(pos + 2) == b'~' {
            return false;
        }
        let (opens, closes, ..) = self.flanks(pos, pos + 2);
        self.delimiter(DelimiterKind::Strikethrough, pos, pos + 2, opens, closes);
        true
    }
}
