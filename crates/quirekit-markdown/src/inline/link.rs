use super::context::{Delimiter, DelimiterKind, InlineContext, Part};
use crate::{
    NodeKind,
    element::{DEEPEST, Element},
    reference::{LONGEST_LABEL, label_hash},
    text::*,
};

/// Part of a link that was looked for.
pub(crate) enum Found {
    Element(Element),
    /// There is something else.
    Nothing,
    /// The text ends before that is decided.
    Unfinished,
}

/// A destination, with or without angle brackets.
pub(crate) fn link_url(text: &[u16], from: usize, offset: usize) -> Found {
    let url = |to| Found::Element(Element::token(NodeKind::URL, offset + from, offset + to));
    if unit_at(text, from) == b'<' as u16 {
        for (at, &unit) in text.iter().enumerate().skip(from + 1) {
            match ascii(unit) {
                b'>' => return url(at + 1),
                b'<' | b'\n' => return Found::Nothing,
                _ => {}
            }
        }
        return Found::Unfinished;
    }
    let (mut depth, mut escaped, mut at) = (0, false, from);
    while at < text.len() && !is_space(text[at]) {
        if escaped {
            escaped = false;
        } else {
            match ascii(text[at]) {
                b'(' => depth += 1,
                b')' if depth == 0 => break,
                b')' => depth -= 1,
                b'\\' => escaped = true,
                _ => {}
            }
        }
        at += 1;
    }
    if at > from {
        url(at)
    } else if at >= text.len() {
        Found::Unfinished
    } else {
        Found::Nothing
    }
}

pub(crate) fn link_title(text: &[u16], from: usize, offset: usize) -> Found {
    let close = match ascii(unit_at(text, from)) {
        b'(' => b')',
        quote @ (b'"' | b'\'') => quote,
        _ => return Found::Nothing,
    };
    let mut escaped = false;
    for (at, &unit) in text.iter().enumerate().skip(from + 1) {
        if escaped {
            escaped = false;
        } else if unit == close as u16 {
            let (from, to) = (offset + from, offset + at + 1);
            return Found::Element(Element::token(NodeKind::LinkTitle, from, to));
        } else if unit == b'\\' as u16 {
            escaped = true;
        }
    }
    Found::Unfinished
}

/// A label in brackets. `filled` rejects one of only white space.
pub(crate) fn link_label(text: &[u16], from: usize, offset: usize, mut filled: bool) -> Found {
    let (mut escaped, start) = (false, from + 1);
    let end = text.len().min(start + LONGEST_LABEL);
    for (at, &unit) in text.iter().enumerate().take(end).skip(start) {
        if escaped {
            escaped = false;
        } else if unit == b']' as u16 {
            if filled {
                return Found::Nothing;
            }
            let (from, to) = (offset + from, offset + at + 1);
            return Found::Element(Element::token(NodeKind::LinkLabel, from, to));
        } else {
            filled &= is_space(unit);
            if unit == b'[' as u16 {
                return Found::Nothing;
            }
            escaped = unit == b'\\' as u16;
        }
    }
    Found::Unfinished
}

/// The parenthesized part of a link whose `(` is at `from`: the destination
/// and title, and the position of the closing parenthesis.
fn inline_target(
    text: &[u16],
    from: usize,
    offset: usize,
) -> Option<(Option<Element>, Option<Element>, usize)> {
    let mut pos = skip_space(text, from + 1);
    let (mut url, mut title) = (None, None);
    if let Found::Element(found) = link_url(text, pos, offset) {
        let end = found.to - offset;
        url = Some(found);
        pos = skip_space(text, end);
        // The two must be separated by white space.
        if pos != end
            && let Found::Element(found) = link_title(text, pos, offset)
        {
            pos = skip_space(text, found.to - offset);
            title = Some(found);
        }
    }
    (unit_at(text, pos) == b')' as u16).then_some((url, title, pos))
}

/// Where a parenthesized target that starts at `from` ends, read with the
/// quoting rules of both its parts, so that a link in text that is not one yet
/// does not swallow what follows.
fn target_end(text: &[u16], from: usize) -> Option<usize> {
    let start = skip_space(text, from + 1);
    let end = if unit_at(text, start) == b'<' as u16 {
        let mut at = start + 1;
        loop {
            match ascii(*text.get(at)?) {
                b'>' => break at + 1,
                b'\n' => return None,
                b'\\' => at += 2,
                _ => at += 1,
            }
        }
    } else {
        let (mut depth, mut at) = (0, start);
        while at < text.len() && !is_white(text[at]) {
            match ascii(text[at]) {
                b')' if depth == 0 => break,
                b'\\' => at += 1,
                b'(' => depth += 1,
                b')' => depth -= 1,
                _ => {}
            }
            at += 1;
        }
        at
    };
    let title = skip_space(text, end);
    let close = match ascii(unit_at(text, title)) {
        b')' => return Some(title + 1),
        _ if title == end => return None,
        b'(' => b')',
        quote @ (b'"' | b'\'') => quote,
        _ => return None,
    };
    let mut at = title + 1;
    while *text.get(at)? != close as u16 {
        at += if text[at] == b'\\' as u16 { 2 } else { 1 };
    }
    let end = skip_space(text, at + 1);
    (unit_at(text, end) == b')' as u16).then_some(end + 1)
}

/// The label right after a link's text, without its brackets.
fn following_label(text: &[u16], from: usize) -> Option<&[u16]> {
    let start = from + 1;
    let mut at = start;
    loop {
        match ascii(*text.get(at)?) {
            b']' => break,
            b'[' => return None,
            b'\\' => at += 2,
            _ => at += 1,
        }
        if at - start > LONGEST_LABEL {
            return None;
        }
    }
    Some(&text[start..at])
}

fn too_deep(content: &[Element]) -> bool {
    content.iter().any(|element| element.depth >= DEEPEST)
}

impl InlineContext<'_> {
    pub fn open_bracket(&mut self, pos: usize) {
        if self.labels.is_some() {
            self.brackets.push(pos);
        }
    }

    pub fn close_bracket(&mut self, pos: usize) -> Option<usize> {
        let link = self
            .opening(DelimiterKind::Link)
            .max(self.opening(DelimiterKind::Image));
        if self.syntax.footnotes
            && let Some(index) = self.opening(DelimiterKind::Footnote)
            && link.is_none_or(|link| link < index)
            && let Part::Delimiter(open) = self.parts[index]
        {
            return Some(self.inline_footnote(index, open, pos));
        }
        if self.labels.is_some() {
            let opened = self.brackets.pop();
            if let Some(index) = link
                && let Part::Delimiter(open) = self.parts[index]
                && opened == Some(open.from)
                && !self.is_link(open, pos)
            {
                let content = self.take(index);
                self.parts.extend(content.into_iter().map(Part::Element));
                return Some(pos + 1);
            }
        }
        self.finish_link(pos)
    }

    fn inline_footnote(&mut self, index: usize, open: Delimiter, pos: usize) -> usize {
        let inner = self.take(index);
        if too_deep(&inner) {
            self.parts.extend(inner.into_iter().map(Part::Element));
            return pos + 1;
        }
        let mark = NodeKind::InlineFootnoteMark;
        let mut content = vec![self.token_element(mark, open.from, open.to)];
        content.extend(inner);
        content.push(self.token_element(NodeKind::InlineFootnoteMark, pos, pos + 1));
        self.add(NodeKind::InlineFootnote, open.from, pos + 1, content)
    }

    /// Whether the brackets from `open` to `pos` have a target of their own or
    /// a defined label.
    fn is_link(&mut self, open: Delimiter, pos: usize) -> bool {
        let text = self.text;
        let after = self.at(pos + 1);
        if after == b'('
            && target_end(text, pos + 1)
                .is_some_and(|end| inline_target(&text[..end], pos + 1, 0).is_some())
        {
            return true;
        }
        let label = (after == b'[')
            .then(|| following_label(text, pos + 1))
            .flatten()
            .filter(|label| !label.is_empty())
            .unwrap_or(&text[open.to..pos]);
        if label.len() > LONGEST_LABEL {
            return false;
        }
        let label = label_hash(label);
        self.looked_up.push(label);
        self.labels.is_some_and(|labels| labels.contains(label))
    }

    /// Makes a link or an image of the text since the last opening bracket.
    fn finish_link(&mut self, pos: usize) -> Option<usize> {
        let is_bracket = |part: &Part| {
            matches!(part, Part::Delimiter(delimiter)
                if matches!(delimiter.kind, DelimiterKind::Link | DelimiterKind::Image))
        };
        let index = self.parts.iter().rposition(is_bracket)?;
        let Part::Delimiter(open) = self.parts[index] else {
            return None;
        };
        let empty = skip_space(self.text, open.to) == pos;
        let followed = matches!(self.at(pos + 1), b'(' | b'[');
        if !open.opens || empty && !followed {
            self.parts[index] = Part::Gone;
            return None;
        }
        let content = self.take(index);
        if too_deep(&content) {
            self.parts.extend(content.into_iter().map(Part::Element));
            return Some(pos + 1);
        }
        let (element, end) = self.link(open, content, pos + 1);
        self.parts.push(Part::Element(element));
        // Links do not nest, so no earlier bracket can open one any more.
        if open.kind == DelimiterKind::Link {
            for part in &mut self.parts[..index] {
                if let Part::Delimiter(delimiter) = part
                    && delimiter.kind == DelimiterKind::Link
                {
                    delimiter.opens = false;
                }
            }
        }
        Some(end)
    }

    fn link(&self, open: Delimiter, content: Vec<Element>, after: usize) -> (Element, usize) {
        let mark = |from, to| self.token_element(NodeKind::LinkMark, from, to);
        let mut children = vec![mark(open.from, open.to)];
        children.extend(content);
        children.push(mark(after - 1, after));
        let mut end = after;
        match self.at(after) {
            b'(' => {
                if let Some((url, title, close)) = inline_target(self.text, after, self.offset) {
                    end = close + 1;
                    children.push(mark(after, after + 1));
                    children.extend(url);
                    children.extend(title);
                    children.push(mark(close, end));
                }
            }
            b'[' => {
                if let Found::Element(label) = link_label(self.text, after, self.offset, false) {
                    end = label.to - self.offset;
                    children.push(label);
                }
            }
            _ => {}
        }
        let kind = if open.kind == DelimiterKind::Image {
            NodeKind::Image
        } else {
            NodeKind::Link
        };
        (self.element(kind, open.from, end, children), end)
    }
}
