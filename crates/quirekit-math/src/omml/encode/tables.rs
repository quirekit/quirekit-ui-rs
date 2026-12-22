//! 命令与 OMML 取值的对照表，对应 `encode/tables.ts`。

use super::build::RunStyle;

/// 大型运算符的字符；不在表里的运算符是带上下限的函数名。积分号是 Word 的默认值。
pub fn nary_character(name: &str) -> Option<&'static str> {
    Some(match name {
        "int" => "",
        "iint" => "∬",
        "iiint" => "∭",
        "iiiint" => "⨌",
        "oint" => "∮",
        "oiint" => "∯",
        "oiiint" => "∰",
        "sum" => "∑",
        "prod" => "∏",
        "coprod" => "∐",
        "bigcup" => "⋃",
        "bigcap" => "⋂",
        "bigvee" => "⋁",
        "bigwedge" => "⋀",
        "bigoplus" => "⨁",
        "bigotimes" => "⨂",
        "bigodot" => "⨀",
        "biguplus" => "⨄",
        "bigsqcup" => "⨆",
        _ => return None,
    })
}

/// 重音的字符；`None` 时用 Word 的默认重音。
pub fn accent_character(name: &str) -> Option<&'static str> {
    Some(match name {
        "hat" => "\u{2C6}",
        "tilde" => "\u{2DC}",
        "widetilde" => "\u{303}",
        "bar" => "\u{305}",
        "vec" | "overrightarrow" => "\u{20D7}",
        "dot" => "\u{307}",
        "ddot" => "\u{308}",
        "dddot" => "\u{20DB}",
        "check" => "\u{30C}",
        "acute" => "\u{301}",
        "grave" => "\u{300}",
        "breve" => "\u{306}",
        "mathring" => "\u{30A}",
        "overleftarrow" => "\u{20D6}",
        "overleftrightarrow" => "\u{20E1}",
        _ => return None,
    })
}

pub fn under_arrow_character(name: &str) -> Option<&'static str> {
    Some(match name {
        "underrightarrow" => "→",
        "underleftarrow" => "←",
        "underleftrightarrow" => "↔",
        _ => return None,
    })
}

/// 字体命令改变后的文字样式；字体族只在命令给出时改变，其余沿用外层。
pub fn font_style(name: &str, outer: RunStyle) -> Option<RunStyle> {
    let (sty, scr) = match name {
        "mathrm" => ("p", None),
        "mathbf" => ("b", None),
        "mathit" => ("i", None),
        "boldsymbol" => ("bi", None),
        "mathsf" => ("p", Some("sans-serif")),
        "mathtt" => ("p", Some("monospace")),
        "mathbb" => ("p", Some("double-struck")),
        "mathcal" | "mathscr" => ("p", Some("script")),
        "mathfrak" => ("p", Some("fraktur")),
        _ => return None,
    };
    Some(RunStyle {
        sty: Some(sty),
        scr: scr.or(outer.scr),
        ..outer
    })
}

pub fn matrix_fence(environment: &str) -> Option<(&'static str, &'static str)> {
    Some(match environment {
        "pmatrix" => ("(", ")"),
        "bmatrix" => ("[", "]"),
        "Bmatrix" => ("{", "}"),
        "vmatrix" => ("|", "|"),
        "Vmatrix" => ("‖", "‖"),
        "cases" => ("{", ""),
        _ => return None,
    })
}

/// 表示空白的字符；负空白没有对应的字符。
pub fn space_characters(width: f64) -> Option<&'static str> {
    let close_to = |target: f64| (width - target).abs() < 1e-6;
    if width < 0.0 {
        None
    } else if width >= 1.5 {
        Some("\u{2003}\u{2003}")
    } else if width >= 1.0 {
        Some("\u{2003}")
    } else if close_to(1.0 / 6.0) {
        Some("\u{2009}")
    } else if close_to(2.0 / 9.0) {
        Some("\u{205F}")
    } else if close_to(5.0 / 18.0) {
        Some("\u{2004}")
    } else {
        Some(" ")
    }
}
