//! 矩阵、多行公式等环境，对应 `structures/matrices.ts`。

use crate::{
    js,
    latex::{
        commands::{ColumnAlign, ENVIRONMENTS, MAX_ENVIRONMENT_COLUMNS, MAX_ENVIRONMENT_ROWS},
        model::{Boundary, DiagnosticCode, Expression, Matrix, Sequence},
        parser::Parser,
        reader::{Reader, Result},
        styles::lookup,
    },
};

const LENGTH_UNITS: [&str; 12] = [
    "pt", "em", "ex", "mm", "cm", "in", "mu", "bp", "pc", "dd", "cc", "sp",
];

/// `array` 的列对齐，以及各列边界上有没有竖线。
type ArrayColumns = (Vec<ColumnAlign>, Vec<bool>);

fn array_columns(reader: &mut Reader) -> Result<ArrayColumns> {
    reader.expect("{")?;
    let mut columns = Vec::new();
    let mut lines = vec![false];
    loop {
        let align = match reader.peek() {
            Some('}') => break,
            Some('|') => {
                lines[columns.len()] = true;
                None
            }
            Some('l') => Some(ColumnAlign::Left),
            Some('c') => Some(ColumnAlign::Center),
            Some('r') => Some(ColumnAlign::Right),
            Some(c) if js::is_space(c) => None,
            _ => {
                return reader.fail(
                    DiagnosticCode::UnsupportedCommand,
                    "Array columns support l, c, r and |.",
                );
            }
        };
        if let Some(align) = align {
            columns.push(align);
            lines.push(false);
        }
        reader.offset += 1;
    }
    reader.offset += 1;
    if columns.is_empty() {
        return reader.fail(
            DiagnosticCode::MissingArgument,
            "An array needs at least one column.",
        );
    }
    Ok((columns, lines))
}

/// 读取行边界 `row` 上的横线，重复的只记一次。
fn horizontal_rules(reader: &mut Reader, rules: &mut Vec<usize>, row: usize) -> Result<()> {
    loop {
        reader.whitespace();
        if !reader.stops(&["\\hline"]) {
            return Ok(());
        }
        reader.command()?;
        if !rules.contains(&row) {
            rules.push(row);
        }
    }
}

/// 换行后的 `[2pt]` 行距，返回它的长度；只看 32 个码元以内。
fn length_option(reader: &Reader) -> Option<usize> {
    let mut text = String::new();
    let mut length = 0;
    while !text.ends_with(']') {
        let c = reader.char_at(reader.offset + length)?;
        length += c.len_utf16();
        if length > 32 {
            return None;
        }
        text.push(c);
    }
    let body = text.strip_prefix('[')?.strip_suffix(']')?;
    let body = body.trim_matches(js::is_space);
    let body = body.strip_prefix('-').unwrap_or(body);
    let number = body.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
    let digits = &body[..body.len() - number.len()];
    let valid_number =
        digits.bytes().any(|byte| byte.is_ascii_digit()) && digits.matches('.').count() <= 1;
    let unit = number.trim_start_matches(js::is_space);
    (valid_number && LENGTH_UNITS.contains(&unit)).then_some(length)
}

impl Parser {
    /// 读取各行各格，停在结束记号前；给出 `rules` 时也读取横线。
    fn cells(
        &mut self,
        closing: &str,
        mut rules: Option<&mut Vec<usize>>,
    ) -> Result<Vec<Vec<Sequence>>> {
        let mut rows = Vec::new();
        let mut row = Vec::new();
        if let Some(rules) = rules.as_deref_mut() {
            horizontal_rules(&mut self.reader, rules, 0)?;
        }
        loop {
            row.push(Sequence {
                boundary: Some(Boundary::Cell),
                ..self.sequence(&["&", "\\\\", closing])?
            });
            if row.len() > MAX_ENVIRONMENT_COLUMNS || rows.len() >= MAX_ENVIRONMENT_ROWS {
                return self.reader.fail(
                    DiagnosticCode::LimitExceeded,
                    format!(
                        "Environment exceeds {MAX_ENVIRONMENT_ROWS} rows or \
                         {MAX_ENVIRONMENT_COLUMNS} columns."
                    ),
                );
            }
            if self.reader.eat('&') {
                continue;
            }
            rows.push(std::mem::take(&mut row));
            if !self.reader.stops(&["\\\\"]) {
                break;
            }
            self.reader.offset += 2;
            self.reader.offset += length_option(&self.reader).unwrap_or(0);
            if let Some(rules) = rules.as_deref_mut() {
                horizontal_rules(&mut self.reader, rules, rows.len())?;
            }
            self.reader.whitespace();
            // 环境结束前的最后一个换行不产生空行。
            if self.reader.stops(&[closing]) {
                break;
            }
        }
        if !self.reader.stops(&[closing]) {
            return self.reader.unexpected("Missing environment end.");
        }
        Ok(rows)
    }

    fn environment_name(&mut self) -> String {
        let mut name = self.reader.letters(self.reader.offset, 32);
        if !name.is_empty()
            && name.len() < 32
            && self.reader.char_at(self.reader.offset + name.len()) == Some('*')
        {
            name.push('*');
        }
        name
    }

    pub(super) fn parse_matrix(&mut self, start: usize) -> Result<Expression> {
        self.reader.expect("{")?;
        let name = self.environment_name();
        let Some((environment, preset)) =
            lookup(ENVIRONMENTS, &name).filter(|_| name != "substack")
        else {
            return self.reader.fail(
                DiagnosticCode::UnsupportedCommand,
                "Unsupported math environment.",
            );
        };
        self.reader.offset += name.len();
        self.reader.expect("}")?;
        let mut rules = Vec::new();
        let mut array = None;
        let rows = if environment == "array" {
            array = Some(array_columns(&mut self.reader)?);
            self.cells("\\end", Some(&mut rules))?
        } else {
            self.cells("\\end", None)?
        };
        self.reader.command()?;
        self.reader.expect(&format!("{{{name}}}"))?;
        let widest = rows.iter().map(Vec::len).max().unwrap_or(0);
        let limit = array
            .as_ref()
            .map_or(preset.max_columns, |(columns, _)| Some(columns.len()));
        if limit.is_some_and(|limit| widest > limit) {
            return self
                .reader
                .unexpected(format!("Too many columns in {name}."));
        }
        if preset.max_rows.is_some_and(|limit| rows.len() > limit) {
            return self.reader.unexpected(format!("Too many rows in {name}."));
        }
        let (columns, column_lines) = array.unzip();
        Ok(Expression::Matrix(Matrix {
            environment,
            rows,
            columns,
            column_lines,
            row_lines: rules,
            source: self.reader.range_from(start),
        }))
    }

    pub(super) fn parse_substack(&mut self, start: usize) -> Result<Expression> {
        self.reader.expect("{")?;
        let rows = self.cells("}", None)?;
        self.reader.expect("}")?;
        if rows.iter().any(|row| row.len() > 1) {
            return self.reader.unexpected("A substack has one column.");
        }
        Ok(Expression::Matrix(Matrix {
            environment: "substack",
            rows,
            columns: None,
            column_lines: None,
            row_lines: Vec::new(),
            source: self.reader.range_from(start),
        }))
    }
}
