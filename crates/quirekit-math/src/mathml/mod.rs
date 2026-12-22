//! 把公式写成 Presentation MathML，供排版使用：LaTeX 语法树对应 `packages/math` 的
//! `output`，OMML 对应 `packages/math-omml` 的 `mathml`。

mod latex;
mod omml;
mod sizes;

use std::fmt::Write;

pub(crate) use latex::{BOUNDARY, CHILD, PLACEHOLDER, SLOT};
pub(crate) use sizes::apply_word_fraction_sizes;

use crate::{OmmlElement, latex::model::Document};

/// 一个 MathML 元素。记号元素（`mi`、`mn`、`mo`、`mtext`）只有文字，其余只有子元素。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Element {
    pub tag: &'static str,
    pub attributes: Vec<(&'static str, String)>,
    pub children: Vec<Element>,
    pub text: String,
}

impl Element {
    fn new(tag: &'static str, children: Vec<Element>) -> Self {
        Self {
            tag,
            children,
            ..Self::default()
        }
    }

    fn token(tag: &'static str, text: impl Into<String>) -> Self {
        Self {
            tag,
            text: text.into(),
            ..Self::default()
        }
    }

    fn row(children: Vec<Element>) -> Self {
        Self::new("mrow", children)
    }

    fn space(width: f64) -> Self {
        let width = (width * 1e4).round() / 1e4;
        Self::new("mspace", Vec::new()).with("width", format!("{width}em"))
    }

    fn with(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.attributes.push((name, value.into()));
        self
    }

    pub(crate) fn attribute(&self, name: &str) -> Option<&str> {
        let (_, value) = self.attributes.iter().find(|(key, _)| *key == name)?;
        Some(value)
    }

    /// 写成标记文本。
    pub fn to_markup(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    fn write(&self, out: &mut String) {
        let _ = write!(out, "<{}", self.tag);
        for (name, value) in &self.attributes {
            let _ = write!(out, " {name}=\"{}\"", escape(value));
        }
        if matches!(self.tag, "mspace" | "mprescripts") {
            out.push_str("/>");
            return;
        }
        out.push('>');
        out.push_str(&escape(&self.text));
        for child in &self.children {
            child.write(out);
        }
        let _ = write!(out, "</{}>", self.tag);
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn math(children: Vec<Element>, display: bool) -> Element {
    let display = if display { "block" } else { "inline" };
    apply_word_fraction_sizes(Element::new("math", children).with("display", display))
}

/// LaTeX 公式的 MathML，分式字号按 Word 的规则；`display` 为独立成行的公式。
pub fn latex_to_mathml(document: &Document, display: bool) -> Element {
    math(vec![latex::sequence(&document.root.children)], display)
}

/// 行内公式的 MathML，分式不按 Word 的规则缩放，与网页版模板的图样相同。
pub fn plain_mathml(document: &Document) -> Element {
    let root = latex::sequence(&document.root.children);
    Element::new("math", vec![root]).with("display", "inline")
}

/// 可编辑的 MathML，对应 `output/editable-mathml.ts`：每个槽位、成分与光标位置都有标记，
/// 空槽位写成“□”。分式不按 Word 的规则缩放，与网页版的编辑区相同。
pub fn editable_mathml(document: &Document) -> Element {
    let root = latex::slot("root", &document.root.children);
    Element::new("math", vec![root]).with("display", "block")
}

/// Word 公式的 MathML；不认识的结构写成“□”。
pub fn omml_to_mathml(element: &OmmlElement, display: bool) -> Element {
    math(omml::formula(element), display)
}
