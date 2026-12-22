//! LaTeX 语法树的 MathML，对应 `output/structure.ts` 与 `output/families.ts`。

use icu_properties::{
    CodePointMapData,
    props::{GeneralCategory, GeneralCategoryGroup},
};

use super::Element;
use crate::{
    is_math_text_scalar,
    latex::{
        commands::{
            ACCENTS, ColumnAlign, ENVIRONMENTS, EXTENSIBLE_ARROWS, FRACTIONS, OPERATORS, Placement,
        },
        model::{
            Accent, Delimiter, DelimiterSize, Expression, Fraction, Function, Marker, Matrix,
            Operator, Sequence, Styled, Symbol, Text, TextPart,
        },
        styles::{STYLES, TEXTS},
    },
};

/// 写成标识符而不是运算符的符号。
const ORDINARY: &str = "∞∂∇∅ℏℓ℘ℜℑℵℶıȷ⊤♭♮♯♣♢♡♠△□◇°∠∡′";
/// 单独写的括号保持原大小，只有 `\left`、`\middle` 与尺寸命令会伸缩。
const PLAIN_DELIMITERS: &str = "()[]{}|‖⟨⟩⌊⌋⌈⌉/\\";
const DELIMITER_SIZES: [&str; 4] = ["1.2em", "1.623em", "2.047em", "2.470em"];
/// 函数名与参数之间看不见的“作用于”记号。
const APPLY: &str = "\u{2061}";
/// 函数名与参数之间的空隙。
const THIN: f64 = 0.1667;

/// 可编辑的公式里标记槽位、成分、光标位置和占位框的属性。
pub(crate) const SLOT: &str = "data-math-slot";
pub(crate) const CHILD: &str = "data-math-node-index";
pub(crate) const BOUNDARY: &str = "data-math-boundary";
pub(crate) const PLACEHOLDER: &str = "data-math-placeholder";

/// 成分的参数怎样写。
#[derive(Clone, Copy)]
pub(super) struct Slots<'a> {
    /// 可编辑的公式里所属成分的路径，参数写成带位置记号的槽位；只供显示的公式没有。
    path: Option<&'a str>,
}

impl Slots<'_> {
    pub const PLAIN: Self = Self { path: None };

    fn write(self, role: &str, node: &Sequence) -> Element {
        match self.path {
            Some(path) => slot(&format!("{path}/{role}"), &node.children),
            None => sequence(&node.children),
        }
    }

    fn optional(self, role: &str, node: &Option<Sequence>) -> Option<Element> {
        Some(self.write(role, node.as_ref()?))
    }

    /// 上下标的主体，可以是单个成分。
    fn base(self, node: &Expression) -> Element {
        if let Expression::Sequence(node) = node {
            return self.write("base", node);
        }
        if let Some(path) = self.path {
            return slot(&format!("{path}/base"), std::slice::from_ref(node));
        }
        let mut markup = expression(node, self);
        if markup.len() == 1 {
            markup.remove(0)
        } else {
            Element::row(markup)
        }
    }
}

pub(super) fn sequence(nodes: &[Expression]) -> Element {
    let children = nodes.iter().zip(styles(nodes));
    let children = children.flat_map(|(child, style)| {
        let markup = expression(child, Slots::PLAIN);
        match style {
            Some(style) => vec![switched(style, markup)],
            None => markup,
        }
    });
    Element::row(children.collect())
}

/// 每个成分前面最近的字号开关。
fn styles(nodes: &[Expression]) -> impl Iterator<Item = Option<&'static str>> {
    nodes.iter().scan(None, |style, child| {
        let own = *style;
        if let Expression::Switch(switch) = child {
            *style = Some(switch.style);
        }
        Some(own)
    })
}

/// 可编辑的一段：整段、每个成分和成分之间都有标记，排版后由它们得到位置。
pub(super) fn slot(id: &str, nodes: &[Expression]) -> Element {
    let boundary = || {
        let space = Element::new("mspace", Vec::new()).with(BOUNDARY, "true");
        ["width", "height", "depth"]
            .into_iter()
            .fold(space, |space, name| space.with(name, "0px"))
    };
    let mut children = Vec::new();
    for (index, (child, style)) in nodes.iter().zip(styles(nodes)).enumerate() {
        let path = format!("{id}/{index}");
        let markup = expression(child, Slots { path: Some(&path) });
        let markup = match style {
            Some(style) => vec![switched(style, markup)],
            None => markup,
        };
        children.extend([
            boundary(),
            Element::row(markup).with(CHILD, index.to_string()),
        ]);
    }
    children.push(boundary());
    if nodes.is_empty() {
        children.push(Element::token("mtext", "□").with(PLACEHOLDER, "true"));
    }
    Element::row(children).with(SLOT, id)
}

fn expression(node: &Expression, slots: Slots) -> Vec<Element> {
    vec![match node {
        Expression::Symbol(node) => symbol(node),
        Expression::Fraction(node) => fraction(node, slots),
        Expression::Radical(node) => {
            let base = Element::row(vec![slots.write("radicand", &node.radicand)]);
            match &node.degree {
                Some(degree) => Element::new("mroot", vec![base, slots.write("degree", degree)]),
                None => Element::new("msqrt", vec![base]),
            }
        }
        Expression::Scripts(node) => {
            let stacked = matches!(&*node.base, Expression::Styled(Styled { name, .. }) if *name == "operatorname*");
            let lower = slots.optional("subscript", &node.subscript);
            let upper = slots.optional("superscript", &node.superscript);
            scripted(slots.base(&node.base), lower, upper, stacked)
        }
        Expression::Sequence(node) => slots.write("group", node),
        Expression::Operator(node) => operator(node, slots),
        Expression::Function(node) => function(node, slots),
        Expression::Fence(node) => {
            fenced(slots.write("content", &node.content), node.open, node.close)
        }
        Expression::Accent(node) => accent(node, slots),
        Expression::Matrix(node) => matrix(node, slots),
        Expression::Styled(node) => styled(node, slots),
        Expression::Text(node) => text(node, slots),
        Expression::Space(node) => Element::space(node.width),
        Expression::Delimiter(node) => delimiter(node),
        Expression::Switch(_) => return Vec::new(),
        Expression::Marker(node) => return marker(node),
    }]
}

/// 放上下标或上下限。
fn scripted(
    base: Element,
    lower: Option<Element>,
    upper: Option<Element>,
    above_below: bool,
) -> Element {
    let tag = match (lower.is_some(), upper.is_some(), above_below) {
        (false, false, _) => return base,
        (true, true, true) => "munderover",
        (true, true, false) => "msubsup",
        (true, false, true) => "munder",
        (true, false, false) => "msub",
        (false, true, true) => "mover",
        (false, true, false) => "msup",
    };
    let scripts = lower.into_iter().chain(upper);
    Element::new(tag, std::iter::once(base).chain(scripts).collect())
}

/// 两侧加可伸长的括号，空字符串表示没有。
fn fenced(content: Element, open: &str, close: &str) -> Element {
    let fence = |glyph: &str| {
        (!glyph.is_empty()).then(|| {
            Element::token("mo", glyph)
                .with("fence", "true")
                .with("stretchy", "true")
        })
    };
    Element::row(
        fence(open)
            .into_iter()
            .chain([content])
            .chain(fence(close))
            .collect(),
    )
}

/// 按字号开关排后面的内容。
fn switched(style: &str, children: Vec<Element>) -> Element {
    let (display, level) = match style {
        "display" => ("true", "0"),
        "text" => ("false", "0"),
        "script" => ("false", "1"),
        _ => ("false", "2"),
    };
    Element::new("mstyle", children)
        .with("displaystyle", display)
        .with("scriptlevel", level)
}

fn identifier(text: &str) -> Element {
    Element::token("mi", text).with("mathvariant", "normal")
}

fn symbol(node: &Symbol) -> Element {
    let value = node.value.as_str();
    let mut chars = value.chars();
    let single = chars.next().filter(|_| chars.next().is_none());
    let category = single.map(|c| CodePointMapData::<GeneralCategory>::new().get(c));
    let among = |set: &str| single.is_some_and(|c| set.contains(c));
    if category.is_some_and(|category| GeneralCategoryGroup::Number.contains(category)) {
        Element::token("mn", value)
    } else if is_math_text_scalar(value) {
        Element::token("mtext", value)
    } else if category.is_some_and(|category| GeneralCategoryGroup::Letter.contains(category)) {
        Element::token("mi", value)
    } else if among(ORDINARY) {
        identifier(value)
    } else if among(PLAIN_DELIMITERS) {
        Element::token("mo", value).with("stretchy", "false")
    } else {
        Element::token("mo", value)
    }
}

fn fraction(node: &Fraction, slots: Slots) -> Element {
    let preset = FRACTIONS
        .iter()
        .find(|preset| preset.name == node.command)
        .expect("分式命令取自命令表");
    let mut markup = Element::new(
        "mfrac",
        vec![
            slots.write("numerator", &node.numerator),
            slots.write("denominator", &node.denominator),
        ],
    );
    if !preset.rule {
        markup = markup.with("linethickness", "0");
    }
    if preset.parentheses {
        let (open, close) = (Element::token("mo", "("), Element::token("mo", ")"));
        markup = Element::row(vec![open, markup, close]);
    }
    match preset.style {
        Some(style) => switched(style, vec![markup]),
        None => markup,
    }
}

fn operator(node: &Operator, slots: Slots) -> Element {
    let (_, glyph, _) = OPERATORS
        .iter()
        .find(|(name, ..)| *name == node.name)
        .expect("运算符取自命令表");
    let named = glyph.starts_with(|c: char| c.is_ascii_alphabetic());
    let base = if named {
        identifier(glyph)
    } else {
        Element::token("mo", *glyph)
            .with("largeop", "true")
            .with("movablelimits", "false")
    };
    let above_below = node.placement == Placement::AboveBelow;
    let mut children = vec![scripted(
        base,
        slots.optional("lower", &node.lower),
        slots.optional("upper", &node.upper),
        above_below,
    )];
    if node.body.is_some() || named {
        children.push(Element::space(THIN));
    }
    children.extend(slots.optional("body", &node.body));
    Element::row(children)
}

fn function(node: &Function, slots: Slots) -> Element {
    let name = scripted(
        identifier(node.name),
        slots.optional("subscript", &node.subscript),
        slots.optional("superscript", &node.superscript),
        false,
    );
    let mut children = vec![name, Element::token("mo", APPLY)];
    if let Some(argument) = &node.argument {
        children.extend([Element::space(THIN), slots.write("argument", argument)]);
    }
    Element::row(children)
}

fn accent(node: &Accent, slots: Slots) -> Element {
    let preset = ACCENTS
        .iter()
        .find(|preset| preset.name == node.name)
        .expect("装饰命令取自命令表");
    let content = slots.write("content", &node.content);
    let annotation = slots.optional("annotation", &node.annotation);
    if EXTENSIBLE_ARROWS.contains(&node.name) {
        let arrow = Element::token("mo", preset.glyph)
            .with("stretchy", "true")
            .with("minsize", "1.8em");
        return match annotation {
            Some(annotation) => Element::new("munderover", vec![arrow, annotation, content]),
            None => Element::new("mover", vec![arrow, content]),
        };
    }
    let (tag, attribute) = if preset.under {
        ("munder", "accentunder")
    } else {
        ("mover", "accent")
    };
    let accented = if preset.glyph.is_empty() {
        content
    } else {
        let mark = Element::token("mo", preset.glyph).with("stretchy", preset.stretchy.to_string());
        Element::new(tag, vec![content, mark]).with(attribute, "true")
    };
    match annotation {
        Some(annotation) => Element::new(tag, vec![accented, annotation]).with(attribute, "false"),
        None => accented,
    }
}

fn matrix(node: &Matrix, slots: Slots) -> Element {
    let (_, preset) = ENVIRONMENTS
        .iter()
        .find(|(name, _)| *name == node.environment)
        .expect("环境取自命令表");
    let width = node.rows.iter().map(Vec::len).max().unwrap_or(0);
    let aligns: Vec<_> = (0..width)
        .map(|index| {
            let align = node
                .columns
                .as_ref()
                .and_then(|columns| columns.get(index).copied())
                .unwrap_or(preset.align[index % preset.align.len()]);
            match align {
                ColumnAlign::Left => "left",
                ColumnAlign::Center => "center",
                ColumnAlign::Right => "right",
            }
        })
        .collect();
    let rows = node.rows.iter().enumerate().map(|(row, cells)| {
        let cells = cells.iter().enumerate().map(|(column, cell)| {
            let cell = slots.write(&format!("cell-{row}-{column}"), cell);
            Element::new("mtd", vec![cell])
        });
        Element::new("mtr", cells.collect())
    });
    let mut table = Element::new("mtable", rows.collect()).with("columnalign", aligns.join(" "));
    if let Some(spacing) = preset.spacing {
        let spacing: Vec<_> = spacing.split(' ').collect();
        let gaps: Vec<_> = (0..width.saturating_sub(1).max(1))
            .map(|index| spacing[index % 2])
            .collect();
        table = table.with("columnspacing", gaps.join(" "));
    }
    let solid = |line: bool| if line { "solid" } else { "none" };
    let lines = node.column_lines.as_deref().unwrap_or_default();
    if lines.len() > 2 && lines[1..lines.len() - 1].contains(&true) {
        let inner: Vec<_> = lines[1..width.min(lines.len())]
            .iter()
            .map(|&line| solid(line))
            .collect();
        table = table.with("columnlines", inner.join(" "));
    }
    let rules = &node.row_lines;
    if rules.iter().any(|&rule| rule > 0 && rule < node.rows.len()) {
        let inner: Vec<_> = (1..node.rows.len())
            .map(|row| solid(rules.contains(&row)))
            .collect();
        table = table.with("rowlines", inner.join(" "));
    }
    // 最外侧的线是整张表的边框，不是行列之间的分隔。
    let edges = [
        (rules.contains(&0), "top"),
        (rules.contains(&node.rows.len()), "bottom"),
        (lines.first() == Some(&true), "left"),
        (lines.get(width) == Some(&true), "right"),
    ];
    let edges: Vec<_> = edges
        .iter()
        .filter(|(drawn, _)| *drawn)
        .map(|(_, edge)| *edge)
        .collect();
    if !edges.is_empty() {
        table = Element::new("menclose", vec![table]).with("notation", edges.join(" "));
    }
    if preset.small {
        table = Element::new("mstyle", vec![table]).with("scriptlevel", "1");
    }
    fenced(table, preset.open, preset.close)
}

fn styled(node: &Styled, slots: Slots) -> Element {
    let content = slots.write("content", &node.content);
    let transparent =
        |content| Element::new("mstyle", vec![content]).with("mathcolor", "transparent");
    let paren = |glyph| Element::token("mo", glyph);
    match node.name {
        "operatorname" | "operatorname*" => Element::row(vec![
            Element::new("mstyle", vec![content]).with("mathvariant", "normal"),
            Element::token("mo", APPLY),
        ]),
        "boxed" => Element::new("menclose", vec![content]).with("notation", "box"),
        "phantom" => transparent(content),
        "hphantom" => Element::new("mpadded", vec![transparent(content)])
            .with("height", "0")
            .with("depth", "0"),
        "vphantom" => Element::new("mpadded", vec![transparent(content)]).with("width", "0"),
        "pmod" => Element::row(vec![
            Element::space(1.0),
            paren("("),
            identifier("mod"),
            Element::space(0.333),
            content,
            paren(")"),
        ]),
        "mod" => Element::row(vec![
            Element::space(1.0),
            identifier("mod"),
            Element::space(0.333),
            content,
        ]),
        name => {
            let variant = STYLES
                .iter()
                .find(|(style, _)| *style == name)
                .and_then(|(_, variant)| *variant)
                .unwrap_or("normal");
            Element::new("mstyle", vec![content]).with("mathvariant", variant)
        }
    }
}

/// 文字里的空格写成不换行空格，以免被 MathML 去掉。
fn text(node: &Text, slots: Slots) -> Element {
    let variant = TEXTS
        .iter()
        .find(|(name, _)| *name == node.name)
        .map_or("normal", |(_, variant)| *variant);
    let parts = node
        .parts
        .iter()
        .enumerate()
        .map(|(index, part)| match part {
            TextPart::Run(run) => Element::token("mtext", run.value.replace(' ', "\u{A0}"))
                .with("mathvariant", variant),
            TextPart::Formula(formula) => slots.write(&format!("math-{index}"), formula),
        });
    Element::row(parts.collect())
}

fn delimiter(node: &Delimiter) -> Element {
    if node.value.is_empty() {
        return Element::row(Vec::new());
    }
    let mark = Element::token("mo", node.value)
        .with("stretchy", "true")
        .with("symmetric", "true");
    match node.size {
        DelimiterSize::Middle => mark.with("lspace", "0.05em").with("rspace", "0.05em"),
        DelimiterSize::Fixed(size) => {
            let extent = DELIMITER_SIZES[usize::from(size) - 1];
            mark.with("minsize", extent).with("maxsize", extent)
        }
    }
}

/// 编号排在公式末尾，其余标记不显示。
fn marker(node: &Marker) -> Vec<Element> {
    let text = node.text.as_deref().unwrap_or_default();
    let text = match node.command {
        "tag" => format!("({text})"),
        "tag*" => text.to_owned(),
        _ => return Vec::new(),
    };
    vec![Element::space(1.0), Element::token("mtext", text)]
}
