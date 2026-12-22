//! 各种反斜杠命令的解析，对应 `latex/structures`。

mod fences;
mod matrices;
mod operators;
mod text;
mod tokens;

use super::{
    commands::{ACCENTS, ANNOTATION_FIRST_ACCENTS, EXTENSIBLE_ARROWS, FRACTIONS, INFIX_FRACTIONS},
    model::{Accent, DiagnosticCode, Expression, Fraction, Radical, Sequence, Styled},
    parser::Parser,
    reader::{Result, failure},
    styles::{STYLES, TEXTS, lookup},
};

impl Parser {
    /// 解析一个命令，名称已经读出，`start` 是反斜杠的位置。
    pub fn parse_command(&mut self, name: &str, start: usize) -> Result<Expression> {
        if let Some(preset) = FRACTIONS.iter().find(|preset| preset.name == name) {
            return self.parse_fraction(preset.name, start);
        }
        match name {
            "sqrt" => return self.parse_radical(start),
            "left" => return self.parse_fence(start),
            "begin" => return self.parse_matrix(start),
            "substack" => return self.parse_substack(start),
            "right" => {
                return failure(DiagnosticCode::UnexpectedToken, "Unmatched \\right.", start);
            }
            _ => {}
        }
        if let Some(operator) = self.parse_operator(name, start)? {
            return Ok(operator);
        }
        if let Some(preset) = ACCENTS.iter().find(|preset| preset.name == name) {
            return self.parse_accent(preset.name, start);
        }
        if let Some((name, _)) = lookup(STYLES, name) {
            return self.parse_styled(name, start);
        }
        if let Some((name, _)) = lookup(TEXTS, name) {
            return self.parse_text(name, start).map(Expression::Text);
        }
        self.parse_token(name, start)
    }

    fn parse_fraction(&mut self, command: &'static str, start: usize) -> Result<Expression> {
        if INFIX_FRACTIONS.contains(&command) {
            let message = format!("Misplaced \\{command}.");
            return failure(DiagnosticCode::UnexpectedToken, message, start);
        }
        Ok(Expression::Fraction(Fraction {
            command,
            numerator: self.argument(false)?,
            denominator: self.argument(false)?,
            source: self.reader.range_from(start),
        }))
    }

    fn parse_radical(&mut self, start: usize) -> Result<Expression> {
        let degree = self.optional()?;
        Ok(Expression::Radical(Radical {
            radicand: self.argument(false)?,
            degree,
            source: self.reader.range_from(start),
        }))
    }

    fn parse_accent(&mut self, name: &'static str, start: usize) -> Result<Expression> {
        let annotation;
        let content;
        if EXTENSIBLE_ARROWS.contains(&name) {
            annotation = self.optional()?;
            content = self.argument(true)?;
        } else if ANNOTATION_FIRST_ACCENTS.contains(&name) {
            annotation = Some(self.argument(false)?);
            content = self.argument(false)?;
        } else {
            content = self.argument(false)?;
            self.reader.whitespace();
            let annotated = match name {
                "overbrace" => self.reader.eat('^'),
                "underbrace" => self.reader.eat('_'),
                _ => false,
            };
            annotation = annotated.then(|| self.argument(false)).transpose()?;
        }
        Ok(Expression::Accent(Accent {
            name,
            content,
            annotation,
            source: self.reader.range_from(start),
        }))
    }

    fn parse_styled(&mut self, name: &'static str, start: usize) -> Result<Expression> {
        let name = if name == "operatorname" && self.reader.eat('*') {
            "operatorname*"
        } else {
            name
        };
        Ok(Expression::Styled(Styled {
            name,
            content: self.argument(false)?,
            source: self.reader.range_from(start),
        }))
    }

    /// 紧跟的上下标，顺序不限，各最多一个；依次返回下标与上标。
    pub fn parse_scripts(&mut self) -> Result<(Option<Sequence>, Option<Sequence>)> {
        let mut subscript = None;
        let mut superscript = None;
        loop {
            self.reader.whitespace();
            let role = match self.reader.peek() {
                Some('_') => &mut subscript,
                Some('^') => &mut superscript,
                _ => return Ok((subscript, superscript)),
            };
            if role.is_some() {
                return self.reader.fail(
                    DiagnosticCode::DuplicateScript,
                    "Repeated script on the same base.",
                );
            }
            self.reader.offset += 1;
            *role = Some(self.argument(false)?);
        }
    }
}
