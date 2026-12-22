//! 键入的字符写成源码，对应 `visual/input.ts`。

use crate::{is_math_text_scalar, js::is_space, latex::model::Boundary};

/// 一串同类的字符：数学符号，或写进 `\text{}` 的文字。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub text: bool,
    pub value: String,
}

fn is_text(c: char) -> bool {
    is_math_text_scalar(c.encode_utf8(&mut [0; 4]))
}

/// 把输入分成符号与文字；空格只在文字之间保留。
pub fn split(input: &str) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    for (at, c) in input.char_indices() {
        if is_space(c) {
            let next = input[at..].chars().find(|&next| !is_space(next));
            if let Some(last) = runs.last_mut().filter(|last| last.text)
                && next.is_some_and(is_text)
                && !last.value.ends_with(' ')
            {
                last.value.push(' ');
            }
            continue;
        }
        let text = is_text(c);
        match runs.last_mut().filter(|last| last.text == text) {
            Some(last) => last.value.push(c),
            None => runs.push(Run {
                text,
                value: c.into(),
            }),
        }
    }
    runs
}

/// 两种模式里写法相同的转义。
fn escape(c: char) -> Option<&'static str> {
    Some(match c {
        '{' => "\\{",
        '}' => "\\}",
        '%' => "\\%",
        '#' => "\\#",
        '&' => "\\&",
        '$' => "\\$",
        '_' => "\\_",
        _ => return None,
    })
}

/// 文字在 `\text{}` 里的写法。
pub fn escape_text(value: &str) -> String {
    let mut out = String::new();
    for c in value.chars() {
        match c {
            '~' => out.push_str("\\textasciitilde{}"),
            '^' => out.push_str("\\textasciicircum{}"),
            '\\' => out.push_str("\\textbackslash{}"),
            c => match escape(c) {
                Some(escaped) => out.push_str(escaped),
                None => out.push(c),
            },
        }
    }
    out
}

/// 各个符号的写法；有字符写不出来时是 `None`。
pub fn math_tokens(value: &str, boundary: Option<Boundary>) -> Option<Vec<String>> {
    let token = |c: char| {
        Some(match c {
            '^' | '\0'..='\x1f' => return None,
            // 方括号参数里不能直接出现右方括号。
            ']' if boundary == Some(Boundary::Bracket) => "{]}".into(),
            '~' => "\\sim".into(),
            '\\' => "\\backslash".into(),
            c => escape(c).map_or_else(|| c.into(), str::to_owned),
        })
    };
    value.chars().map(token).collect()
}

/// 连接各个写法，命令名与后面的字母之间加空格。
pub fn join(tokens: &[String]) -> String {
    let mut out = String::new();
    for token in tokens {
        if runs_on(&out, token) {
            out.push(' ');
        }
        out.push_str(token);
    }
    out
}

/// `head` 末尾的命令名会不会和 `tail` 开头的字母连成一个。
pub fn runs_on(head: &str, tail: &str) -> bool {
    let name = head.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    name.len() < head.len()
        && name.ends_with('\\')
        && tail.starts_with(|c: char| c.is_ascii_alphabetic())
}
