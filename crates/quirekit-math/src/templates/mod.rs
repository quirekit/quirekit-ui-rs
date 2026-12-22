//! 公式模板，对应 `packages/math` 的 `templates`。

mod catalog;

use std::sync::OnceLock;

use crate::{
    latex::model::Document,
    visual::{Slot, slots},
};

/// 模板写法里放选中内容的位置，插入后不留下。
pub const MARKER: char = '◊';

/// 模板与命令的分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Basic,
    Calculus,
    Operators,
    Functions,
    Accents,
    Delimiters,
    Matrix,
    Sequences,
    Greek,
    Symbols,
    Common,
}

impl Group {
    /// 按工具栏上的顺序。
    pub const ALL: [Self; 11] = [
        Self::Basic,
        Self::Calculus,
        Self::Operators,
        Self::Functions,
        Self::Accents,
        Self::Delimiters,
        Self::Matrix,
        Self::Sequences,
        Self::Greek,
        Self::Symbols,
        Self::Common,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Basic => "basic",
            Self::Calculus => "calculus",
            Self::Operators => "operators",
            Self::Functions => "functions",
            Self::Accents => "accents",
            Self::Delimiters => "delimiters",
            Self::Matrix => "matrix",
            Self::Sequences => "sequences",
            Self::Greek => "greek",
            Self::Symbols => "symbols",
            Self::Common => "common",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Basic => "分数、根式与角标",
            Self::Calculus => "积分与微分",
            Self::Operators => "求和与大型运算",
            Self::Functions => "函数与对数",
            Self::Accents => "重音与注释",
            Self::Delimiters => "括号与取整",
            Self::Matrix => "矩阵与分段",
            Self::Sequences => "数列与级数",
            Self::Greek => "希腊字母",
            Self::Symbols => "运算与关系",
            Self::Common => "常用公式",
        }
    }
}

/// 一个可以整体插入的结构。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template {
    pub id: String,
    pub label: String,
    pub english: String,
    pub group: Group,
    /// 源码，其中有一个 [`MARKER`]。
    pub pattern: String,
    /// 搜索用的别名。
    pub keywords: Vec<&'static str>,
    /// 图样与写法不同时另写的图样。
    pub preview: Option<&'static str>,
    /// 没有选区时套住光标前的成分。
    pub capture_previous: bool,
    /// 这个模板加的下标与上标；光标前的成分已有上下标时直接补上，不再套一层。
    pub scripts: Option<[Option<&'static str>; 2]>,
    /// 没有要填的空位，插入后光标回到它后面。
    pub completes: bool,
}

/// 全部模板，按图库里的顺序。
pub fn templates() -> &'static [Template] {
    static TEMPLATES: OnceLock<Vec<Template>> = OnceLock::new();
    TEMPLATES.get_or_init(catalog::all)
}

pub fn template(id: &str) -> Option<&'static Template> {
    templates().iter().find(|template| template.id == id)
}

/// 矩阵的行列数上限。
pub const MAX_MATRIX: usize = 8;

/// 能做成模板的矩阵环境。
const MATRICES: [(&str, &str, &str); 7] = [
    ("matrix", "无括号矩阵", "Matrix"),
    ("pmatrix", "圆括号矩阵", "Parenthesized matrix"),
    ("bmatrix", "方括号矩阵", "Bracketed matrix"),
    ("Bmatrix", "花括号矩阵", "Braced matrix"),
    ("vmatrix", "行列式", "Determinant"),
    ("Vmatrix", "双竖线矩阵", "Double-bar matrix"),
    ("cases", "分段函数", "Piecewise function"),
];

/// 指定行列数的矩阵；分段函数只能是两列。
pub fn matrix_template(environment: &str, rows: usize, columns: usize) -> Option<Template> {
    let (name, label, english) = MATRICES
        .into_iter()
        .find(|(name, ..)| *name == environment)?;
    let within = |count| (1..=MAX_MATRIX).contains(&count);
    if !within(rows) || !within(columns) || name == "cases" && columns != 2 {
        return None;
    }
    let row = "&".repeat(columns - 1);
    let cells = vec![row; rows].join("\\\\");
    Some(Template {
        keywords: vec!["matrix", "矩阵", "数组", "行列式", "分段", name],
        ..Template::new(
            &format!("matrix-{name}"),
            label,
            english,
            Group::Matrix,
            &format!("\\begin{{{name}}}{MARKER}{cells}\\end{{{name}}}"),
            &[],
        )
    })
}

impl Template {
    fn new(
        id: &str,
        label: &str,
        english: &str,
        group: Group,
        pattern: &str,
        keywords: &[&'static str],
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            english: english.into(),
            group,
            pattern: pattern.into(),
            keywords: keywords.into(),
            preview: None,
            capture_previous: false,
            scripts: None,
            completes: false,
        }
    }
}

/// 插入后光标在源码中的位置：新内容里第一个空槽位，没有就用 `fallback`。
pub(crate) fn focus(document: &Document, start: usize, length: usize, fallback: usize) -> usize {
    let empty =
        |slot: &Slot| slot.children.is_empty() && slot.from >= start && slot.to <= start + length;
    let slots = slots(document);
    slots
        .iter()
        .find(|slot| empty(slot))
        .map_or(fallback, |slot| slot.from)
}
