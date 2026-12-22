use super::context::{DelimiterKind, InlineContext, Part};
use crate::{NodeKind, text::*};

fn is_host(unit: u16) -> bool {
    is_word(unit) || unit == b'-' as u16
}

fn is_local(unit: u16) -> bool {
    is_host(unit) || matches!(ascii(unit), b'.' | b'+')
}

/// Where a web address whose host starts at `from` ends.
fn web_end(text: &[u16], from: usize) -> Option<usize> {
    let mut host = skip_while(text, from, is_host);
    if host == from {
        return None;
    }
    let (mut labels, mut before_last) = (1, from);
    let mut last = from;
    while unit_at(text, host) == b'.' as u16 {
        let end = skip_while(text, host + 1, is_host);
        if end == host + 1 {
            break;
        }
        (before_last, last) = (last, host + 1);
        host = end;
        labels += 1;
    }
    // Underscores are allowed only before the last two names of the host.
    if labels < 2 || text[before_last..host].contains(&(b'_' as u16)) {
        return None;
    }
    let mut end = host;
    if unit_at(text, end) == b':' as u16 {
        let port = skip_while(text, end + 1, is_digit);
        end = if port > end + 1 { port } else { end };
    }
    if unit_at(text, end) == b'/' as u16 {
        end = skip_while(text, end, |unit| !is_white(unit) && unit != b'<' as u16);
    }
    Some(trim_address(text, from, end))
}

/// Leaves punctuation that ends a sentence out of the address before it.
fn trim_address(text: &[u16], from: usize, mut end: usize) -> usize {
    let count = |end: usize, mark: u8| {
        text[from..end]
            .iter()
            .filter(|&&unit| unit == mark as u16)
            .count()
    };
    while end > from {
        match ascii(text[end - 1]) {
            b'?' | b'!' | b'.' | b',' | b':' | b'*' | b'_' | b'~' => end -= 1,
            b')' if count(end, b')') > count(end, b'(') => end -= 1,
            b';' => {
                let start = text[from..end]
                    .iter()
                    .rposition(|&unit| unit == b'&' as u16)
                    .map(|at| from + at);
                match start {
                    Some(start) if entity_end(&text[..end], start + 1) == Some(end) => end = start,
                    _ => break,
                }
            }
            _ => break,
        }
    }
    end
}

/// Where a mail address that starts at `from` ends.
fn mail_end(text: &[u16], from: usize) -> Option<usize> {
    let at = skip_while(text, from, is_local);
    let host = skip_while(text, at + 1, is_host);
    if at == from
        || unit_at(text, at) != b'@' as u16
        || host == at + 1
        || unit_at(text, host) != b'.' as u16
    {
        return None;
    }
    let end = skip_while(text, host + 1, |unit| is_host(unit) || unit == b'.' as u16);
    if end == host + 1 {
        return None;
    }
    match ascii(text[end - 1]) {
        b'_' | b'-' => None,
        b'.' => Some(end - 1),
        _ => Some(end),
    }
}

impl InlineContext<'_> {
    /// An address written without any markup.
    pub fn autolink(&mut self, pos: usize) -> Option<usize> {
        let text = self.text;
        if !self.syntax.autolinks || pos > 0 && is_word(text[pos - 1]) {
            return None;
        }
        let scheme = ["www.", "http://", "https://"]
            .iter()
            .find(|scheme| starts_with(text, pos, scheme));
        let end = if let Some(scheme) = scheme {
            let end = web_end(text, pos + scheme.len())?;
            if self.has_open_link() {
                bracket_free_end(text, pos, end)
            } else {
                end
            }
        } else {
            let local = skip_while(text, pos, is_local);
            if (1..=100).contains(&(local - pos)) && self.at(local) == b'@' {
                mail_end(text, pos)?
            } else if starts_with(text, pos, "mailto:") {
                mail_end(text, pos + 7)?
            } else if starts_with(text, pos, "xmpp:") {
                let end = mail_end(text, pos + 5)?;
                let resource = skip_while(text, end + 1, |unit| {
                    is_alphanumeric(unit) || matches!(ascii(unit), b'@' | b'.')
                });
                if self.at(end) == b'/' && resource > end + 1 {
                    resource
                } else {
                    end
                }
            } else {
                return None;
            }
        };
        Some(self.add(NodeKind::URL, pos, end, Vec::new()))
    }

    fn has_open_link(&self) -> bool {
        self.parts.iter().any(|part| {
            matches!(part, Part::Delimiter(delimiter)
                if matches!(delimiter.kind, DelimiterKind::Link | DelimiterKind::Image))
        })
    }
}

/// Where the first bracket without its counterpart is, which belongs to the
/// link around the address.
fn bracket_free_end(text: &[u16], mut at: usize, end: usize) -> usize {
    while at < end {
        match ascii(text[at]) {
            b']' => return at,
            b'[' => match text[at..end].iter().position(|&unit| unit == b']' as u16) {
                Some(close) => at += close + 1,
                None => return at,
            },
            _ => at += 1,
        }
    }
    end
}
