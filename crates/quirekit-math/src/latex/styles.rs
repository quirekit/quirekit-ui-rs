//! 字体、文字、空白与字号命令，对应 `latex/styles.ts`。

/// 公式字体命令与 MathML 的字体名；没有字体名的命令改变的是结构。
pub const STYLES: &[(&str, Option<&str>)] = &[
    ("mathrm", Some("normal")),
    ("mathbf", Some("bold")),
    ("mathit", Some("italic")),
    ("mathsf", Some("sans-serif")),
    ("mathtt", Some("monospace")),
    ("mathbb", Some("double-struck")),
    ("mathcal", Some("script")),
    ("mathfrak", Some("fraktur")),
    ("mathscr", Some("script")),
    ("boldsymbol", Some("bold-italic")),
    ("operatorname", Some("normal")),
    ("operatorname*", Some("normal")),
    ("boxed", None),
    ("phantom", None),
    ("hphantom", None),
    ("vphantom", None),
    ("pmod", None),
    ("mod", None),
];

/// 文字命令与字体名。
pub const TEXTS: &[(&str, &str)] = &[
    ("text", "normal"),
    ("textrm", "normal"),
    ("textnormal", "normal"),
    ("mbox", "normal"),
    ("textit", "italic"),
    ("textbf", "bold"),
    ("textsf", "sans-serif"),
    ("texttt", "monospace"),
];

/// 字号开关。
pub const SWITCHES: &[(&str, &str)] = &[
    ("displaystyle", "display"),
    ("textstyle", "text"),
    ("scriptstyle", "script"),
    ("scriptscriptstyle", "scriptscript"),
];

/// 空白命令与宽度（em）。
pub const SPACES: &[(&str, f64)] = &[
    (",", 3.0 / 18.0),
    (":", 4.0 / 18.0),
    (">", 4.0 / 18.0),
    (";", 5.0 / 18.0),
    ("!", -3.0 / 18.0),
    (" ", 1.0 / 3.0),
    ("~", 1.0 / 3.0),
    ("thinspace", 3.0 / 18.0),
    ("medspace", 4.0 / 18.0),
    ("thickspace", 5.0 / 18.0),
    ("negthinspace", -3.0 / 18.0),
    ("enspace", 0.5),
    ("quad", 1.0),
    ("qquad", 2.0),
];

/// `\big` 等括号尺寸，后缀 `l`、`r`、`m` 不影响大小。
pub(crate) fn delimiter_size(name: &str) -> Option<u8> {
    let name = name.strip_suffix(['l', 'r', 'm']).unwrap_or(name);
    let index = ["big", "Big", "bigg", "Bigg"]
        .iter()
        .position(|size| *size == name)?;
    Some(index as u8 + 1)
}

/// 在以名称为键的表里查找，连同表里的名称一起返回。
pub(crate) fn lookup<T: Copy>(
    table: &[(&'static str, T)],
    name: &str,
) -> Option<(&'static str, T)> {
    table.iter().copied().find(|(key, _)| *key == name)
}
