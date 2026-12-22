//! 把语法树投影成槽位，对应 `visual/slots.ts`。

use super::{Caret, units};
use crate::latex::model::{Boundary, Document, Expression, Sequence, SourceRange, TextPart};

/// 一段可编辑的内容。
#[derive(Debug, Clone)]
pub struct Slot<'a> {
    pub id: String,
    /// 在所属成分中的角色，例如 `numerator`、`cell-0-1`；整个公式是 `root`。
    pub role: String,
    /// 所属的成分，整个公式没有。
    pub owner: Option<&'a Expression>,
    pub children: &'a [Expression],
    pub boundary: Option<Boundary>,
    /// 内容在源码中的范围，不含括起它的符号。
    pub from: usize,
    pub to: usize,
    /// 没有括号的参数，改动时要补上花括号。
    pub wrap: bool,
    /// 所属成分在外层槽位中的位置。
    pub parent: Option<Caret>,
}

/// 成分的一个参数。
struct Argument<'a> {
    role: String,
    children: &'a [Expression],
    source: SourceRange,
    boundary: Option<Boundary>,
}

impl<'a> Argument<'a> {
    fn new(role: impl Into<String>, sequence: &'a Sequence) -> Self {
        Self {
            role: role.into(),
            children: &sequence.children,
            source: sequence.source,
            boundary: sequence.boundary,
        }
    }

    /// 上下标的主体可以是单个成分，也自成一个槽位。
    fn base(expression: &'a Expression) -> Self {
        match expression {
            Expression::Sequence(sequence) => Self::new("base", sequence),
            _ => Self {
                role: "base".into(),
                children: std::slice::from_ref(expression),
                source: expression.source(),
                boundary: None,
            },
        }
    }
}

/// 一个成分的参数，按阅读顺序。
fn arguments(expression: &Expression) -> Vec<Argument<'_>> {
    let mut found = Vec::new();
    let mut add = |role: &str, sequence| found.push(Argument::new(role, sequence));
    match expression {
        Expression::Fraction(node) => {
            add("numerator", &node.numerator);
            add("denominator", &node.denominator);
        }
        Expression::Radical(node) => {
            node.degree.iter().for_each(|degree| add("degree", degree));
            add("radicand", &node.radicand);
        }
        Expression::Scripts(node) => {
            let scripts = [
                ("subscript", &node.subscript),
                ("superscript", &node.superscript),
            ];
            let scripts = scripts
                .into_iter()
                .filter_map(|(role, script)| Some(Argument::new(role, script.as_ref()?)));
            found.push(Argument::base(&node.base));
            found.extend(scripts);
        }
        Expression::Operator(node) => {
            node.lower.iter().for_each(|lower| add("lower", lower));
            node.upper.iter().for_each(|upper| add("upper", upper));
            node.body.iter().for_each(|body| add("body", body));
        }
        Expression::Function(node) => {
            node.subscript.iter().for_each(|one| add("subscript", one));
            let upper = &node.superscript;
            upper.iter().for_each(|one| add("superscript", one));
            node.argument.iter().for_each(|one| add("argument", one));
        }
        Expression::Fence(node) => add("content", &node.content),
        Expression::Accent(node) => {
            add("content", &node.content);
            let annotation = &node.annotation;
            annotation.iter().for_each(|one| add("annotation", one));
        }
        Expression::Matrix(node) => {
            for (row, cells) in node.rows.iter().enumerate() {
                for (column, cell) in cells.iter().enumerate() {
                    add(&format!("cell-{row}-{column}"), cell);
                }
            }
        }
        Expression::Styled(node) => add("content", &node.content),
        Expression::Text(node) => {
            for (index, part) in node.parts.iter().enumerate() {
                if let TextPart::Formula(formula) = part {
                    add(&format!("math-{index}"), formula);
                }
            }
        }
        Expression::Sequence(node) => add("group", node),
        Expression::Symbol(_)
        | Expression::Space(_)
        | Expression::Delimiter(_)
        | Expression::Switch(_)
        | Expression::Marker(_) => {}
    }
    found
}

/// 公式的全部槽位，外层在前，同层按阅读顺序。
pub fn slots(document: &Document) -> Vec<Slot<'_>> {
    let mut found = Vec::new();
    let root = Argument::new("root", &document.root);
    visit(&mut found, root, "root".into(), None, None);
    found
}

fn visit<'a>(
    found: &mut Vec<Slot<'a>>,
    argument: Argument<'a>,
    id: String,
    owner: Option<&'a Expression>,
    parent: Option<Caret>,
) {
    let Argument {
        role,
        children,
        source,
        boundary,
    } = argument;
    let delimited = matches!(boundary, Some(Boundary::Brace | Boundary::Bracket));
    found.push(Slot {
        id: id.clone(),
        role,
        owner,
        children,
        boundary,
        from: source.start,
        to: source.end - usize::from(delimited),
        wrap: parent.is_some() && boundary.is_none(),
        parent,
    });
    for (index, child) in children.iter().enumerate() {
        for argument in arguments(child) {
            let inner = format!("{id}/{index}/{}", argument.role);
            let parent = Some(Caret::new(id.clone(), index));
            visit(found, argument, inner, Some(child), parent);
        }
    }
}

/// 整个成分在源码中的范围，连同括起它的花括号。
pub fn child_span(expression: &Expression, source: &[u16]) -> (usize, usize) {
    let SourceRange { start, end } = expression.source();
    let grouped = match expression {
        Expression::Sequence(_) => true,
        Expression::Scripts(node) => matches!(*node.base, Expression::Sequence(_)),
        _ => false,
    };
    let opened = start > 0 && source[start - 1] == u16::from(b'{');
    (start - usize::from(grouped && opened), end)
}

/// 源码中某个位置对应的光标，落在最里层的槽位里。
pub fn caret_at_source(document: &Document, offset: usize) -> Caret {
    let slots = slots(document);
    let within = |slot: &&Slot| offset >= slot.from && offset <= slot.to;
    let slot = slots.iter().rev().find(within).unwrap_or(&slots[0]);
    let source = units(&document.latex);
    let mut children = slot.children.iter();
    let index = children.position(|child| child_span(child, &source).1 > offset);
    Caret::new(slot.id.clone(), index.unwrap_or(slot.children.len()))
}
