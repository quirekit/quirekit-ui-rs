//! 矩阵与多行公式，对应 `encode/matrix.ts`。

use super::{
    Encoder,
    build::{RunStyle, element, properties, property},
    structures::delimiter_properties,
    tables::matrix_fence,
};
use crate::{
    latex::{
        commands::ColumnAlign,
        model::{Expression, Matrix, SourceRange, Symbol},
    },
    omml::{OmmlElement, OmmlNode},
};

/// 写成多行公式的环境；返回值表示要不要对齐。
fn equation_array(environment: &str) -> Option<bool> {
    match environment {
        "aligned" | "split" | "align" | "align*" => Some(true),
        "gathered" | "gather" | "gather*" | "substack" => Some(false),
        _ => None,
    }
}

impl Encoder {
    pub(super) fn matrix(&mut self, matrix: &Matrix, style: RunStyle) -> Vec<OmmlNode> {
        if matches!(matrix.environment, "equation" | "equation*") {
            let cells = matrix.rows.iter().flatten();
            return cells.flat_map(|cell| self.sequence(cell, style)).collect();
        }
        if let Some(aligned) = equation_array(matrix.environment) {
            return vec![self.equation_array(matrix, aligned, style).into()];
        }
        if matrix.environment == "smallmatrix" {
            self.lose("small-matrix");
        }
        if matrix.column_lines.iter().flatten().any(|line| *line) || !matrix.row_lines.is_empty() {
            self.lose("array-rules");
        }
        let count = matrix.rows.iter().map(Vec::len).max().unwrap_or(0);
        let mut children = vec![properties("m:mPr", [Some(columns(matrix, count))]).into()];
        for row in &matrix.rows {
            let cells = (0..count)
                .map(|index| self.slot("m:e", row.get(index), style).into())
                .collect();
            children.push(element("m:mr", cells).into());
        }
        let table = element("m:m", children);
        let Some((open, close)) = matrix_fence(matrix.environment) else {
            return vec![table.into()];
        };
        let fenced = vec![
            delimiter_properties(open, close, None).into(),
            element("m:e", vec![table.into()]).into(),
        ];
        vec![element("m:d", fenced).into()]
    }

    /// 每行一个 `m:e`，对齐处是文字里的 `&`。
    fn equation_array(&mut self, matrix: &Matrix, aligned: bool, style: RunStyle) -> OmmlElement {
        let mark = Expression::Symbol(Symbol {
            value: "&".to_owned(),
            source: SourceRange { start: 0, end: 0 },
        });
        let spread = aligned.then(|| property("m:maxDist", "1"));
        let mut children = vec![properties("m:eqArrPr", [spread]).into()];
        for row in &matrix.rows {
            let mut content = Vec::new();
            for (index, cell) in row.iter().enumerate() {
                if index > 0 && aligned {
                    content.push(&mark);
                }
                content.extend(&cell.children);
            }
            children.push(element("m:e", self.children(&content, style)).into());
        }
        element("m:eqArr", children)
    }
}

/// 列设置，相邻且对齐相同的列合成一组。
fn columns(matrix: &Matrix, count: usize) -> OmmlElement {
    let mut groups: Vec<(ColumnAlign, usize)> = Vec::new();
    for index in 0..count {
        let align = matrix
            .columns
            .as_ref()
            .and_then(|columns| columns.get(index))
            .copied()
            .unwrap_or(ColumnAlign::Center);
        match groups.last_mut() {
            Some((last, count)) if *last == align => *count += 1,
            _ => groups.push((align, 1)),
        }
    }
    let groups = groups.into_iter().map(|(align, count)| {
        let align = match align {
            ColumnAlign::Left => "left",
            ColumnAlign::Center => "center",
            ColumnAlign::Right => "right",
        };
        let items = vec![
            property("m:count", &count.to_string()).into(),
            property("m:mcJc", align).into(),
        ];
        element("m:mc", vec![element("m:mcPr", items).into()]).into()
    });
    element("m:mcs", groups.collect())
}
