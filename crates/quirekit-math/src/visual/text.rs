//! 在 `\text{}` 里逐字增删，对应 `visual/text.ts`。

use super::{Edit, Selection, input::escape_text, text_of, units};
use crate::latex::{
    model::{Document, Text, TextPart},
    parse_math_latex,
};

fn splice(
    document: &Document,
    (from, to): (usize, usize),
    insert: &str,
    selection: Selection,
) -> Option<Edit> {
    let mut source = units(&document.latex);
    source.splice(from..to, insert.encode_utf16());
    let latex = text_of(&source);
    parse_math_latex(&latex).ok()?;
    Some(Edit { latex, selection })
}

/// 接在光标前的文字后面；光标仍在文字之后。
pub fn append(document: &Document, node: &Text, value: &str, selection: Selection) -> Option<Edit> {
    let end = node.source.end;
    let braced = units(&document.latex).get(end - 1) == Some(&u16::from(b'}'));
    if !braced || !matches!(node.parts.last(), Some(TextPart::Run(_))) {
        return None;
    }
    let at = (end - 1, end - 1);
    splice(document, at, &escape_text(value), selection)
}

/// 删去文字的第一个或最后一个字；只剩一个字时由调用方删掉整段。
pub fn delete_character(
    document: &Document,
    node: &Text,
    forward: bool,
    selection: Selection,
) -> Option<Edit> {
    let part = if forward {
        node.parts.first()
    } else {
        node.parts.last()
    };
    let TextPart::Run(run) = part? else {
        return None;
    };
    if node.parts.len() == 1 && run.value.chars().count() <= 1 {
        return None;
    }
    let raw = text_of(&units(&document.latex)[run.source.start..run.source.end]);
    let unit = if forward {
        first_unit(&raw)
    } else {
        last_unit(&raw)
    };
    if matches!(unit, "" | "{" | "}") {
        return None;
    }
    let length = unit.encode_utf16().count();
    let from = if forward {
        run.source.start
    } else {
        run.source.end - length
    };
    splice(document, (from, from + length), "", selection)
}

/// 开头一个字的写法：`\命令` 连同它后面的 `{}`，转义的字符，或一个字符。
fn first_unit(raw: &str) -> &str {
    let Some(rest) = raw.strip_prefix('\\') else {
        return &raw[..raw.chars().next().map_or(0, char::len_utf8)];
    };
    let name = rest.len()
        - rest
            .trim_start_matches(|c: char| c.is_ascii_alphabetic())
            .len();
    let length = match (name, rest.chars().next()) {
        (0, next) => next.map_or(0, char::len_utf8),
        _ if rest[name..].starts_with("{}") => name + 2,
        _ => name,
    };
    &raw[..1 + length]
}

/// 末尾一个字的写法。
fn last_unit(raw: &str) -> &str {
    let mut units = raw.char_indices();
    let whole = |(at, _): &(usize, char)| first_unit(&raw[*at..]).len() == raw.len() - at;
    units.find(whole).map_or("", |(at, _)| &raw[at..])
}
