//! 序列、参数与单个成分的解析，对应 `latex/parser.ts`。各种命令的解析在 `structures`。

use super::{
    commands::INFIX_FRACTIONS,
    model::{Accent, Boundary, DiagnosticCode, Expression, Fraction, Scripts, Sequence, Space},
    model::{SourceRange, Symbol},
    reader::{Reader, Result},
};

pub struct Parser {
    pub reader: Reader,
}

/// 正在读取的中缀分式：命令、分子、分母开始的位置。
type Infix = (&'static str, Sequence, usize);

impl Parser {
    pub fn new(source: Vec<u16>) -> Self {
        Self {
            reader: Reader::new(source),
        }
    }

    /// 读到源码末尾或某个终止记号为止，终止记号留给调用方。
    pub fn sequence(&mut self, stops: &[&str]) -> Result<Sequence> {
        let start = self.reader.offset;
        self.reader.enter()?;
        let mut children = Vec::new();
        let mut infix: Option<Infix> = None;
        loop {
            self.reader.whitespace();
            if self.reader.at_end() || self.reader.stops(stops) {
                break;
            }
            let Some(command) = self.infix_command() else {
                let atom = self.atom()?;
                children.push(self.scripted(atom)?);
                continue;
            };
            if infix.is_some() {
                return self
                    .reader
                    .unexpected("Ambiguous fraction; group each infix fraction separately.");
            }
            let numerator = Sequence {
                children: std::mem::take(&mut children),
                source: self.reader.range_from(start),
                boundary: None,
            };
            self.reader.command()?;
            infix = Some((command, numerator, self.reader.offset));
        }
        self.reader.depth -= 1;
        let source = self.reader.range_from(start);
        if let Some((command, numerator, from)) = infix {
            let denominator = Sequence {
                children,
                source: self.reader.range_from(from),
                boundary: None,
            };
            children = vec![Expression::Fraction(Fraction {
                command,
                numerator,
                denominator,
                source,
            })];
        }
        Ok(Sequence {
            children,
            source,
            boundary: None,
        })
    }

    fn infix_command(&self) -> Option<&'static str> {
        if self.reader.peek() != Some('\\') {
            return None;
        }
        let name = self.reader.letters(self.reader.offset + 1, 8);
        INFIX_FRACTIONS
            .iter()
            .copied()
            .find(|command| *command == name)
    }

    /// 命令的参数：`{…}` 或紧接着的一个成分；`braced` 时必须带花括号。
    pub fn argument(&mut self, braced: bool) -> Result<Sequence> {
        self.reader.whitespace();
        let start = self.reader.offset;
        if self.reader.eat('{') {
            return self.group("}");
        }
        if braced || self.reader.at_end() {
            return self.reader.fail(
                DiagnosticCode::MissingArgument,
                "A grouped formula argument is required.",
            );
        }
        self.reader.enter()?;
        let atom = self.atom()?;
        self.reader.depth -= 1;
        Ok(Sequence {
            children: vec![atom],
            source: self.reader.range_from(start),
            boundary: None,
        })
    }

    /// `[…]` 可选参数。
    pub fn optional(&mut self) -> Result<Option<Sequence>> {
        self.reader.whitespace();
        if !self.reader.eat('[') {
            return Ok(None);
        }
        self.group("]").map(Some)
    }

    /// 一个不带上下标的成分。
    pub fn atom(&mut self) -> Result<Expression> {
        let start = self.reader.offset;
        match self.reader.peek() {
            Some('{') => {
                self.reader.offset += 1;
                Ok(Expression::Sequence(self.group("}")?))
            }
            Some('~') => {
                self.reader.offset += 1;
                Ok(Expression::Space(Space {
                    width: 1.0 / 3.0,
                    source: self.reader.range_from(start),
                }))
            }
            Some('\\') => {
                let command = self.reader.command()?;
                self.parse_command(&command, start)
            }
            None | Some('^' | '_' | '}' | '&' | '#' | '$') => {
                self.reader.unexpected("Unsupported or misplaced syntax.")
            }
            Some(c) if c < ' ' => self.reader.unexpected("Invalid Unicode scalar."),
            Some(c) => {
                self.reader.bump();
                Ok(self.symbol(c, start))
            }
        }
    }

    pub fn symbol(&self, value: impl Into<String>, start: usize) -> Expression {
        Expression::Symbol(Symbol {
            value: value.into(),
            source: self.reader.range_from(start),
        })
    }

    fn group(&mut self, closing: &str) -> Result<Sequence> {
        let content = self.sequence(&[closing])?;
        self.reader.expect(closing)?;
        Ok(Sequence {
            source: SourceRange {
                start: content.source.start,
                end: self.reader.offset,
            },
            boundary: Some(if closing == "}" {
                Boundary::Brace
            } else {
                Boundary::Bracket
            }),
            ..content
        })
    }

    fn scripted(&mut self, base: Expression) -> Result<Expression> {
        self.reader.whitespace();
        // 大括号的标注已经占用了那一侧的上下标。
        if let Expression::Accent(Accent {
            name,
            annotation: Some(_),
            ..
        }) = &base
            && matches!(
                (*name, self.reader.peek()),
                ("overbrace", Some('^')) | ("underbrace", Some('_'))
            )
        {
            return self.reader.fail(
                DiagnosticCode::DuplicateScript,
                "Repeated brace annotation.",
            );
        }
        let (subscript, superscript) = self.parse_scripts()?;
        if subscript.is_none() && superscript.is_none() {
            return Ok(base);
        }
        let source = self.reader.range_from(base.source().start);
        Ok(Expression::Scripts(Scripts {
            base: Box::new(base),
            subscript,
            superscript,
            source,
        }))
    }
}
