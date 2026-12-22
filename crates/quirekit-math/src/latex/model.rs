//! 公式的语法树，对应 `model/types.ts`。序列化后的形状与网页版的对象相同。

use serde::{Serialize, Serializer};

use super::commands::{ColumnAlign, Placement};

/// 源码范围，以 UTF-16 码元计。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SourceRange {
    pub start: usize,
    pub end: usize,
}

/// 序列由什么括起来。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Boundary {
    Brace,
    Bracket,
    Fence,
    Cell,
    Dollar,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename = "sequence")]
pub struct Sequence {
    pub children: Vec<Expression>,
    pub source: SourceRange,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boundary: Option<Boundary>,
}

/// 一个公式成分。命令名一律取自命令表，不带反斜杠。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Expression {
    Symbol(Symbol),
    Fraction(Fraction),
    Radical(Radical),
    Scripts(Scripts),
    Sequence(Sequence),
    Operator(Operator),
    Function(Function),
    Fence(Fence),
    Accent(Accent),
    Matrix(Matrix),
    Styled(Styled),
    Text(Text),
    Space(Space),
    Delimiter(Delimiter),
    Switch(Switch),
    Marker(Marker),
}

impl Expression {
    pub fn source(&self) -> SourceRange {
        match self {
            Self::Symbol(node) => node.source,
            Self::Fraction(node) => node.source,
            Self::Radical(node) => node.source,
            Self::Scripts(node) => node.source,
            Self::Sequence(node) => node.source,
            Self::Operator(node) => node.source,
            Self::Function(node) => node.source,
            Self::Fence(node) => node.source,
            Self::Accent(node) => node.source,
            Self::Matrix(node) => node.source,
            Self::Styled(node) => node.source,
            Self::Text(node) => node.source,
            Self::Space(node) => node.source,
            Self::Delimiter(node) => node.source,
            Self::Switch(node) => node.source,
            Self::Marker(node) => node.source,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename = "symbol")]
pub struct Symbol {
    pub value: String,
    pub source: SourceRange,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename = "fraction")]
pub struct Fraction {
    pub command: &'static str,
    pub numerator: Sequence,
    pub denominator: Sequence,
    pub source: SourceRange,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename = "radical")]
pub struct Radical {
    pub radicand: Sequence,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub degree: Option<Sequence>,
    pub source: SourceRange,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename = "scripts")]
pub struct Scripts {
    pub base: Box<Expression>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscript: Option<Sequence>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub superscript: Option<Sequence>,
    pub source: SourceRange,
}

/// 大型运算符与带上下限的函数名。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename = "operator")]
pub struct Operator {
    pub name: &'static str,
    pub placement: Placement,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lower: Option<Sequence>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upper: Option<Sequence>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<Sequence>,
    pub source: SourceRange,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename = "function")]
pub struct Function {
    pub name: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscript: Option<Sequence>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub superscript: Option<Sequence>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub argument: Option<Sequence>,
    pub source: SourceRange,
}

/// `\left … \right`；没有括号的一侧为空字符串。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename = "fence")]
pub struct Fence {
    pub open: &'static str,
    pub close: &'static str,
    pub content: Sequence,
    pub source: SourceRange,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename = "accent")]
pub struct Accent {
    pub name: &'static str,
    pub content: Sequence,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annotation: Option<Sequence>,
    pub source: SourceRange,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename = "matrix", rename_all = "camelCase")]
pub struct Matrix {
    pub environment: &'static str,
    pub rows: Vec<Vec<Sequence>>,
    /// `array` 的列对齐。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<Vec<ColumnAlign>>,
    /// `array` 每条列边界上有没有竖线，比列数多一项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column_lines: Option<Vec<bool>>,
    /// 横线所在的行边界。
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub row_lines: Vec<usize>,
    pub source: SourceRange,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename = "styled")]
pub struct Styled {
    pub name: &'static str,
    pub content: Sequence,
    pub source: SourceRange,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename = "run")]
pub struct TextRun {
    pub value: String,
    pub source: SourceRange,
}

/// `\text{…}` 里的一段：文字，或 `$…$` 中的公式。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum TextPart {
    Run(TextRun),
    Formula(Sequence),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename = "text")]
pub struct Text {
    pub name: &'static str,
    pub parts: Vec<TextPart>,
    pub source: SourceRange,
}

/// 空白，宽度以 em 计，负数表示收紧。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename = "space")]
pub struct Space {
    pub width: f64,
    pub source: SourceRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DelimiterSize {
    /// `\big` 到 `\Bigg`，1 到 4。
    Fixed(u8),
    /// `\middle`，随外层括号伸缩。
    Middle,
}

impl Serialize for DelimiterSize {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Fixed(size) => serializer.serialize_u8(*size),
            Self::Middle => serializer.serialize_str("middle"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename = "delimiter")]
pub struct Delimiter {
    pub value: &'static str,
    pub size: DelimiterSize,
    pub source: SourceRange,
}

/// `\displaystyle` 等字号开关。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename = "switch")]
pub struct Switch {
    pub style: &'static str,
    pub source: SourceRange,
}

/// 编号与标签，只记录，不影响公式内容。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename = "marker")]
pub struct Marker {
    pub command: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    pub source: SourceRange,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Document {
    pub grammar: &'static str,
    pub latex: String,
    pub root: Sequence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DiagnosticCode {
    UnsupportedCommand,
    UnexpectedToken,
    MissingArgument,
    DuplicateScript,
    LimitExceeded,
}

/// 解析失败的原因与位置。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    pub code: DiagnosticCode,
    pub offset: usize,
    pub message: String,
}
