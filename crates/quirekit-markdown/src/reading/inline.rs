//! Inline content: styles, links and objects.

use std::{collections::HashMap, sync::Arc};

use super::{Destination, Inline, Marks, Piece, Text, decode::decode, facts::Resolved};
use crate::{Node, NodeKind, normalize_label};

/// The address given to links that are still arriving.
pub(super) const PENDING: &str = "pending:";

/// The document around the block that is read.
pub(super) struct Context<'a> {
    pub text: &'a [u16],
    /// Where the top-level block starts.
    pub base: usize,
    pub resolved: &'a Resolved,
}

/// The source of a field, without the quote marks of continued lines.
fn field(node: Node, from: usize, to: usize, text: &[u16]) -> Vec<u16> {
    let (mut result, mut at) = (Vec::new(), from);
    for mark in node.children_of(NodeKind::QuoteMark) {
        if mark.from() >= at && mark.to() <= to {
            result.extend_from_slice(&text[at..mark.from()]);
            at = after_quote_mark(mark, text);
        }
    }
    result.extend_from_slice(&text[at.min(to)..to]);
    result
}

fn after_quote_mark(mark: Node, text: &[u16]) -> usize {
    mark.to() + usize::from(text.get(mark.to()) == Some(&(b' ' as u16)))
}

/// The two marks around the label of a link or image.
fn label_marks<'a>(node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let mut marks = node.children_of(NodeKind::LinkMark);
    Some((marks.next()?, marks.next()?))
}

/// The label a link looks up, or `None` when it has its own address.
pub(super) fn used_label(node: Node, text: &[u16]) -> Option<String> {
    let (first, second) = label_marks(node)?;
    let mut urls = node.children_of(NodeKind::URL);
    let has_url = urls.any(|url| url.from() >= second.to());
    if has_url || node.children_of(NodeKind::LinkMark).count() > 2 {
        return None;
    }
    let label = node.child(NodeKind::LinkLabel);
    let label = match label.filter(|label| label.to() - label.from() > 2) {
        Some(label) => field(label, label.from() + 1, label.to() - 1, text),
        None => field(node, first.to(), second.from(), text),
    };
    Some(normalize_label(&label))
}

fn address(url: Node, text: &[u16]) -> String {
    let source = String::from_utf16_lossy(&field(url, url.from(), url.to(), text));
    let bare = source
        .strip_prefix('<')
        .and_then(|url| url.strip_suffix('>'));
    encode(&decode(bare.unwrap_or(&source)))
}

fn title(node: Node, text: &[u16]) -> String {
    let title = node.child(NodeKind::LinkTitle);
    title.map_or_else(String::new, |title| {
        let inner = field(title, title.from() + 1, title.to() - 1, text);
        decode(&String::from_utf16_lossy(&inner))
    })
}

/// Percent-encodes what may not stand in an address.
fn encode(url: &str) -> String {
    let mut result = String::with_capacity(url.len());
    for byte in url.bytes() {
        if byte.is_ascii_alphanumeric() || b"!#$%&'()*+,-./:;=?@_~[]".contains(&byte) {
            result.push(byte as char);
        } else {
            result.push_str(&format!("%{byte:02X}"));
        }
    }
    result
}

/// The label and destination that `[label]: url "title"` defines.
pub(super) fn definition(node: Node, text: &[u16]) -> Option<(String, Arc<Destination>)> {
    let label = node.child(NodeKind::LinkLabel)?;
    let url = node.child(NodeKind::URL)?;
    let destination = Destination {
        url: address(url, text),
        title: title(node, text),
    };
    let label = field(label, label.from() + 1, label.to() - 1, text);
    Some((normalize_label(&label), Arc::new(destination)))
}

/// The part before `:` of an address that has one.
fn scheme(url: &str) -> Option<&str> {
    let end = url.find([':', '/', '?', '#'])?;
    url[end..].starts_with(':').then_some(&url[..end])
}

fn is_one_of(scheme: &str, allowed: &[&str]) -> bool {
    allowed.iter().any(|name| name.eq_ignore_ascii_case(scheme))
}

/// Inline HTML that only styles text.
fn html_style(tag: &str) -> Option<Marks> {
    Some(match tag {
        "b" | "strong" => Marks::BOLD,
        "i" | "em" => Marks::ITALIC,
        "s" | "del" => Marks::STRIKE,
        "u" | "ins" => Marks::UNDERLINE,
        "mark" => Marks::HIGHLIGHT,
        "sub" => Marks::SUBSCRIPT,
        "sup" => Marks::SUPERSCRIPT,
        _ => return None,
    })
}

/// How the text being read is set.
#[derive(Clone, Default)]
struct Style {
    marks: Marks,
    link: Option<Arc<Destination>>,
}

impl Context<'_> {
    pub fn source(&self, from: usize, to: usize) -> String {
        String::from_utf16_lossy(&self.text[from..to])
    }

    /// The text of `node` between two positions.
    pub fn read(&self, node: Node, from: usize, to: usize) -> Text {
        let mut out = Pieces::default();
        self.children(node, from, to, &Style::default(), &mut out);
        out.finish()
    }

    fn children(&self, node: Node, from: usize, to: usize, style: &Style, out: &mut Pieces) {
        let mut at = from;
        let closing = self.html_pairs(node);
        let mut html: Vec<(usize, Style)> = Vec::new();
        for child in node.children() {
            if child.to() <= at || child.from() >= to {
                continue;
            }
            let current = html.last().map_or(style, |(_, style)| style);
            if child.from() > at {
                out.text(&self.source(at, child.from()), current);
            }
            at = child.to();
            if child.kind() == NodeKind::QuoteMark {
                at = after_quote_mark(child, self.text);
            } else if html.last().is_some_and(|(end, _)| *end == child.from()) {
                html.pop();
            } else if let Some(&(end, marks)) = closing.get(&child.from()) {
                let mut style = current.clone();
                style.marks = style.marks | marks;
                html.push((end, style));
            } else {
                let current = current.clone();
                self.node(child, &current, out);
            }
        }
        if at < to {
            out.text(&self.source(at, to), style);
        }
    }

    /// Styling tags that are closed again, by where they open: where they
    /// close and what they mean.
    fn html_pairs(&self, node: Node) -> HashMap<usize, (usize, Marks)> {
        let (mut open, mut pairs) = (Vec::new(), HashMap::new());
        for tag in node.children_of(NodeKind::HTMLTag) {
            let source = self.source(tag.from(), tag.to()).to_ascii_lowercase();
            let Some(name) = source
                .strip_prefix('<')
                .and_then(|tag| tag.strip_suffix('>'))
            else {
                continue;
            };
            match name.strip_prefix('/') {
                Some(name) => {
                    if let Some(at) = open.iter().rposition(|(other, _)| other == name) {
                        let (_, from) = open[at];
                        open.truncate(at);
                        let marks = html_style(name).unwrap_or_default();
                        pairs.insert(from, (tag.from(), marks));
                    }
                }
                None if html_style(name).is_some() => open.push((name.to_owned(), tag.from())),
                None => {}
            }
        }
        pairs
    }

    fn node(&self, node: Node, style: &Style, out: &mut Pieces) {
        use NodeKind::*;
        let marked = |marks| Style {
            marks: style.marks | marks,
            link: style.link.clone(),
        };
        let marks = match node.kind() {
            StrongEmphasis => Marks::BOLD,
            Emphasis => Marks::ITALIC,
            Strikethrough => Marks::STRIKE,
            InsertedText => Marks::UNDERLINE,
            Highlight => Marks::HIGHLIGHT,
            Subscript => Marks::SUBSCRIPT,
            Superscript => Marks::SUPERSCRIPT,
            EmphasisMark | StrikethroughMark | CodeMark | HeaderMark | ListMark | SubscriptMark
            | SuperscriptMark | InsertedTextMark | HighlightMark | DefinitionMark | TaskMarker => {
                return;
            }
            HardBreak => return out.push(Inline::Break, style),
            Escape | Entity => {
                return out.literal(decode(&self.source(node.from(), node.to())), style);
            }
            InlineCode => return out.push(Inline::Code(self.inline_code(node)), style),
            HTMLTag => {
                let source = self.source(node.from(), node.to());
                let name = source.trim_matches(['<', '>', '/']).trim_end();
                return match name.eq_ignore_ascii_case("br") {
                    true => out.push(Inline::Break, style),
                    false => out.literal(source, style),
                };
            }
            InlineMath => {
                let mut marks = node.children_of(InlineMathMark);
                if let (Some(open), Some(close)) = (marks.next(), marks.next()) {
                    let latex = self.source(open.to(), close.from());
                    return out.push(Inline::Math(latex), style);
                }
                return out.literal(self.source(node.from(), node.to()), style);
            }
            FootnoteReference => {
                return match self.resolved.notes.get(&(node.from() - self.base)) {
                    Some(&number) => out.push(Inline::Footnote(number), style),
                    None => out.literal(self.source(node.from(), node.to()), style),
                };
            }
            InlineFootnote => {
                let number = self.resolved.notes.get(&(node.from() - self.base));
                out.literal(format!("[{}: ", number.copied().unwrap_or_default()), style);
                self.children(node, node.from() + 2, node.to() - 1, style, out);
                return out.literal("]".to_owned(), style);
            }
            Link | Image => return self.link(node, style, out),
            Autolink | URL => return self.autolink(node, style, out),
            _ => return out.literal(self.source(node.from(), node.to()), style),
        };
        self.children(node, node.from(), node.to(), &marked(marks), out);
    }

    fn inline_code(&self, node: Node) -> String {
        let marks: Vec<_> = node.children_of(NodeKind::CodeMark).collect();
        let from = marks.first().map_or(node.from(), Node::to);
        let to = marks.last().map_or(node.to(), Node::from);
        let code = String::from_utf16_lossy(&field(node, from, to.max(from), self.text));
        let code = code.replace('\n', " ");
        let inner = code
            .strip_prefix(' ')
            .and_then(|code| code.strip_suffix(' '));
        match inner {
            Some(inner) if !code.trim().is_empty() => inner.to_owned(),
            _ => code,
        }
    }

    fn autolink(&self, node: Node, style: &Style, out: &mut Pieces) {
        let token = match node.kind() {
            NodeKind::URL => Some(node),
            _ => node.child(NodeKind::URL),
        };
        let shown = token.unwrap_or(node);
        let label = self.source(shown.from(), shown.to());
        let url = match scheme(&label) {
            Some(_) => label.clone(),
            None if label.to_ascii_lowercase().starts_with("www.") => format!("http://{label}"),
            None => format!("mailto:{label}"),
        };
        let mut style = style.clone();
        if style.link.is_none()
            && is_one_of(scheme(&url).unwrap_or(""), &["http", "https", "mailto"])
        {
            style.link = Some(Arc::new(Destination {
                url: encode(&url),
                title: String::new(),
            }));
        }
        out.literal(label, &style);
    }

    fn link(&self, node: Node, style: &Style, out: &mut Pieces) {
        let source = || self.source(node.from(), node.to());
        let Some((first, second)) = label_marks(node) else {
            return out.literal(source(), style);
        };
        let destination = match used_label(node, self.text) {
            Some(label) => self.resolved.links.get(&label).cloned(),
            None => {
                let mut urls = node.children_of(NodeKind::URL);
                let url = urls.find(|url| url.from() >= second.to());
                Some(Arc::new(Destination {
                    url: url.map_or_else(String::new, |url| address(url, self.text)),
                    title: title(node, self.text),
                }))
            }
        };
        let Some(destination) = destination else {
            return out.literal(source(), style);
        };
        let scheme = scheme(&destination.url);
        if node.kind() == NodeKind::Image {
            let allowed = ["http", "https", "data"];
            if scheme.is_some_and(|scheme| !is_one_of(scheme, &allowed)) {
                return out.literal(source(), style);
            }
            let alt = decode(&self.source(first.to(), second.from()));
            let url = destination.url.clone();
            return out.push(Inline::Image { url, alt }, style);
        }
        let mut style = style.clone();
        if destination.url == PENDING {
            style.link = Some(Arc::new(Destination {
                url: String::new(),
                title: String::new(),
            }));
        } else if let Some(scheme) = scheme {
            if !is_one_of(scheme, &["http", "https", "mailto"]) {
                return out.literal(source(), &style);
            }
            style.link = Some(destination);
        }
        self.children(node, first.to(), second.from(), &style, out);
    }
}

/// Collects pieces, joining text set alike and collapsing white space.
#[derive(Default)]
struct Pieces(Vec<Piece>);

/// Whether a line break next to the character needs no space in its place.
fn is_wide(character: char) -> bool {
    matches!(character, '\u{2e80}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{ff00}'..='\u{ff60}' | '\u{20000}'..='\u{3ffff}')
}

impl Pieces {
    /// Adds source text, in which white space collapses.
    fn text(&mut self, source: &str, style: &Style) {
        let mut result = String::with_capacity(source.len());
        let mut rest = source.chars().peekable();
        while let Some(character) = rest.next() {
            if !matches!(character, ' ' | '\t' | '\n') {
                result.push(character);
                continue;
            }
            let mut broken = character == '\n';
            while let Some(next) = rest.next_if(|next| matches!(next, ' ' | '\t' | '\n')) {
                broken |= next == '\n';
            }
            let before = result.chars().next_back().or_else(|| self.last_character());
            let joined =
                broken && before.is_some_and(is_wide) && rest.peek().copied().is_some_and(is_wide);
            if !joined && before != Some(' ') && before != Some('\n') {
                result.push(' ');
            }
        }
        self.literal(result, style);
    }

    /// The character before what is added next; a line break at the start.
    fn last_character(&self) -> Option<char> {
        match self.0.last().map(|piece| &piece.content) {
            Some(Inline::Text(text)) => text.chars().next_back(),
            None | Some(Inline::Break) => Some('\n'),
            _ => None,
        }
    }

    fn literal(&mut self, text: String, style: &Style) {
        if text.is_empty() {
            return;
        }
        if let Some(last) = self.0.last_mut()
            && last.marks == style.marks
            && last.link == style.link
            && let Inline::Text(before) = &mut last.content
        {
            return before.push_str(&text);
        }
        self.push(Inline::Text(text), style);
    }

    fn push(&mut self, content: Inline, style: &Style) {
        self.0.push(Piece {
            content,
            marks: style.marks,
            link: style.link.clone(),
        });
    }

    fn finish(mut self) -> Text {
        if let Some(last) = self.0.last_mut()
            && let Inline::Text(text) = &mut last.content
        {
            text.truncate(text.trim_end_matches(' ').len());
            if text.is_empty() {
                self.0.pop();
            }
        }
        Text(self.0)
    }
}
