//! LaTeX 公式的解析，文法名为 `quirekit-latex-v1`，对应 `packages/math/src/latex`。

pub mod commands;
pub mod model;
mod parser;
mod reader;
mod structures;
pub mod styles;
pub mod symbols;

use model::{Diagnostic, DiagnosticCode, Document};

/// 源码的最大长度，以 UTF-16 码元计。
pub(crate) const MAX_SOURCE: usize = 16384;

/// 解析一个公式；只要有一处不支持或写错就整体失败，诊断指出位置。
pub fn parse_math_latex(latex: &str) -> Result<Document, Diagnostic> {
    let source: Vec<u16> = latex.encode_utf16().collect();
    if source.len() > MAX_SOURCE {
        return Err(Diagnostic {
            code: DiagnosticCode::LimitExceeded,
            offset: MAX_SOURCE,
            message: format!("Formula source exceeds {MAX_SOURCE} UTF-16 units."),
        });
    }
    Ok(Document {
        grammar: "quirekit-latex-v1",
        latex: latex.to_owned(),
        root: parser::Parser::new(source).sequence(&[])?,
    })
}
