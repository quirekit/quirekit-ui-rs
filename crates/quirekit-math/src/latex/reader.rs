//! 按 UTF-16 码元逐字读取源码，对应 `latex/reader.ts`。

use super::model::{Diagnostic, DiagnosticCode, SourceRange};
use crate::js;

pub type Result<T> = std::result::Result<T, Diagnostic>;

const MAX_DEPTH: usize = 64;

pub struct Reader {
    source: Vec<u16>,
    pub offset: usize,
    pub depth: usize,
    /// 外面有几层 `\left … \right`。
    pub fences: usize,
}

pub fn failure<T>(code: DiagnosticCode, message: impl Into<String>, offset: usize) -> Result<T> {
    Err(Diagnostic {
        code,
        offset,
        message: message.into(),
    })
}

impl Reader {
    pub fn new(source: Vec<u16>) -> Self {
        Self {
            source,
            offset: 0,
            depth: 0,
            fences: 0,
        }
    }

    /// 在当前位置报错。
    pub fn fail<T>(&self, code: DiagnosticCode, message: impl Into<String>) -> Result<T> {
        failure(code, message, self.offset)
    }

    pub fn unexpected<T>(&self, message: impl Into<String>) -> Result<T> {
        self.fail(DiagnosticCode::UnexpectedToken, message)
    }

    pub fn range_from(&self, start: usize) -> SourceRange {
        SourceRange {
            start,
            end: self.offset,
        }
    }

    pub fn at_end(&self) -> bool {
        self.offset >= self.source.len()
    }

    /// 某个位置的字符。来源是合法的字符串，只有停在代理对中间时才读不出字符，以替换字符代表。
    pub fn char_at(&self, offset: usize) -> Option<char> {
        char::decode_utf16(self.source.get(offset..)?.iter().copied())
            .next()
            .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
    }

    pub fn peek(&self) -> Option<char> {
        self.char_at(self.offset)
    }

    /// 读取当前字符并前进。
    pub fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.offset += c.len_utf16();
        Some(c)
    }

    /// 当前是这个字符时前进。
    pub fn eat(&mut self, expected: char) -> bool {
        let found = self.peek() == Some(expected);
        if found {
            self.offset += expected.len_utf16();
        }
        found
    }

    /// 跳到下一行的开头。
    pub fn skip_comment(&mut self) {
        self.offset = self
            .newline_from(self.offset)
            .map_or(self.source.len(), |newline| newline + 1);
    }

    fn newline_from(&self, offset: usize) -> Option<usize> {
        let rest = self.source.get(offset..)?;
        Some(offset + rest.iter().position(|unit| *unit == u16::from(b'\n'))?)
    }

    /// 跳过空白与注释。
    pub fn whitespace(&mut self) {
        while let Some(c) = self.peek() {
            if c == '%' {
                self.skip_comment();
            } else if js::is_space(c) {
                self.offset += 1;
            } else {
                return;
            }
        }
    }

    fn starts_with(&self, token: &str) -> bool {
        let rest = self.source.get(self.offset..).unwrap_or_default();
        rest.len() >= token.len() && token.bytes().zip(rest).all(|(a, b)| u16::from(a) == *b)
    }

    /// 当前位置是不是其中一个记号；以字母结尾的记号后面不能再接字母。
    pub fn stops(&self, tokens: &[&str]) -> bool {
        tokens.iter().any(|token| {
            self.starts_with(token)
                && !(token.ends_with(|c: char| c.is_ascii_alphabetic())
                    && self
                        .char_at(self.offset + token.len())
                        .is_some_and(|c| c.is_ascii_alphabetic()))
        })
    }

    pub fn expect(&mut self, token: &str) -> Result<()> {
        self.whitespace();
        if !self.starts_with(token) {
            return self.unexpected(format!("Expected {token}."));
        }
        self.offset += token.len();
        Ok(())
    }

    /// 从 `offset` 起的 ASCII 字母，最多看 `limit` 个码元。
    pub fn letters(&self, offset: usize, limit: usize) -> String {
        self.source
            .get(offset..)
            .unwrap_or_default()
            .iter()
            .take(limit)
            .map_while(|unit| u8::try_from(*unit).ok().filter(u8::is_ascii_alphabetic))
            .map(char::from)
            .collect()
    }

    /// 读取反斜杠命令，返回不带反斜杠的名称；`\ ` 的名称是空格。
    pub fn command(&mut self) -> Result<String> {
        let start = self.offset;
        self.expect("\\")?;
        let name = self.letters(self.offset, 64);
        if !name.is_empty() {
            self.offset += name.len();
            return Ok(name);
        }
        match self.peek() {
            Some(' ' | '\t') => {
                self.offset += 1;
                Ok(" ".to_owned())
            }
            Some(c) if c != '\\' && !js::is_space(c) => {
                self.offset += 1;
                // 网页版只取一个码元，辅助平面的字符因此只剩半个，不会是任何命令。
                Ok(if c.len_utf16() > 1 {
                    char::REPLACEMENT_CHARACTER.to_string()
                } else {
                    c.to_string()
                })
            }
            _ => failure(
                DiagnosticCode::UnsupportedCommand,
                "Unsupported escaped command.",
                start,
            ),
        }
    }

    /// 从 `open` 处的 `{` 找到配对的 `}`，返回其后的位置。
    pub fn group_end(&self, open: usize) -> Option<usize> {
        let mut depth = 0;
        let mut index = open;
        while let Some(unit) = self.source.get(index) {
            match u8::try_from(*unit) {
                Ok(b'\\') => index += 1,
                Ok(b'%') => index = self.newline_from(index)?,
                Ok(b'{') => depth += 1,
                Ok(b'}') => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(index + 1);
                    }
                }
                _ => {}
            }
            index += 1;
        }
        None
    }

    /// `offset` 之后第一个不是空白与注释的字符。
    pub fn peek_after(&mut self, offset: usize) -> Option<char> {
        let saved = std::mem::replace(&mut self.offset, offset);
        self.whitespace();
        let c = self.peek();
        self.offset = saved;
        c
    }

    /// 进入一层嵌套。
    pub fn enter(&mut self) -> Result<()> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return self.fail(
                DiagnosticCode::LimitExceeded,
                "Formula nesting exceeds 64 levels.",
            );
        }
        Ok(())
    }
}
