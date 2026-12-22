//! 命令表，对应 `latex/commands.ts`。命令名不带反斜杠。

use serde::Serialize;

/// 上下限放在运算符旁边还是上下方。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Placement {
    Side,
    AboveBelow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ColumnAlign {
    Left,
    Center,
    Right,
}

use ColumnAlign::{Center, Left, Right};
use Placement::{AboveBelow, Side};

/// 命令名、字形、默认的上下限位置。
pub const OPERATORS: &[(&str, &str, Placement)] = &[
    ("int", "∫", Side),
    ("iint", "∬", Side),
    ("iiint", "∭", Side),
    ("iiiint", "⨌", Side),
    ("oint", "∮", Side),
    ("oiint", "∯", Side),
    ("oiiint", "∰", Side),
    ("sum", "∑", AboveBelow),
    ("prod", "∏", AboveBelow),
    ("coprod", "∐", AboveBelow),
    ("bigcup", "⋃", AboveBelow),
    ("bigcap", "⋂", AboveBelow),
    ("bigvee", "⋁", AboveBelow),
    ("bigwedge", "⋀", AboveBelow),
    ("bigoplus", "⨁", AboveBelow),
    ("bigotimes", "⨂", AboveBelow),
    ("bigodot", "⨀", AboveBelow),
    ("biguplus", "⨄", AboveBelow),
    ("bigsqcup", "⨆", AboveBelow),
    ("lim", "lim", AboveBelow),
    ("limsup", "lim sup", AboveBelow),
    ("liminf", "lim inf", AboveBelow),
    ("max", "max", AboveBelow),
    ("min", "min", AboveBelow),
    ("sup", "sup", AboveBelow),
    ("inf", "inf", AboveBelow),
    ("det", "det", AboveBelow),
    ("gcd", "gcd", AboveBelow),
    ("Pr", "Pr", AboveBelow),
];

pub const FUNCTIONS: &[&str] = &[
    "sin", "cos", "tan", "cot", "sec", "csc", "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh",
    "coth", "sech", "csch", "log", "ln", "lg", "exp", "arg", "deg", "dim", "hom", "ker",
];

/// 装饰命令。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccentPreset {
    pub name: &'static str,
    pub glyph: &'static str,
    /// 画在内容下方。
    pub under: bool,
    pub stretchy: bool,
}

const fn accent(
    name: &'static str,
    glyph: &'static str,
    under: bool,
    stretchy: bool,
) -> AccentPreset {
    AccentPreset {
        name,
        glyph,
        under,
        stretchy,
    }
}

pub const ACCENTS: &[AccentPreset] = &[
    accent("hat", "^", false, false),
    accent("widehat", "^", false, true),
    accent("check", "ˇ", false, false),
    accent("grave", "`", false, false),
    accent("acute", "´", false, false),
    accent("tilde", "~", false, false),
    accent("widetilde", "~", false, true),
    accent("breve", "˘", false, false),
    accent("bar", "¯", false, false),
    accent("overline", "¯", false, true),
    accent("underline", "_", true, true),
    accent("vec", "→", false, false),
    accent("overrightarrow", "→", false, true),
    accent("overleftarrow", "←", false, true),
    accent("overleftrightarrow", "↔", false, true),
    accent("dot", "˙", false, false),
    accent("ddot", "¨", false, false),
    accent("dddot", "\u{20DB}", false, false),
    accent("mathring", "˚", false, false),
    accent("overbrace", "⏞", false, true),
    accent("underbrace", "⏟", true, true),
    accent("overset", "", false, false),
    accent("underset", "", true, false),
    accent("stackrel", "", false, false),
    accent("underrightarrow", "→", true, true),
    accent("underleftarrow", "←", true, true),
    accent("underleftrightarrow", "↔", true, true),
    accent("xrightarrow", "→", false, true),
    accent("xleftarrow", "←", false, true),
];

/// 先写标注、后写内容的装饰命令。
pub const ANNOTATION_FIRST_ACCENTS: &[&str] = &["overset", "underset", "stackrel"];

/// 随内容伸长的箭头，可选参数是箭头下方的标注。
pub const EXTENSIBLE_ARROWS: &[&str] = &["xrightarrow", "xleftarrow"];

/// 分式命令。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FractionPreset {
    pub name: &'static str,
    /// 强制的字号：`display` 或 `text`。
    pub style: Option<&'static str>,
    pub rule: bool,
    pub parentheses: bool,
}

const fn fraction(
    name: &'static str,
    style: Option<&'static str>,
    rule: bool,
    parentheses: bool,
) -> FractionPreset {
    FractionPreset {
        name,
        style,
        rule,
        parentheses,
    }
}

pub const FRACTIONS: &[FractionPreset] = &[
    fraction("frac", None, true, false),
    fraction("dfrac", Some("display"), true, false),
    fraction("tfrac", Some("text"), true, false),
    fraction("cfrac", Some("display"), true, false),
    fraction("binom", None, false, true),
    fraction("dbinom", Some("display"), false, true),
    fraction("tbinom", Some("text"), false, true),
    fraction("over", None, true, false),
    fraction("choose", None, false, true),
    fraction("atop", None, false, false),
];

/// 写在分子与分母之间的分式命令。
pub const INFIX_FRACTIONS: &[&str] = &["over", "choose", "atop"];

/// 环境的默认排版与限制。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnvironmentPreset {
    pub open: &'static str,
    pub close: &'static str,
    /// 各列依次循环使用的对齐。
    pub align: &'static [ColumnAlign],
    pub spacing: Option<&'static str>,
    pub small: bool,
    pub max_columns: Option<usize>,
    pub max_rows: Option<usize>,
}

const MATRIX: EnvironmentPreset = EnvironmentPreset {
    open: "",
    close: "",
    align: &[Center],
    spacing: None,
    small: false,
    max_columns: None,
    max_rows: None,
};
const ALIGNED: EnvironmentPreset = EnvironmentPreset {
    align: &[Right, Left],
    spacing: Some("0em 2em"),
    ..MATRIX
};
const GATHERED: EnvironmentPreset = EnvironmentPreset {
    max_columns: Some(1),
    ..MATRIX
};
const EQUATION: EnvironmentPreset = EnvironmentPreset {
    max_rows: Some(1),
    ..GATHERED
};

const fn fenced(open: &'static str, close: &'static str) -> EnvironmentPreset {
    EnvironmentPreset {
        open,
        close,
        ..MATRIX
    }
}

pub const ENVIRONMENTS: &[(&str, EnvironmentPreset)] = &[
    ("matrix", MATRIX),
    ("pmatrix", fenced("(", ")")),
    ("bmatrix", fenced("[", "]")),
    ("Bmatrix", fenced("{", "}")),
    ("vmatrix", fenced("|", "|")),
    ("Vmatrix", fenced("‖", "‖")),
    (
        "smallmatrix",
        EnvironmentPreset {
            small: true,
            ..MATRIX
        },
    ),
    (
        "cases",
        EnvironmentPreset {
            open: "{",
            align: &[Left, Left],
            max_columns: Some(2),
            ..MATRIX
        },
    ),
    ("aligned", ALIGNED),
    (
        "split",
        EnvironmentPreset {
            max_columns: Some(2),
            ..ALIGNED
        },
    ),
    ("align", ALIGNED),
    ("align*", ALIGNED),
    ("gathered", GATHERED),
    ("gather", GATHERED),
    ("gather*", GATHERED),
    ("equation", EQUATION),
    ("equation*", EQUATION),
    ("array", MATRIX),
    (
        "substack",
        EnvironmentPreset {
            small: true,
            ..GATHERED
        },
    ),
];

pub const MAX_ENVIRONMENT_ROWS: usize = 100;
pub const MAX_ENVIRONMENT_COLUMNS: usize = 32;
