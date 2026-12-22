//! 公式：LaTeX 解析（网页版 `packages/math` 的 `latex`、`model`、`shared`），以及 LaTeX 与
//! Word OMML 互转、比较和写 XML（`packages/math-omml`），还有公式排版（`layout`）与
//! 在排好的公式上编辑（`editor`、`visual`、`templates`、`commands`、`geometry`）。
//!
//! 本库不依赖文档模型，排版结果是一组字形与线条，由使用方画出。诊断与源码范围的偏移都以 UTF-16 码元计，与网页版一致。

pub mod commands;
pub mod editor;
pub mod geometry;
mod js;
pub mod latex;
mod layout;
mod mathml;
pub mod omml;
mod script;
pub mod templates;
pub mod visual;

pub use latex::{parse_math_latex, symbols::math_symbol};
pub use layout::{Formula, GlyphId, Rect, Segment, Shape, Unsupported, layout};
pub use mathml::{Element, editable_mathml, latex_to_mathml, omml_to_mathml, plain_mathml};
pub use omml::{
    OmmlElement, OmmlNode, canonical_omml, latex_to_omml, omml_fingerprint, omml_to_latex,
    same_omml, serialize_omml,
};
pub use script::is_math_text_scalar;
