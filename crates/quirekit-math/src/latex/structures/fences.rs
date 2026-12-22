//! 成对伸缩的括号，对应 `structures/fences.ts`。

use crate::latex::{
    model::{Boundary, DiagnosticCode, Expression, Fence, Sequence},
    parser::Parser,
    reader::{Result, failure},
    styles::lookup,
};

const DELIMITERS: &[(&str, &str)] = &[
    ("(", "("),
    (")", ")"),
    ("[", "["),
    ("]", "]"),
    ("|", "|"),
    ("/", "/"),
    (".", ""),
    ("\\{", "{"),
    ("\\}", "}"),
    ("\\|", "‖"),
    ("lbrace", "{"),
    ("rbrace", "}"),
    ("lbrack", "["),
    ("rbrack", "]"),
    ("lvert", "|"),
    ("rvert", "|"),
    ("vert", "|"),
    ("Vert", "‖"),
    ("lVert", "‖"),
    ("rVert", "‖"),
    ("backslash", "\\"),
    ("langle", "⟨"),
    ("rangle", "⟩"),
    ("lfloor", "⌊"),
    ("rfloor", "⌋"),
    ("lceil", "⌈"),
    ("rceil", "⌉"),
    ("lgroup", "⟮"),
    ("rgroup", "⟯"),
    ("uparrow", "↑"),
    ("downarrow", "↓"),
    ("updownarrow", "↕"),
    ("Uparrow", "⇑"),
    ("Downarrow", "⇓"),
    ("Updownarrow", "⇕"),
    ("<", "⟨"),
    (">", "⟩"),
];

impl Parser {
    /// 读取一个括号；`.` 表示没有括号，返回空字符串。
    pub(super) fn read_delimiter(&mut self) -> Result<&'static str> {
        self.reader.whitespace();
        let start = self.reader.offset;
        let token = if self.reader.peek() == Some('\\') {
            let name = self.reader.command()?;
            if name.starts_with(|c: char| c.is_ascii_alphabetic()) {
                name
            } else {
                format!("\\{name}")
            }
        } else {
            self.reader.bump().map_or_else(String::new, String::from)
        };
        match lookup(DELIMITERS, &token) {
            Some((_, value)) => Ok(value),
            None => failure(
                DiagnosticCode::UnexpectedToken,
                "Unsupported math delimiter.",
                start,
            ),
        }
    }

    pub(super) fn parse_fence(&mut self, start: usize) -> Result<Expression> {
        let open = self.read_delimiter()?;
        self.reader.fences += 1;
        let content = Sequence {
            boundary: Some(Boundary::Fence),
            ..self.sequence(&["\\right"])?
        };
        self.reader.fences -= 1;
        if !self.reader.stops(&["\\right"]) {
            return self.reader.unexpected("Missing closing math delimiter.");
        }
        self.reader.command()?;
        Ok(Expression::Fence(Fence {
            open,
            close: self.read_delimiter()?,
            content,
            source: self.reader.range_from(start),
        }))
    }
}
