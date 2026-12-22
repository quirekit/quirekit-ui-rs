//! 空白、单个括号、字号开关、编号标签与符号，对应 `structures/tokens.ts`。

use crate::latex::{
    model::{
        Delimiter, DelimiterSize, DiagnosticCode, Expression, Marker, Space, Switch, TextPart,
    },
    parser::Parser,
    reader::{Result, failure},
    styles::{SPACES, SWITCHES, delimiter_size, lookup},
    symbols::{math_symbol, negated_symbol},
};

impl Parser {
    fn parse_marker(&mut self, command: &'static str, start: usize) -> Result<Expression> {
        let text = self.parse_text("text", self.reader.offset)?;
        let mut value = String::new();
        for part in text.parts {
            let TextPart::Run(run) = part else {
                return self.reader.fail(
                    DiagnosticCode::UnsupportedCommand,
                    "Formulas inside a tag or label are not supported.",
                );
            };
            value.push_str(&run.value);
        }
        Ok(Expression::Marker(Marker {
            command,
            text: Some(value),
            source: self.reader.range_from(start),
        }))
    }

    fn parse_delimiter(&mut self, size: DelimiterSize, start: usize) -> Result<Expression> {
        Ok(Expression::Delimiter(Delimiter {
            value: self.read_delimiter()?,
            size,
            source: self.reader.range_from(start),
        }))
    }

    fn parse_negation(&mut self, start: usize) -> Result<Expression> {
        self.reader.whitespace();
        let Expression::Symbol(symbol) = self.atom()? else {
            return failure(
                DiagnosticCode::UnexpectedToken,
                "\\not must precede a relation symbol.",
                start,
            );
        };
        Ok(match negated_symbol(&symbol.value) {
            Some(value) => self.symbol(value, start),
            // 没有现成字符时叠加组合用的斜线。
            None => self.symbol(format!("{}\u{338}", symbol.value), start),
        })
    }

    pub(super) fn parse_token(&mut self, name: &str, start: usize) -> Result<Expression> {
        if let Some((_, width)) = lookup(SPACES, name) {
            return Ok(Expression::Space(Space {
                width,
                source: self.reader.range_from(start),
            }));
        }
        if let Some(size) = delimiter_size(name) {
            return self.parse_delimiter(DelimiterSize::Fixed(size), start);
        }
        if let Some((_, style)) = lookup(SWITCHES, name) {
            return Ok(Expression::Switch(Switch {
                style,
                source: self.reader.range_from(start),
            }));
        }
        let unlabelled = |command| {
            Ok(Expression::Marker(Marker {
                command,
                text: None,
                source: self.reader.range_from(start),
            }))
        };
        match name {
            "middle" if self.reader.fences == 0 => failure(
                DiagnosticCode::UnexpectedToken,
                "\\middle must be inside \\left and \\right.",
                start,
            ),
            "middle" => self.parse_delimiter(DelimiterSize::Middle, start),
            "nonumber" => unlabelled("nonumber"),
            "notag" => unlabelled("notag"),
            "label" => self.parse_marker("label", start),
            "tag" if self.reader.eat('*') => self.parse_marker("tag*", start),
            "tag" => self.parse_marker("tag", start),
            "not" => self.parse_negation(start),
            _ => match math_symbol(name) {
                Some(value) => Ok(self.symbol(value, start)),
                None => failure(
                    DiagnosticCode::UnsupportedCommand,
                    format!("Unsupported command: {name}."),
                    start,
                ),
            },
        }
    }
}
