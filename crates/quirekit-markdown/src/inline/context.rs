use crate::{
    NodeKind, Syntax,
    element::{DEEPEST, Element},
    reference::Labels,
    text::*,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum DelimiterKind {
    Star,
    Underscore,
    Strikethrough,
    Inserted,
    Highlight,
    Link,
    Image,
    Footnote,
}

impl DelimiterKind {
    /// The node made of the text between two such delimiters, and its marks.
    /// The others are matched when their closing bracket is found.
    fn node(self) -> Option<(NodeKind, NodeKind)> {
        Some(match self {
            Self::Star | Self::Underscore => (NodeKind::Emphasis, NodeKind::EmphasisMark),
            Self::Strikethrough => (NodeKind::Strikethrough, NodeKind::StrikethroughMark),
            Self::Inserted => (NodeKind::InsertedText, NodeKind::InsertedTextMark),
            Self::Highlight => (NodeKind::Highlight, NodeKind::HighlightMark),
            Self::Link | Self::Image | Self::Footnote => return None,
        })
    }

    fn is_emphasis(self) -> bool {
        matches!(self, Self::Star | Self::Underscore)
    }
}

/// Marks that may turn out to be the start or end of something.
#[derive(Clone, Copy, Debug)]
pub(super) struct Delimiter {
    pub kind: DelimiterKind,
    pub from: usize,
    pub to: usize,
    pub opens: bool,
    pub closes: bool,
}

#[derive(Debug)]
pub(super) enum Part {
    /// Taken by something around it.
    Gone,
    Element(Element),
    Delimiter(Delimiter),
}

/// The text being parsed. Positions are relative to it, except those in
/// elements.
pub(super) struct InlineContext<'a> {
    pub syntax: &'a Syntax,
    pub labels: Option<&'a Labels>,
    pub looked_up: &'a mut Vec<u64>,
    pub text: &'a [u16],
    pub offset: usize,
    pub parts: Vec<Part>,
    /// Where the brackets not closed yet opened, to tell whether a closing one
    /// matches the last link delimiter.
    pub brackets: Vec<usize>,
    special: [bool; 128],
}

/// What a web or mail address may contain where one is tried.
const ADDRESS: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.-";

impl<'a> InlineContext<'a> {
    pub fn new(
        syntax: &'a Syntax,
        labels: Option<&'a Labels>,
        looked_up: &'a mut Vec<u64>,
        text: &'a [u16],
        offset: usize,
    ) -> Self {
        let mut special = [false; 128];
        let mut mark = |units: &[u8]| {
            for &unit in units {
                special[unit as usize] = true;
            }
        };
        mark(b"\\&`<*_ [!]");
        for (enabled, units) in [
            (syntax.math, b"$".as_slice()),
            (syntax.strikethrough || syntax.subscript, b"~"),
            (syntax.superscript || syntax.footnotes, b"^"),
            (syntax.inserted, b"+"),
            (syntax.highlight, b"="),
        ] {
            if enabled {
                mark(units);
            }
        }
        if syntax.autolinks {
            // Addresses need one of these, which most text lacks.
            if text.contains(&(b'@' as u16)) {
                mark(ADDRESS);
                mark(b"+");
            } else if text.contains(&(b'.' as u16)) {
                mark(b"wh");
            }
        }
        InlineContext {
            syntax,
            labels,
            looked_up,
            text,
            offset,
            parts: Vec::new(),
            brackets: Vec::new(),
            special,
        }
    }

    pub fn is_special(&self, unit: u8) -> bool {
        self.special[unit as usize]
    }

    /// The ASCII character at `pos`, 0 past the end and 255 for any other.
    pub fn at(&self, pos: usize) -> u8 {
        ascii(unit_at(self.text, pos))
    }

    pub fn token_element(&self, kind: NodeKind, from: usize, to: usize) -> Element {
        Element::token(kind, self.offset + from, self.offset + to)
    }

    pub fn element(
        &self,
        kind: NodeKind,
        from: usize,
        to: usize,
        children: Vec<Element>,
    ) -> Element {
        Element::new(kind, self.offset + from, self.offset + to, children)
    }

    /// Adds an element and returns where it ends.
    pub fn add(&mut self, kind: NodeKind, from: usize, to: usize, children: Vec<Element>) -> usize {
        self.parts
            .push(Part::Element(self.element(kind, from, to, children)));
        to
    }

    pub fn delimiter(
        &mut self,
        kind: DelimiterKind,
        from: usize,
        to: usize,
        opens: bool,
        closes: bool,
    ) -> usize {
        self.parts.push(Part::Delimiter(Delimiter {
            kind,
            from,
            to,
            opens,
            closes,
        }));
        to
    }

    /// The last open delimiter of this kind.
    pub fn opening(&self, kind: DelimiterKind) -> Option<usize> {
        self.parts.iter().rposition(|part| {
            matches!(part, Part::Delimiter(delimiter) if delimiter.kind == kind && delimiter.opens)
        })
    }

    /// Removes everything from the part at `index` on and returns it as
    /// finished elements.
    pub fn take(&mut self, index: usize) -> Vec<Element> {
        let content = self.resolve(index);
        self.parts.truncate(index);
        content
    }

    /// Matches closing delimiters with opening ones among the parts from
    /// `from` on, and takes the resulting elements out.
    pub fn resolve(&mut self, from: usize) -> Vec<Element> {
        // Before this position no delimiter of the kind can open any more.
        let mut exhausted = [0; 8];
        let mut at = from;
        while at < self.parts.len() {
            if let Part::Delimiter(close) = self.parts[at]
                && close.closes
                && let Some((node, mark)) = close.kind.node()
            {
                at = self.close(from, at, close, node, mark, &mut exhausted);
            }
            at += 1;
        }
        self.parts[from..]
            .iter_mut()
            .filter_map(|part| match std::mem::replace(part, Part::Gone) {
                Part::Element(element) => Some(element),
                _ => None,
            })
            .collect()
    }

    /// Matches the closing delimiter at `at`. Returns the index of the element
    /// made, after which to go on.
    fn close(
        &mut self,
        from: usize,
        at: usize,
        close: Delimiter,
        mut node: NodeKind,
        mark: NodeKind,
        exhausted: &mut [usize; 8],
    ) -> usize {
        let emphasis = close.kind.is_emphasis();
        let close_size = close.to - close.from;
        let limit = &mut exhausted[close.kind as usize];
        let mut candidates = false;
        let mut found = None;
        for index in (from..at).rev() {
            let Part::Delimiter(open) = self.parts[index] else {
                continue;
            };
            if open.from < *limit {
                break;
            }
            if !open.opens || open.kind != close.kind {
                continue;
            }
            candidates = true;
            // Marks that could both open and close match only when their sizes
            // do not add up to a multiple of three by chance.
            let open_size = open.to - open.from;
            let ambiguous = emphasis
                && (close.opens || open.closes)
                && (open_size + close_size).is_multiple_of(3)
                && !(open_size.is_multiple_of(3) && close_size.is_multiple_of(3));
            if !ambiguous {
                found = Some((index, open));
                break;
            }
        }
        let Some((index, open)) = found else {
            if !candidates {
                *limit = close.from;
            }
            return at;
        };
        let (mut start, mut end) = (open.from, close.to);
        if emphasis {
            let size = 2.min(open.to - open.from).min(close_size);
            start = open.to - size;
            end = close.from + size;
            if size == 2 {
                node = NodeKind::StrongEmphasis;
            }
        }
        let mut content = vec![self.token_element(mark, start, open.to)];
        for part in &mut self.parts[index + 1..at] {
            if let Part::Element(element) = std::mem::replace(part, Part::Gone) {
                content.push(element);
            }
        }
        content.push(self.token_element(mark, close.from, end));
        let element = self.element(node, start, end, content);
        self.parts[index] = if open.from != start {
            Part::Delimiter(Delimiter { to: start, ..open })
        } else {
            Part::Gone
        };
        if element.depth > DEEPEST {
            // Too deep to nest further: keep the inner elements as they are.
            let mut children = element.children;
            let inner = children.drain(1..children.len() - 1).collect::<Vec<_>>();
            let count = inner.len();
            self.parts
                .splice(index + 1..at + 1, inner.into_iter().map(Part::Element));
            return index + count;
        }
        if close.to != end {
            let rest = Delimiter { from: end, ..close };
            self.parts[at] = Part::Element(element);
            self.parts.insert(at + 1, Part::Delimiter(rest));
        } else {
            self.parts[at] = Part::Element(element);
        }
        at
    }
}
