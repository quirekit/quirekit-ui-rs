//! 矩阵与多行公式，对应 `decode/arrays.ts`。

use super::{Result, properties::properties, slot, unsupported};
use crate::{
    js,
    omml::{OmmlElement, OmmlNode, defaults::property_value},
};

/// 列数的上限。再多的列写成 LaTeX 也超过源码长度的限制，结果同样是放弃。
const MAX_COLUMNS: f64 = 20000.0;

/// 列组的列数，按 JS 的 `Number()` 与数组长度的规则取值。
fn column_count(text: &str) -> usize {
    let text = text.trim_matches(js::is_space);
    let hex = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
        .map(|digits| u64::from_str_radix(digits, 16).map_or(0.0, |value| value as f64));
    let decimal = text
        .bytes()
        .all(|byte| byte.is_ascii_digit() || b"+-.eE".contains(&byte));
    let count = hex.unwrap_or_else(|| text.parse().ok().filter(|_| decimal).unwrap_or(0.0));
    count.clamp(0.0, MAX_COLUMNS) as usize
}

pub fn decode_matrix(node: &OmmlElement, environment: &str) -> Result<String> {
    let values = properties(node, "m:mPr", &["m:mcs", "m:baseJc"], "矩阵")?;
    if values.get("m:baseJc").unwrap_or("center") != "center" {
        return unsupported("不支持非居中的矩阵基线对齐");
    }
    let mut aligns = String::new();
    let groups = node.child("m:mPr").and_then(|item| item.child("m:mcs"));
    for item in groups.iter().flat_map(|groups| groups.elements()) {
        let values = properties(item, "m:mcPr", &["m:count", "m:mcJc"], "矩阵列")?;
        let letter = match values.get("m:mcJc").unwrap_or("center") {
            "left" => "l",
            "center" => "c",
            "right" => "r",
            _ => return unsupported("不支持该矩阵列对齐"),
        };
        aligns.push_str(&letter.repeat(column_count(values.get("m:count").unwrap_or("1"))));
    }
    let mut rows = Vec::new();
    for row in node.elements().filter(|item| item.tag == "m:mr") {
        let cells: Result<Vec<_>> = row.elements().map(|cell| slot(Some(cell), false)).collect();
        rows.push(cells?.join(" & "));
    }
    let rows = rows.join(" \\\\ ");
    if aligns.bytes().all(|letter| letter == b'c') {
        return Ok(format!(
            "\\begin{{{environment}}}{rows}\\end{{{environment}}}"
        ));
    }
    if environment != "matrix" {
        return unsupported("不支持带括号且非居中对齐的矩阵");
    }
    Ok(format!("\\begin{{array}}{{{aligns}}}{rows}\\end{{array}}"))
}

/// 一行里对齐记号的个数，普通文字里的 `&` 不算。
fn row_alignments(row: &OmmlElement) -> usize {
    row.elements()
        .filter(|item| item.tag == "m:r")
        .filter(|run| {
            let normal = run.child("m:rPr").and_then(|style| style.child("m:nor"));
            normal.is_none_or(|normal| property_value(normal) != Some("1"))
        })
        .flat_map(OmmlElement::elements)
        .filter(|part| matches!(part.tag.as_str(), "m:t" | "w:t"))
        .flat_map(|part| &part.children)
        .map(|node| match node {
            OmmlNode::Text(text) => text.matches('&').count(),
            OmmlNode::Element(_) => 0,
        })
        .sum()
}

pub fn decode_equation_array(node: &OmmlElement) -> Result<String> {
    let spread = properties(node, "m:eqArrPr", &["m:maxDist"], "方程组")?.is_on("m:maxDist");
    let rows: Vec<_> = node.elements().filter(|item| item.tag == "m:e").collect();
    let alignments = rows.iter().copied().map(row_alignments).max().unwrap_or(0);
    if !spread && alignments > 1 {
        return unsupported("不支持未启用分布对齐的多列方程组");
    }
    let aligned = spread || alignments == 1;
    let rows: Result<Vec<_>> = rows.iter().map(|row| slot(Some(row), aligned)).collect();
    let rows = rows?.join(" \\\\ ");
    let environment = if aligned { "aligned" } else { "gathered" };
    Ok(format!(
        "\\begin{{{environment}}}{rows}\\end{{{environment}}}"
    ))
}
