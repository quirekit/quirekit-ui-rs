//! Character references and backslash escapes.

use std::{collections::HashMap, sync::LazyLock};

/// The characters a name between `&` and `;` stands for.
static NAMED: LazyLock<HashMap<&str, String>> = LazyLock::new(|| {
    let lines = include_str!("entities.txt").lines();
    let entries = lines.filter_map(|line| line.split_once(' '));
    entries
        .map(|(name, value)| {
            let code = |part| u32::from_str_radix(part, 16).ok().and_then(char::from_u32);
            (name, value.split('+').filter_map(code).collect())
        })
        .collect()
});

/// What the character reference `body`, without `&` and `;`, stands for.
fn reference(body: &str) -> Option<String> {
    let Some(number) = body.strip_prefix('#') else {
        return NAMED.get(body).cloned();
    };
    let code = match number.strip_prefix(['x', 'X']) {
        Some(hex) => u32::from_str_radix(hex, 16),
        None => number.parse(),
    };
    let shown = code.ok().filter(|&code| code != 0).and_then(char::from_u32);
    Some(shown.unwrap_or(char::REPLACEMENT_CHARACTER).to_string())
}

/// `text` with its escapes and character references resolved.
pub(super) fn decode(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(['\\', '&']) {
        result.push_str(&rest[..at]);
        let mark = &rest[at..];
        let body = &mark[1..];
        if mark.starts_with('\\') {
            let next = body.chars().next().filter(char::is_ascii_punctuation);
            result.push(next.unwrap_or('\\'));
            rest = &body[next.map_or(0, char::len_utf8)..];
            continue;
        }
        let found = body.find(';').filter(|&end| end <= 32);
        match found.and_then(|end| Some((reference(&body[..end])?, end))) {
            Some((shown, end)) => {
                result.push_str(&shown);
                rest = &body[end + 1..];
            }
            None => {
                result.push('&');
                rest = body;
            }
        }
    }
    result.push_str(rest);
    result
}

#[cfg(test)]
mod tests {
    use super::decode;

    #[test]
    fn escapes_and_references() {
        let source = r"a \* b \q &amp; &copy; &#20013;&#x6587; &nope; & &#0; \\";
        assert_eq!(decode(source), "a * b \\q & © 中文 &nope; & \u{fffd} \\");
    }
}
