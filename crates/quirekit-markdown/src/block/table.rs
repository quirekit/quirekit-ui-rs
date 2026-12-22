use super::{BlockContext, leaf::Leaf, parse_inline};
use crate::{NodeKind, element::Element, text::*};

/// A paragraph that becomes a table if its second line separates columns.
pub(super) struct TableWatch {
    second_line_seen: bool,
    pub rows: Option<Vec<Element>>,
}

const PIPE: u16 = b'|' as u16;

fn has_pipe(text: &[u16]) -> bool {
    let mut at = 0;
    while at < text.len() {
        if text[at] == PIPE {
            return true;
        }
        at += if text[at] == b'\\' as u16 { 2 } else { 1 };
    }
    false
}

/// A cell of the line below the header: dashes, with colons for alignment.
fn delimiter_cell(text: &[u16], from: usize) -> Option<usize> {
    let mut at = skip_while(text, from, is_white);
    at += usize::from(unit_at(text, at) == b':' as u16);
    let dashes = skip_while(text, at, |unit| unit == b'-' as u16);
    if dashes == at {
        return None;
    }
    let colon = usize::from(unit_at(text, dashes) == b':' as u16);
    Some(skip_while(text, dashes + colon, is_white))
}

fn is_delimiter_line(text: &[u16]) -> bool {
    let mut at = skip_while(text, 0, |unit| unit == b'>' as u16 || is_white(unit));
    at += usize::from(unit_at(text, at) == PIPE);
    let mut cells = 0;
    while at < text.len() {
        let Some(end) = delimiter_cell(text, at) else {
            return false;
        };
        if unit_at(text, end) != PIPE {
            return cells > 0 && end == text.len();
        }
        cells += 1;
        at = end + 1;
    }
    cells > 0
}

/// Calls `cell` with the range of each cell and `pipe` with each delimiter,
/// and returns the number of columns.
fn read_row(text: &[u16], mut part: impl FnMut(Option<(usize, usize)>, usize)) -> usize {
    let (mut count, mut first, mut escaped) = (0, true, false);
    let mut cell: Option<(usize, usize)> = None;
    for (at, &unit) in text.iter().enumerate() {
        if unit == PIPE && !escaped {
            count += usize::from(!first || cell.is_some());
            first = false;
            part(cell.take(), at);
        } else if escaped || !is_blank(unit) {
            cell = Some((cell.map_or(at, |(from, _)| from), at + 1));
        }
        escaped = !escaped && unit == b'\\' as u16;
    }
    if cell.is_some() {
        count += 1;
        part(cell, text.len());
    }
    count
}

fn columns(text: &[u16]) -> usize {
    read_row(text, |_, _| {})
}

impl BlockContext<'_> {
    pub(super) fn watch_table(&self, content: &[u16]) -> Option<TableWatch> {
        (self.syntax.tables && has_pipe(content)).then_some(TableWatch {
            second_line_seen: false,
            rows: None,
        })
    }

    pub(super) fn table_interrupts(&mut self, leaf: &Leaf) -> bool {
        let line = &self.state.line;
        if !self.syntax.tables || leaf.table.is_some() || !has_pipe(&line.text[line.base..]) {
            return false;
        }
        let (base, count) = (line.base, columns(&line.text[line.base..]));
        let next = self.peek_line();
        is_delimiter_line(next) && columns(next.get(base..).unwrap_or_default()) == count
    }

    /// Splits a row that is not over several lines into cells and delimiters.
    fn row(&mut self, text: &[u16], offset: usize) -> (usize, Vec<Element>) {
        let (syntax, labels) = (self.syntax, self.labels);
        let looked_up = &mut self.state.looked_up;
        let mut parts = Vec::new();
        let count = read_row(text, |cell, pipe| {
            if let Some((from, to)) = cell {
                let content =
                    parse_inline(syntax, labels, looked_up, &text[from..to], offset + from);
                let (from, to) = (offset + from, offset + to);
                parts.push(Element::new(NodeKind::TableCell, from, to, content));
            }
            if pipe < text.len() {
                let at = offset + pipe;
                parts.push(Element::token(NodeKind::TableDelimiter, at, at + 1));
            }
        });
        (count, parts)
    }

    pub(super) fn table_line(&mut self, leaf: &mut Leaf) {
        let Some(watch) = &mut leaf.table else {
            return;
        };
        let line = &self.state.line;
        let (from, to) = (self.place(line.pos), self.state.line_end);
        if !watch.second_line_seen {
            watch.second_line_seen = true;
            if !matches!(line.next(), b'-' | b':' | b'|') || !is_delimiter_line(line.rest()) {
                return;
            }
            let count = columns(line.rest());
            let (header, cells) = self.row(&leaf.content, leaf.start);
            if header == count {
                let end = leaf.start + leaf.content.len();
                watch.rows = Some(vec![
                    Element::new(NodeKind::TableHeader, leaf.start, end, cells),
                    Element::token(NodeKind::TableDelimiter, from, to),
                ]);
            }
        } else if let Some(rows) = &mut watch.rows {
            let text = std::mem::take(&mut self.state.line.text);
            let (_, cells) = self.row(&text[self.state.line.pos..], from);
            self.state.line.text = text;
            rows.push(Element::new(NodeKind::TableRow, from, to, cells));
        }
    }
}
