//! 把元素树写成 XML，对应 `xml/serialize.ts`。

use super::{OmmlElement, OmmlNode};

const NAMESPACES: &str = concat!(
    " xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\"",
    " xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\""
);

/// 写成 XML；`namespaces` 时在根元素上声明 `m` 与 `w`，得到可以独立解析的片段。
pub fn serialize_omml(element: &OmmlElement, namespaces: bool) -> String {
    let mut out = String::new();
    write_element(&mut out, element, if namespaces { NAMESPACES } else { "" });
    out
}

fn write_element(out: &mut String, element: &OmmlElement, declarations: &str) {
    out.push('<');
    out.push_str(&element.tag);
    out.push_str(declarations);
    for (name, value) in element.attributes.iter().flatten() {
        out.push(' ');
        out.push_str(name.strip_prefix("@_").unwrap_or(name));
        out.push_str("=\"");
        escape(out, value);
        out.push('"');
    }
    if element.children.is_empty() {
        out.push_str("/>");
        return;
    }
    out.push('>');
    for child in &element.children {
        match child {
            OmmlNode::Text(text) => escape(out, text),
            OmmlNode::Element(child) => write_element(out, child, ""),
        }
    }
    out.push_str("</");
    out.push_str(&element.tag);
    out.push('>');
}

fn escape(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
}
