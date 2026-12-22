//! 模板的图样，空位里填上例子，对应 `commands/preview.ts`。

use crate::{
    latex::{
        model::{Document, Expression},
        parse_math_latex,
    },
    templates::{MARKER, Template},
    visual::{Slot, slots},
};

/// 空位里的例子。
fn example(slot: &Slot, template: &Template) -> String {
    let role = &*slot.role;
    match slot.owner {
        Some(Expression::Matrix(node)) => {
            let cell = role.strip_prefix("cell-").and_then(|at| at.split_once('-'));
            let (row, column) = cell.expect("单元格的角色带有行列");
            if node.environment == "cases" {
                return match (row, column) {
                    ("0", "0") => "x",
                    ("0", _) => r"x\ge0",
                    (_, "0") => "-x",
                    _ => "x<0",
                }
                .into();
            }
            let number = |text: &str| text.parse::<usize>().unwrap_or(0);
            let (row, column) = (number(row), number(column));
            if node.rows.len() == 2 && node.rows[0].len() == 2 {
                return ["a", "b", "c", "d"][row * 2 + column].into();
            }
            return format!("a_{{{}{}}}", row + 1, column + 1);
        }
        Some(Expression::Operator(node)) => {
            let integral = node.name.contains("int");
            let limit = node.name == "lim";
            return match role {
                "lower" if limit => r"x\to0",
                "lower" if integral => "0",
                "lower" => "i=1",
                "upper" if integral => "1",
                "upper" => "n",
                _ if integral || limit => "f(x)",
                _ => "a_i",
            }
            .into();
        }
        _ => {}
    }
    let wide = [
        "widehat",
        "widetilde",
        "overbrace",
        "underbrace",
        "overline",
        "underline",
    ];
    match (role, slot.owner) {
        ("numerator", _) => "a",
        ("denominator", _) => "b",
        ("degree" | "superscript" | "annotation", _) => "n",
        ("subscript", Some(Expression::Function(_))) => "b",
        ("subscript", _) => "i",
        (_, Some(Expression::Accent(node))) if wide.contains(&node.name) => "a+b",
        _ if template.id.contains("derivative") => "f(x)",
        _ => "x",
    }
    .into()
}

/// 模板的图样，插入时用的仍是模板本身。
pub fn template_preview(template: &Template) -> Document {
    let parse = |source: &str| parse_math_latex(source).expect("模板可以解析");
    if let Some(preview) = template.preview {
        return parse(preview);
    }
    let blank = parse(&template.pattern.replace(MARKER, ""));
    let mut source: Vec<u16> = blank.latex.encode_utf16().collect();
    let slots = slots(&blank);
    let mut empty: Vec<_> = slots
        .iter()
        .filter(|slot| slot.children.is_empty())
        .collect();
    // 从后往前填，前面的位置不变。
    empty.sort_by_key(|slot| std::cmp::Reverse(slot.from));
    for slot in empty {
        let value = example(slot, template);
        let value = if slot.wrap {
            format!("{{{value}}}")
        } else {
            value
        };
        source.splice(slot.from..slot.to, value.encode_utf16());
    }
    parse(&String::from_utf16_lossy(&source))
}
