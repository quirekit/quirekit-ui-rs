//! How to show the end of a text that is still arriving. Syntax that has only
//! begun would first show as plain marks and then change its look; a line that
//! may still turn into other syntax would jump. The first is closed and the
//! second held back, and the syntax tree is read as if the text ended so.

use super::inline::PENDING;
use crate::{Node, NodeKind, Tree, text::is_alphanumeric};

/// How far an unfinished formula or bracket is held back before it shows as
/// written.
const PATIENCE: usize = 160;

/// Keep the text up to `keep` and go on with `add`.
#[derive(PartialEq, Eq, Debug)]
pub(super) struct Ending {
    pub keep: usize,
    pub add: String,
}

impl Ending {
    pub fn none(text: &[u16]) -> Ending {
        Ending::cut(text.len())
    }

    fn cut(keep: usize) -> Ending {
        Ending {
            keep,
            add: String::new(),
        }
    }

    pub fn of(text: &[u16], tree: &Tree) -> Ending {
        use NodeKind::*;
        let line = text.iter().rposition(|&unit| unit == b'\n' as u16);
        let line = line.map_or(0, |at| at + 1);
        let path = innermost(tree, text);
        let leaf = path[path.len() - 1];
        let held = Ending::cut(line.saturating_sub(1));
        match leaf.kind() {
            FencedCode if leaf.children_of(CodeMark).count() < 2 => {
                // Part of a fence, the opening or the closing one.
                let end = content(&text[line..]);
                return match !end.is_empty() && end.iter().all(|&unit| is_one(unit, "`~")) {
                    true => held,
                    false => Ending::none(text),
                };
            }
            CodeBlock
            | HTMLBlock
            | CommentBlock
            | ProcessingInstructionBlock
            | DisplayMath
            | Frontmatter => return Ending::none(text),
            _ => {}
        }
        if matches!(leaf.kind(), Paragraph | Table)
            && let Some(ending) = table(leaf, text, line)
        {
            return ending;
        }
        if may_change(content(&text[line..])) {
            return match leaf.from() < line {
                true => inline(leaf.from(), &text[..line - 1]),
                false => held,
            };
        }
        match leaf.kind() {
            Paragraph => inline(leaf.from(), text),
            Task | TableRow => inline(line, text),
            kind if kind.heading_level().is_some() => inline(line, text),
            _ => Ending::none(text),
        }
    }
}

/// The blocks at the end of the document, from the outermost. One line break
/// does not end them yet.
fn innermost<'a>(tree: &'a Tree, text: &[u16]) -> Vec<Node<'a>> {
    let text = text.strip_suffix(&[b'\n' as u16]).unwrap_or(text);
    let end = text.iter().rposition(|&unit| !is_one(unit, " \t"));
    let end = end.map_or(0, |at| at + 1);
    let mut path = vec![tree.root()];
    loop {
        let last = path[path.len() - 1].children().last();
        match last.filter(|node| node.block_id().is_some() && node.to() >= end) {
            Some(node) => path.push(node),
            None => return path,
        }
    }
}

fn is_one(unit: u16, of: &str) -> bool {
    of.encode_utf16().any(|other| other == unit)
}

/// A line without its indentation and the marks of quotes around it.
fn content(line: &[u16]) -> &[u16] {
    let from = line.iter().position(|&unit| !is_one(unit, " \t>"));
    &line[from.unwrap_or(line.len())..]
}

/// Whether the line holds nothing but marks that can begin several things.
fn may_change(line: &[u16]) -> bool {
    let digits = line
        .iter()
        .take_while(|&&unit| (0x30..0x3a).contains(&unit));
    match digits.count() {
        0 => !line.is_empty() && line.iter().all(|&unit| is_one(unit, "-*+_=#`~:|$[]^ ")),
        count => {
            let rest = &line[count..];
            count <= 3 && (rest.is_empty() || (rest.len() == 1 && is_one(rest[0], ".)")))
        }
    }
}

/// A paragraph that begins as a table does: the header waits for its end, and
/// is then a table before its delimiter row has arrived.
fn table(leaf: Node, text: &[u16], line: usize) -> Option<Ending> {
    let source = &text[leaf.from()..];
    if source.first() != Some(&(b'|' as u16)) {
        return None;
    }
    let mut lines = source.split(|&unit| unit == b'\n' as u16);
    let header = lines.next()?;
    let delimiter = match (lines.next(), lines.next()) {
        (None, _) if header.len() < PATIENCE * 2 => {
            return Some(Ending::cut(leaf.from().saturating_sub(1)));
        }
        (Some(delimiter), None) => delimiter,
        _ => return None,
    };
    if !content(delimiter)
        .iter()
        .all(|&unit| is_one(unit, "|:- \t"))
    {
        return None;
    }
    let mut columns = 0;
    let mut escaped = false;
    for &unit in header {
        columns += usize::from(!escaped && unit == b'|' as u16);
        escaped = !escaped && unit == b'\\' as u16;
    }
    let delimiter = String::from_utf16_lossy(content(delimiter));
    let mut arrived = delimiter.trim().trim_start_matches('|').split('|');
    let mut add = "|".to_owned();
    for _ in 0..columns.saturating_sub(1).max(1) {
        let column = arrived.next().filter(|column| column.contains('-'));
        add.push_str(column.unwrap_or(" --- "));
        add.push('|');
    }
    Some(Ending { keep: line, add })
}

/// Closes the inline syntax left open in `from..`, the end of the text.
fn inline(from: usize, text: &[u16]) -> Ending {
    let mut end = text.len();
    while end > from && is_one(text[end - 1], "*_~=+` \t\n\\") {
        end -= 1;
    }
    let text = &text[..end];
    let mut open: Vec<(u16, usize)> = Vec::new();
    let mut brackets: Vec<usize> = Vec::new();
    let mut at = from;
    while at < end {
        let unit = text[at];
        let run = text[at..]
            .iter()
            .take_while(|&&other| other == unit)
            .count();
        let letter = |at: Option<usize>| at.is_some_and(|at| is_alphanumeric(text[at]));
        let space = |at: usize| text.get(at).is_none_or(|&unit| is_one(unit, " \t\n"));
        let before = at.checked_sub(1).filter(|&at| at >= from);
        match u8::try_from(unit).unwrap_or(0) {
            b'\\' => {
                at += 2;
                continue;
            }
            b'`' => {
                let mut close = at + run;
                let found = loop {
                    let Some(next) = text[close..].iter().position(|&other| other == unit) else {
                        break None;
                    };
                    close += next;
                    let length = text[close..]
                        .iter()
                        .take_while(|&&other| other == unit)
                        .count();
                    close += length;
                    if length == run {
                        break Some(close);
                    }
                };
                match found {
                    Some(close) => at = close,
                    None => return finish(end, &"`".repeat(run), &open),
                }
                continue;
            }
            b'$' => {
                let close = text[at + run..].iter().position(|&other| other == unit);
                let next = text.get(at + run).copied().unwrap_or(0);
                match close {
                    Some(close) => at += run + close + run,
                    None if !space(at + run)
                        && !(0x30..0x3a).contains(&next)
                        && end - at < PATIENCE =>
                    {
                        return inline(from, &text[..at]);
                    }
                    None => at += run,
                }
                continue;
            }
            b'<' => {
                let rest = &text[at..];
                let tag = rest.get(1).is_some_and(|&next| {
                    next == b'/' as u16 || next < 0x80 && is_alphanumeric(next)
                });
                if tag && !rest.contains(&(b'>' as u16)) && rest.len() < PATIENCE {
                    return inline(from, &text[..at]);
                }
            }
            b'[' => brackets.push(at),
            b']' => {
                let start = brackets.pop();
                if let (Some(start), Some(&next)) = (start, text.get(at + 1))
                    && next == b'(' as u16
                {
                    let target = &text[at + 2..];
                    let close = target.iter().position(|&unit| is_one(unit, ")\n"));
                    match close {
                        Some(close) => at += 2 + close,
                        None if is_image(text, start, from) => {
                            return inline(from, &text[..start - 1]);
                        }
                        None => return finish(at + 2, &format!("{PENDING})"), &open),
                    }
                }
            }
            b'*' | b'_' | b'~' | b'=' | b'+' => {
                let single = run == 1 || !is_one(unit, "*_~=+");
                let usable = match unit as u8 {
                    b'*' | b'_' => true,
                    _ => run == 2,
                };
                let mut left = if usable { run.min(3) } else { 0 };
                if before.is_some_and(|at| !space(at)) {
                    while left > 0
                        && let Some(&(mark, length)) = open.last()
                        && mark == unit
                        && length <= left
                    {
                        open.pop();
                        left -= length;
                    }
                }
                // `2*3`, `a_b` and `i++` open nothing.
                let inside = letter(before) && text[at.saturating_sub(1)] < 0x80;
                let opens = !(inside && (single || unit != b'*' as u16));
                if left > 0 && opens && !space(at + run) {
                    if left == 3 {
                        open.push((unit, 1));
                        left = 2;
                    }
                    open.push((unit, left));
                }
                at += run;
                continue;
            }
            _ => {}
        }
        at += 1;
    }
    match brackets.first() {
        Some(&start) if end - start < PATIENCE => {
            let start = start - usize::from(is_image(text, start, from));
            inline(from, &text[..start])
        }
        _ => finish(end, "", &open),
    }
}

fn is_image(text: &[u16], bracket: usize, from: usize) -> bool {
    bracket > from && text[bracket - 1] == b'!' as u16
}

/// Ends the text at `keep`, where `open` marks are closed after `add`.
fn finish(keep: usize, add: &str, open: &[(u16, usize)]) -> Ending {
    let mut add = add.to_owned();
    for &(mark, length) in open.iter().rev() {
        let mark = char::from_u32(mark.into()).unwrap_or(' ');
        add.extend(std::iter::repeat_n(mark, length));
    }
    Ending { keep, add }
}
