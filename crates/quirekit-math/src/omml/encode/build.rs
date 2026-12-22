//! 拼装 OMML 元素的小函数，对应 `xml/build.ts`。

use super::super::{OmmlElement, OmmlNode};

/// 公式文字的样式。
#[derive(Debug, Clone, Copy, Default)]
pub struct RunStyle {
    /// `m:sty`：`p`、`b`、`bi`、`i`。
    pub sty: Option<&'static str>,
    /// `m:scr`：字体族。
    pub scr: Option<&'static str>,
    /// 普通文字，不按公式排版。
    pub normal: bool,
}

pub fn element(tag: &str, children: Vec<OmmlNode>) -> OmmlElement {
    OmmlElement::new(tag, children)
}

/// 只有 `m:val` 的设置项。
pub fn property(tag: &str, value: &str) -> OmmlElement {
    OmmlElement {
        attributes: Some(vec![("@_m:val".to_owned(), value.to_owned())]),
        ..element(tag, Vec::new())
    }
}

/// 设置容器，末尾总带着公式的字符格式。
pub fn properties(
    tag: &str,
    properties: impl IntoIterator<Item = Option<OmmlElement>>,
) -> OmmlElement {
    let control = element("m:ctrlPr", vec![word_run_properties().into()]);
    let children = properties
        .into_iter()
        .flatten()
        .chain([control])
        .map(OmmlNode::Element)
        .collect();
    element(tag, children)
}

/// 一段文字；设置项的顺序由 `CT_RPR` 规定。
pub fn run(text: &str, style: RunStyle) -> OmmlElement {
    let style: Vec<OmmlNode> = [
        style.normal.then(|| element("m:nor", Vec::new())),
        style.scr.map(|value| property("m:scr", value)),
        style.sty.map(|value| property("m:sty", value)),
    ]
    .into_iter()
    .flatten()
    .map(OmmlNode::Element)
    .collect();
    let mut children = Vec::with_capacity(3);
    if !style.is_empty() {
        children.push(element("m:rPr", style).into());
    }
    children.push(word_run_properties().into());
    children.push(element("m:t", vec![OmmlNode::Text(text.to_owned())]).into());
    element("m:r", children)
}

fn word_run_properties() -> OmmlElement {
    const FONT: &str = "Cambria Math";
    let fonts = OmmlElement {
        attributes: Some(vec![
            ("@_w:ascii".to_owned(), FONT.to_owned()),
            ("@_w:hAnsi".to_owned(), FONT.to_owned()),
        ]),
        ..element("w:rFonts", Vec::new())
    };
    element("w:rPr", vec![fonts.into()])
}
