use crate::{NodeKind, tree::Inline};

/// Nested constructs deeper than this stay plain text, which bounds the stack
/// that trees need.
pub(crate) const DEEPEST: u16 = 100;

/// A node being put together, with positions in the document.
#[derive(Clone, Debug)]
pub(crate) struct Element {
    pub kind: NodeKind,
    /// How many levels of children there are.
    pub depth: u16,
    pub from: usize,
    pub to: usize,
    pub children: Vec<Element>,
}

impl Element {
    pub fn token(kind: NodeKind, from: usize, to: usize) -> Element {
        Element::new(kind, from, to, Vec::new())
    }

    pub fn new(kind: NodeKind, from: usize, to: usize, children: Vec<Element>) -> Element {
        let depth = children.iter().map(|child| child.depth + 1).max();
        Element {
            kind,
            depth: depth.unwrap_or(0),
            from,
            to,
            children,
        }
    }
}

/// Lays the elements out in document order, relative to `start`.
pub(crate) fn flatten(elements: &[Element], start: usize) -> Vec<Inline> {
    fn count(elements: &[Element]) -> usize {
        let nested = elements.iter().map(|element| count(&element.children));
        elements.len() + nested.sum::<usize>()
    }
    fn write(elements: &[Element], start: usize, into: &mut Vec<Inline>) {
        for element in elements {
            let at = into.len();
            into.push(Inline {
                kind: element.kind,
                from: (element.from - start) as u32,
                to: (element.to - start) as u32,
                end: 0,
            });
            write(&element.children, start, into);
            into[at].end = into.len() as u32;
        }
    }
    let mut result = Vec::with_capacity(count(elements));
    write(elements, start, &mut result);
    result
}

/// Puts container markup, such as the quote marks of a paragraph's later
/// lines, where it belongs among a block's inline elements.
pub(crate) fn inject_marks(mut elements: Vec<Element>, marks: &[Element]) -> Vec<Element> {
    let mut at = 0;
    for mark in marks {
        while at < elements.len() && elements[at].to < mark.to {
            at += 1;
        }
        if at < elements.len() && elements[at].from < mark.from {
            let element = &mut elements[at];
            let children = std::mem::take(&mut element.children);
            element.children = inject_marks(children, std::slice::from_ref(mark));
            element.depth = element.depth.max(1);
        } else {
            elements.insert(at, mark.clone());
            at += 1;
        }
    }
    elements
}
