//! 矩阵与对齐的多行公式。

use super::{
    bbox::Bbox,
    build::{Layout, parse_length},
    font::Direction,
    tree::Id,
};

/// 行列之间分隔线的粗细。
pub(super) const LINE: f64 = 0.07;
/// 行间距（1ex）与列间距的默认值。
const ROW_SPACE: f64 = 0.431;
const COLUMN_SPACE: f64 = 0.8;

#[derive(Debug, Clone, Default)]
pub(super) struct Table {
    /// 各行的高、深与各列的宽，内容伸长以后才算。
    extents: Option<Extents>,
    /// 第 `i` 项在第 `i` 列（行）之后。
    pub column_space: Vec<f64>,
    pub column_lines: Vec<bool>,
    pub row_lines: Vec<bool>,
    columns: usize,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Extents {
    pub heights: Vec<f64>,
    pub depths: Vec<f64>,
    pub widths: Vec<f64>,
}

impl Layout {
    /// 按行列排列的单元格。
    pub fn cells(&self, id: Id) -> Vec<Vec<Id>> {
        let rows = self.tree.nodes[id].children.iter();
        rows.map(|&row| self.tree.nodes[row].children.clone())
            .collect()
    }

    pub fn build_table(&mut self, id: Id) {
        let cells = self.cells(id);
        let columns = cells.iter().map(Vec::len).max().unwrap_or(0);
        // 列出的值不够时重复最后一个。
        let list = |name: &str, count: usize| -> Vec<Option<String>> {
            let value = self.tree.nodes[id].attribute(name).unwrap_or_default();
            let values: Vec<_> = value.split_whitespace().map(str::to_owned).collect();
            (0..count)
                .map(|index| values.get(index).or(values.last()).cloned())
                .collect()
        };
        let drawn = |name: &str, count: usize| {
            let lines = list(name, count);
            let lines = lines.iter();
            lines
                .map(|line| line.as_ref().is_some_and(|line| line != "none"))
                .collect()
        };
        let between = columns.saturating_sub(1);
        let table = Table {
            extents: None,
            column_space: list("columnspacing", between)
                .iter()
                .map(|space| space.as_deref().map_or(COLUMN_SPACE, parse_length))
                .collect(),
            column_lines: drawn("columnlines", between),
            row_lines: drawn("rowlines", cells.len().saturating_sub(1)),
            columns,
        };
        self.items[id].table = Some(Box::new(table));
        for column in 0..columns {
            self.stretch_column(id, &cells, column);
        }
        for row in &cells {
            self.stretch_cells(row);
        }
    }

    /// 同一列的横向箭头伸长到列宽。
    fn stretch_column(&mut self, id: Id, cells: &[Vec<Id>], column: usize) {
        let cells = cells.iter().filter_map(|row| row.get(column));
        let contents: Vec<_> = cells.map(|&cell| self.child(cell, 0)).collect();
        let mut stretchy = contents.clone();
        stretchy.retain(|&content| {
            self.items[content].stretch.is_none()
                && self.can_stretch(content, Direction::Horizontal)
        });
        if stretchy.is_empty() {
            return;
        }
        let all = stretchy.len() == self.tree.nodes[id].children.len();
        let mut width = 0.0_f64;
        for content in contents {
            if self.items[content].stretch.is_none() {
                width = width.max(self.bbox(content).w);
            } else if all {
                width = width.max(self.provisional_bbox(content).w);
            }
        }
        self.extents(id);
        for content in stretchy {
            let own = self.bbox(content).w;
            let core = self.tree.core_operator(content);
            self.stretch_to(core, &[width.max(own) / self.core_scale(content)], false);
            let own = self.bbox(content).w;
            let table = self.items[id].table.as_mut().expect("正在建立表格");
            let extents = table.extents.as_mut().expect("刚刚算过");
            extents.widths[column] = extents.widths[column].max(own);
        }
    }

    /// 单独成格的括号伸长到与整行同高。
    fn stretch_cells(&mut self, cells: &[Id]) {
        let contents: Vec<_> = cells.iter().map(|&cell| self.child(cell, 0)).collect();
        let stretchy = self.stretchy(&contents, Direction::Vertical);
        if stretchy.is_empty() || contents.len() < 2 {
            return;
        }
        let all = stretchy.len() == contents.len();
        let (mut height, mut depth) = (0.0_f64, 0.0_f64);
        for content in contents {
            let bbox = if self.items[content].stretch.is_none() {
                self.bbox(content)
            } else if all {
                self.provisional_bbox(content)
            } else {
                continue;
            };
            height = height.max(bbox.h);
            depth = depth.max(bbox.d);
        }
        for content in stretchy {
            let scale = self.core_scale(content);
            let core = self.tree.core_operator(content);
            self.stretch_to(core, &[height * scale, depth * scale], false);
        }
    }

    pub fn extents(&mut self, id: Id) -> Extents {
        let table = self.table(id);
        if let Some(extents) = &table.extents {
            return extents.clone();
        }
        let cells = self.cells(id);
        let mut extents = Extents {
            heights: vec![0.0; cells.len()],
            depths: vec![0.0; cells.len()],
            widths: vec![0.0; table.columns],
        };
        for (row, cells) in cells.iter().enumerate() {
            for (column, &cell) in cells.iter().enumerate() {
                let bbox = self.bbox(cell);
                // 每行至少有一行文字那么高。
                extents.heights[row] = extents.heights[row].max(bbox.h).max(0.75);
                extents.depths[row] = extents.depths[row].max(bbox.d).max(0.25);
                extents.widths[column] = extents.widths[column].max(bbox.w);
            }
        }
        let table = self.items[id].table.as_mut().expect("建立时已有表格数据");
        table.extents.insert(extents).clone()
    }

    pub fn table(&self, id: Id) -> &Table {
        self.items[id].table.as_ref().expect("建立时已有表格数据")
    }

    pub fn measure_table(&mut self, id: Id, bbox: &mut Bbox) {
        let extents = self.extents(id);
        let table = self.table(id);
        let lines = |lines: &[bool]| LINE * lines.iter().filter(|line| **line).count() as f64;
        let rows = extents.heights.iter().chain(&extents.depths).sum::<f64>();
        let height = rows + table.row_lines.len() as f64 * ROW_SPACE + lines(&table.row_lines);
        bbox.w = extents
            .widths
            .iter()
            .chain(&table.column_space)
            .sum::<f64>()
            + lines(&table.column_lines);
        let axis = self.font().params.axis_height;
        bbox.h = height / 2.0 + axis;
        bbox.d = height / 2.0 - axis;
    }

    /// 第 `row` 行之后到下一行之间的空隙与线。
    pub fn row_gap(&self, id: Id, row: usize) -> (f64, Option<f64>) {
        match self.table(id).row_lines.get(row) {
            Some(line) => (ROW_SPACE, line.then_some(LINE)),
            None => (0.0, None),
        }
    }
}
