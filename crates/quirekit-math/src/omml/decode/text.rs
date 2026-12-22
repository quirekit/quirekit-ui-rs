//! 公式文字，对应 `decode/text.ts`。

use super::{Result, properties::short_name, unsupported};
use crate::{js, latex::symbols::symbol_command, omml::OmmlElement};

/// 一个字符在公式里的写法；`alignment` 时 `&` 是对齐记号。
fn push_math_character(out: &mut String, c: char, alignment: bool) -> Result<()> {
    let spelling = match c {
        '&' if alignment => "&",
        // Word 把公式里的连字符画成减号，也有软件写的是减号本身。
        '\u{2212}' => "-",
        '{' => "\\{",
        '}' => "\\}",
        '#' => "\\#",
        '$' => "\\$",
        '%' => "\\%",
        '&' => "\\&",
        '_' => "\\_",
        '\\' => "\\backslash ",
        ' ' => "\\ ",
        '\u{2009}' => "\\,",
        '\u{205F}' => "\\:",
        '\u{2004}' => "\\;",
        '\u{2003}' => "\\quad ",
        '\u{A0}' => "~",
        '′' => "'",
        _ => {
            if !is_plain(c) {
                if let Some(command) = symbol_command(c.encode_utf8(&mut [0; 4])) {
                    out.push('\\');
                    out.push_str(command);
                    out.push(' ');
                    return Ok(());
                }
                // 其余字符只要能原样读成一个符号就保留。
                if c < ' ' || js::is_space(c) || matches!(c, '^' | '~') {
                    return unsupported(format!("不支持的公式字符“{c}”"));
                }
            }
            out.push(c);
            return Ok(());
        }
    };
    out.push_str(spelling);
    Ok(())
}

fn is_plain(c: char) -> bool {
    c.is_ascii_alphanumeric() || "+-=<>()[],.;:!?/|*'".contains(c)
}

fn text_mode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\u{A0}' => out.push(' '),
            '{' | '}' | '#' | '$' | '%' | '&' | '_' => out.extend(['\\', c]),
            c => out.push(c),
        }
    }
    out
}

/// 字体族与样式对应的字体命令。
fn font_command(scr: Option<&str>, sty: Option<&str>) -> Option<&'static str> {
    Some(match (scr.unwrap_or(""), sty.unwrap_or("")) {
        ("", "p") => "mathrm",
        ("", "b") => "mathbf",
        ("", "bi") => "boldsymbol",
        ("", "i") => "mathit",
        ("double-struck", "p") => "mathbb",
        ("script", "p") => "mathcal",
        ("fraktur", "p") => "mathfrak",
        ("sans-serif", "p") => "mathsf",
        ("monospace", "p") => "mathtt",
        _ => return None,
    })
}

pub fn decode_run(run: &OmmlElement, alignment: bool) -> Result<String> {
    let mut text = String::new();
    let mut sty = None;
    let mut scr = None;
    let mut normal = false;
    for part in run.elements() {
        match part.tag.as_str() {
            "m:t" | "w:t" => text.push_str(&part.text()),
            "w:rPr" => {
                // Word 总会写上的字符格式，不影响公式的样子。
                let routine = ["w:rFonts", "w:i", "w:iCs", "w:lang", "w:noProof"];
                if part
                    .elements()
                    .any(|item| !routine.contains(&item.tag.as_str()))
                {
                    return unsupported("公式文字带有 Word 字符格式（如颜色、字号或加粗）");
                }
            }
            "m:rPr" => {
                for property in part.elements() {
                    let value = property.value();
                    match property.tag.as_str() {
                        "m:sty" => sty = value,
                        "m:scr" => scr = value,
                        "m:nor" => {
                            normal = matches!(value, None | Some("1" | "on" | "true"));
                        }
                        name => {
                            let name = short_name(name);
                            return unsupported(format!("不支持公式文字的“{name}”设置"));
                        }
                    }
                }
            }
            "w:ins" | "w:del" => return unsupported("公式内含有修订"),
            tag => return unsupported(format!("公式文字中含有不支持的“{tag}”")),
        }
    }
    if text.is_empty() {
        return Ok(text);
    }
    if normal {
        let command = match (sty, scr) {
            (Some("b"), _) => "textbf",
            (Some("i"), _) => "textit",
            (None | Some("p"), None) => "text",
            _ => return unsupported("不支持带字体样式的普通文字"),
        };
        return Ok(format!("\\{command}{{{}}}", text_mode(&text)));
    }
    let mut body = String::with_capacity(text.len());
    for c in text.chars() {
        push_math_character(&mut body, c, alignment)?;
    }
    if sty.is_none() && scr.is_none() {
        return Ok(body);
    }
    match font_command(scr, sty) {
        Some(command) => Ok(format!("\\{command}{{{body}}}")),
        None => unsupported("不支持该公式字体组合"),
    }
}
