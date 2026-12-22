use super::context::InlineContext;
use crate::{NodeKind, text::*};

fn is_name(unit: u16) -> bool {
    is_word(unit) || unit == b'-' as u16
}

/// The position after the attributes that follow a tag name. `colons` allows
/// them past a name's first letter.
pub(crate) fn attributes_end(text: &[u16], mut end: usize, colons: bool) -> usize {
    loop {
        let name = skip_while(text, end, is_white);
        let first = ascii(unit_at(text, name));
        if name == end || !(first.is_ascii_alphabetic() || matches!(first, b'_' | b':')) {
            return end;
        }
        end = skip_while(text, name + 1, |unit| {
            is_name(unit) || unit == b'.' as u16 || colons && unit == b':' as u16
        });
        let equals = skip_while(text, end, is_white);
        if unit_at(text, equals) == b'=' as u16
            && let Some(value) = value_end(text, skip_while(text, equals + 1, is_white))
        {
            end = value;
        }
    }
}

fn value_end(text: &[u16], from: usize) -> Option<usize> {
    match ascii(unit_at(text, from)) {
        quote @ (b'"' | b'\'') => {
            let end = skip_while(text, from + 1, |unit| unit != quote as u16);
            (end < text.len()).then_some(end + 1)
        }
        _ => {
            let end = skip_while(text, from, |unit| {
                !is_white(unit) && !matches!(ascii(unit), b'"' | b'\'' | b'=' | b'<' | b'>' | b'`')
            });
            (end > from).then_some(end)
        }
    }
}

/// An address in angle brackets, as the position after the closing one.
fn address_end(text: &[u16], from: usize) -> Option<usize> {
    uri_end(text, from).or_else(|| mail_end(text, from))
}

fn uri_end(text: &[u16], from: usize) -> Option<usize> {
    let scheme = skip_while(text, from + 1, |unit| {
        is_word(unit) || matches!(ascii(unit), b'-' | b'+' | b'.')
    });
    if !is_letter(unit_at(text, from)) || scheme < from + 2 || unit_at(text, scheme) != b':' as u16
    {
        return None;
    }
    let end = skip_while(text, scheme + 1, |unit| {
        !is_white(unit) && unit != b'>' as u16
    });
    (end > scheme + 1 && unit_at(text, end) == b'>' as u16).then_some(end + 1)
}

fn mail_end(text: &[u16], from: usize) -> Option<usize> {
    let mut end = skip_while(text, from, |unit| {
        is_alphanumeric(unit) || b".!#$%&'*+/=?^_`{|}~-".contains(&ascii(unit))
    });
    if end == from || unit_at(text, end) != b'@' as u16 {
        return None;
    }
    loop {
        let start = end + 1;
        end = skip_while(text, start, |unit| {
            is_alphanumeric(unit) || unit == b'-' as u16
        });
        let hyphen = |at: usize| text[at] == b'-' as u16;
        if end == start || end - start > 63 || hyphen(start) || hyphen(end - 1) {
            return None;
        }
        match ascii(unit_at(text, end)) {
            b'.' => {}
            b'>' => return Some(end + 1),
            _ => return None,
        }
    }
}

fn comment_end(text: &[u16], from: usize) -> Option<usize> {
    if !starts_with(text, from, "!--") || matches!(text.get(from + 3), None | Some(0x3e)) {
        return None;
    }
    let mut at = from + 4;
    loop {
        if starts_with(text, at, "-->") {
            return Some(at + 3);
        }
        if *text.get(at)? != b'-' as u16 {
            at += 1;
        } else if *text.get(at + 1)? == b'-' as u16 {
            return None;
        } else {
            at += 2;
        }
    }
}

fn tag_end(text: &[u16], from: usize) -> Option<usize> {
    if unit_at(text, from) == b'!' as u16 {
        if ascii(unit_at(text, from + 1)).is_ascii_uppercase() {
            return find(text, from + 2, ">").map(|at| at + 1);
        }
        let data = starts_with(text, from, "![CDATA[");
        return data.then(|| find(text, from + 8, "]]>"))?.map(|at| at + 3);
    }
    let closing = unit_at(text, from) == b'/' as u16;
    let name = skip_while(text, from + usize::from(closing), is_white);
    if !is_letter(unit_at(text, name)) {
        return None;
    }
    let mut end = skip_while(text, name, is_name);
    if !closing {
        end = attributes_end(text, end, true);
    }
    end = skip_while(text, end, is_white);
    if !closing && unit_at(text, end) == b'/' as u16 {
        end = skip_while(text, end + 1, is_white);
    }
    (unit_at(text, end) == b'>' as u16).then_some(end + 1)
}

impl InlineContext<'_> {
    pub fn html_tag(&mut self, pos: usize) -> Option<usize> {
        let (text, start) = (self.text, pos + 1);
        if let Some(end) = address_end(text, start) {
            let parts = vec![
                self.token_element(NodeKind::LinkMark, pos, start),
                self.token_element(NodeKind::URL, start, end - 1),
                self.token_element(NodeKind::LinkMark, end - 1, end),
            ];
            return Some(self.add(NodeKind::Autolink, pos, end, parts));
        }
        let (kind, end) = if let Some(end) = comment_end(text, start) {
            (NodeKind::Comment, end)
        } else if self.at(start) == b'?'
            && let Some(end) = find(text, start + 1, "?>")
        {
            (NodeKind::ProcessingInstruction, end + 2)
        } else {
            (NodeKind::HTMLTag, tag_end(text, start)?)
        };
        Some(self.add(kind, pos, end, Vec::new()))
    }
}
