//! `\text{…}` 里的文字，对应 `structures/styles.ts` 的文字部分。文字有自己的读法：
//! 花括号只分组，`$` 切回公式。

use crate::{
    js,
    latex::{
        model::{Boundary, DiagnosticCode, Sequence, Text, TextPart, TextRun},
        parser::Parser,
        reader::{Result, failure},
        styles::lookup,
    },
};

const TEXT_COMMANDS: &[(&str, &str)] = &[
    ("textbackslash", "\\"),
    ("textasciitilde", "~"),
    ("textasciicircum", "^"),
    ("textendash", "–"),
    ("textemdash", "—"),
    ("quad", "\u{2003}"),
    ("qquad", "\u{2003}\u{2003}"),
    ("ldots", "…"),
    ("dots", "…"),
    ("S", "§"),
    ("P", "¶"),
    ("copyright", "©"),
];

/// 已读出的片段，与正在积累的一段文字。
#[derive(Default)]
struct Scan {
    parts: Vec<TextPart>,
    from: usize,
    value: String,
}

impl Scan {
    fn push(&mut self, text: &str) {
        // 连续的空格只留一个。
        if text != " " || !self.value.ends_with(' ') {
            self.value.push_str(text);
        }
    }

    fn flush(&mut self, source: crate::latex::model::SourceRange) {
        if !self.value.is_empty() {
            let value = std::mem::take(&mut self.value);
            self.parts.push(TextPart::Run(TextRun { value, source }));
        }
    }
}

impl Parser {
    pub(super) fn parse_text(&mut self, name: &'static str, start: usize) -> Result<Text> {
        self.reader.whitespace();
        let mut scan = Scan {
            from: self.reader.offset,
            ..Scan::default()
        };
        if self.reader.eat('{') {
            scan.from = self.reader.offset;
            self.text_group(&mut scan)?;
        } else {
            match self.reader.peek() {
                None | Some('\\' | '{' | '}' | '$' | '^' | '_' | '&' | '#') => {
                    return self.reader.fail(
                        DiagnosticCode::MissingArgument,
                        "Text requires an argument.",
                    );
                }
                Some(c) => scan.value.push(c),
            }
            self.reader.bump();
            scan.flush(self.reader.range_from(scan.from));
        }
        Ok(Text {
            name,
            parts: scan.parts,
            source: self.reader.range_from(start),
        })
    }

    fn text_group(&mut self, scan: &mut Scan) -> Result<()> {
        let mut depth = 1;
        while depth > 0 {
            match self.reader.peek() {
                None => return self.reader.unexpected("Unclosed text argument."),
                Some('}') => {
                    depth -= 1;
                    if depth == 0 {
                        scan.flush(self.reader.range_from(scan.from));
                    }
                    self.reader.offset += 1;
                }
                Some('{') => {
                    depth += 1;
                    if depth > 64 {
                        return self.reader.fail(
                            DiagnosticCode::LimitExceeded,
                            "Text nesting exceeds 64 levels.",
                        );
                    }
                    self.reader.offset += 1;
                }
                Some('$') => {
                    scan.flush(self.reader.range_from(scan.from));
                    self.reader.offset += 1;
                    scan.parts.push(TextPart::Formula(Sequence {
                        boundary: Some(Boundary::Dollar),
                        ..self.sequence(&["$"])?
                    }));
                    self.reader.expect("$")?;
                    scan.from = self.reader.offset;
                }
                Some('\\') => self.text_escape(scan)?,
                Some('%') => self.reader.skip_comment(),
                Some('^' | '_' | '&' | '#') => {
                    return self.reader.unexpected("Character is not allowed in text.");
                }
                Some(c) => {
                    if c < ' ' && !js::is_space(c) {
                        return self.reader.unexpected("Invalid Unicode scalar.");
                    }
                    self.reader.bump();
                    match c {
                        '~' => scan.push("\u{A0}"),
                        c if js::is_space(c) => scan.push(" "),
                        c => scan.value.push(c),
                    }
                }
            }
        }
        Ok(())
    }

    fn text_escape(&mut self, scan: &mut Scan) -> Result<()> {
        let start = self.reader.offset;
        if let Some(next) = self
            .reader
            .char_at(start + 1)
            .filter(|next| "{}%&#$_ ".contains(*next))
        {
            self.reader.offset += 2;
            scan.push(next.encode_utf8(&mut [0; 4]));
            return Ok(());
        }
        let word = self.reader.letters(start + 1, 32);
        let Some((_, text)) = lookup(TEXT_COMMANDS, &word) else {
            return failure(
                DiagnosticCode::UnsupportedCommand,
                "Unsupported command in text.",
                start,
            );
        };
        self.reader.offset += word.len() + 1;
        scan.push(text);
        Ok(())
    }
}
