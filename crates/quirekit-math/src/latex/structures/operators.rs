//! 大型运算符与函数名，对应 `structures/operators.ts`。

use crate::latex::{
    commands::{FUNCTIONS, OPERATORS, Placement},
    model::{Expression, Function, Operator, Sequence},
    parser::Parser,
    reader::Result,
};

impl Parser {
    /// 名称不是运算符也不是函数时返回 `None`。
    pub(super) fn parse_operator(
        &mut self,
        name: &str,
        start: usize,
    ) -> Result<Option<Expression>> {
        if let Some((name, _, placement)) = OPERATORS.iter().copied().find(|item| item.0 == name) {
            self.reader.whitespace();
            let placement = if !self.reader.stops(&["\\limits", "\\nolimits"]) {
                placement
            } else if self.reader.command()? == "limits" {
                Placement::AboveBelow
            } else {
                Placement::Side
            };
            let (lower, upper) = self.parse_scripts()?;
            return Ok(Some(Expression::Operator(Operator {
                name,
                placement,
                lower,
                upper,
                body: self.bound_group()?,
                source: self.reader.range_from(start),
            })));
        }
        let Some(name) = FUNCTIONS.iter().copied().find(|item| *item == name) else {
            return Ok(None);
        };
        let (subscript, superscript) = self.parse_scripts()?;
        Ok(Some(Expression::Function(Function {
            name,
            subscript,
            superscript,
            argument: self.bound_group()?,
            source: self.reader.range_from(start),
        })))
    }

    /// 紧跟的 `{…}` 是作用对象；它自己带上下标时不算，留作下一个成分。
    fn bound_group(&mut self) -> Result<Option<Sequence>> {
        self.reader.whitespace();
        if self.reader.peek() != Some('{') {
            return Ok(None);
        }
        let Some(end) = self.reader.group_end(self.reader.offset) else {
            return Ok(None);
        };
        if matches!(self.reader.peek_after(end), Some('^' | '_')) {
            return Ok(None);
        }
        self.argument(true).map(Some)
    }
}
