use super::{BlockContext, Start, line::Line};
use crate::{NodeKind, inline::attributes_end, text::*};

/// How a block of HTML starts, which decides where it ends.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum HtmlStart {
    /// `<script>`, `<pre>` or `<style>`
    Raw,
    Comment,
    Instruction,
    Declaration,
    CharacterData,
    /// A tag of the known block elements.
    Element,
    /// Any other complete tag alone on its line.
    Tag,
}

const ELEMENTS: &[&str] = &[
    "address",
    "article",
    "aside",
    "base",
    "basefont",
    "blockquote",
    "body",
    "caption",
    "center",
    "col",
    "colgroup",
    "dd",
    "details",
    "dialog",
    "dir",
    "div",
    "dl",
    "dt",
    "fieldset",
    "figcaption",
    "figure",
    "footer",
    "form",
    "frame",
    "frameset",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "head",
    "header",
    "hr",
    "html",
    "iframe",
    "legend",
    "li",
    "link",
    "main",
    "menu",
    "menuitem",
    "nav",
    "noframes",
    "ol",
    "optgroup",
    "option",
    "p",
    "param",
    "section",
    "source",
    "summary",
    "table",
    "tbody",
    "td",
    "tfoot",
    "th",
    "thead",
    "title",
    "tr",
    "track",
    "ul",
];

const RAW: &[&str] = &["script", "pre", "style"];

fn tag_name(text: &[u16], from: usize, names: &[&str]) -> Option<usize> {
    let end = skip_while(text, from, is_alphanumeric);
    names
        .iter()
        .any(|name| name.len() == end - from && starts_with_ignore_case(text, from, name))
        .then_some(end)
}

fn is_complete_tag(text: &[u16]) -> bool {
    let closing = unit_at(text, 1) == b'/' as u16;
    let name = if closing { 2 } else { 1 };
    if !is_letter(unit_at(text, name)) {
        return false;
    }
    let mut at = skip_while(text, name, |unit| is_word(unit) || unit == b'-' as u16);
    if !closing {
        at = attributes_end(text, at, false);
    }
    at = skip_while(text, at, is_white);
    unit_at(text, at) == b'>' as u16 && skip_while(text, at + 1, is_white) == text.len()
}

pub(super) fn html_start(line: &Line) -> Option<HtmlStart> {
    let text = line.rest();
    if line.next() != b'<' {
        return None;
    }
    if let Some(end) = tag_name(text, 1, RAW)
        && text
            .get(end)
            .is_none_or(|&unit| is_white(unit) || unit == b'>' as u16)
    {
        return Some(HtmlStart::Raw);
    }
    if starts_with(text, 1, "!--") {
        return Some(HtmlStart::Comment);
    }
    match ascii(unit_at(text, 1)) {
        b'?' => return Some(HtmlStart::Instruction),
        b'!' if ascii(unit_at(text, 2)).is_ascii_uppercase() => {
            return Some(HtmlStart::Declaration);
        }
        _ => {}
    }
    if starts_with(text, 1, "![CDATA[") {
        return Some(HtmlStart::CharacterData);
    }
    let name = if unit_at(text, 1) == b'/' as u16 {
        2
    } else {
        1
    };
    if let Some(end) = tag_name(text, name, ELEMENTS)
        && (text
            .get(end)
            .is_none_or(|&unit| is_white(unit) || unit == b'>' as u16)
            || starts_with(text, end, "/>"))
    {
        return Some(HtmlStart::Element);
    }
    is_complete_tag(text).then_some(HtmlStart::Tag)
}

fn ends(start: HtmlStart, text: &[u16]) -> bool {
    match start {
        HtmlStart::Raw => (0..text.len()).any(|at| {
            starts_with(text, at, "</")
                && RAW.iter().any(|name| {
                    starts_with_ignore_case(text, at + 2, name)
                        && unit_at(text, at + 2 + name.len()) == b'>' as u16
                })
        }),
        HtmlStart::Comment => find(text, 0, "-->").is_some(),
        HtmlStart::Instruction => find(text, 0, "?>").is_some(),
        HtmlStart::Declaration => text.contains(&(b'>' as u16)),
        HtmlStart::CharacterData => find(text, 0, "]]>").is_some(),
        HtmlStart::Element | HtmlStart::Tag => text.iter().all(|&unit| is_blank(unit)),
    }
}

impl BlockContext<'_> {
    pub(super) fn html_block(&mut self) -> Start {
        let Some(start) = html_start(&self.state.line) else {
            return Start::Nothing;
        };
        let from = self.place(self.state.line.pos);
        let mut content = Vec::new();
        // The line that ends a block of known elements is a blank one after
        // it; the others end with their closing line.
        let mut closed_by_line = !matches!(start, HtmlStart::Element | HtmlStart::Tag);
        while !ends(start, &self.state.line.text) && self.next_line() {
            if self.state.line.depth < self.state.stack.len() {
                closed_by_line = false;
                break;
            }
            content.append(&mut self.state.line.markers);
        }
        if closed_by_line {
            self.next_line();
        }
        let kind = match start {
            HtmlStart::Comment => NodeKind::CommentBlock,
            HtmlStart::Instruction => NodeKind::ProcessingInstructionBlock,
            _ => NodeKind::HTMLBlock,
        };
        self.add_leaf(kind, from, self.previous_end(), &content);
        Start::Finished
    }
}
