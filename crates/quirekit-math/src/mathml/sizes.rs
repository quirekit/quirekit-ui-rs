//! Word 的分式字号，对应 `mathml/sizes.ts`。

use super::Element;

/// 除第一个以外的子元素小一号。
fn is_scripted(tag: &str) -> bool {
    matches!(tag, "msub" | "msup" | "msubsup" | "mmultiscripts")
}

/// 外层元素传给子元素的状态。
#[derive(Clone, Copy, Default)]
struct Outer {
    tag: &'static str,
    /// 在分式或上下标里面。
    nested: bool,
    /// 外面的上下标层数，分式不增加层数。
    level: u32,
    /// 外面刚加了显示样式。
    wrapped: bool,
}

/// 按 Word 的规则决定分式的字号：行内公式里只有最外层的普通分式把分子、分母缩小一号，
/// 其余分式与周围文字同大。上下标里的分式还要写明字号级别。
pub(crate) fn apply_word_fraction_sizes(math: Element) -> Element {
    let inline = math.attribute("display") != Some("block");
    resize(math, Outer::default(), 0, inline)
}

fn resize(mut element: Element, outer: Outer, index: usize, inline: bool) -> Element {
    let script = is_scripted(outer.tag) && index > 0;
    let nested = outer.nested || outer.tag == "mfrac" || script;
    let level = outer.level + u32::from(script);
    let wrapped = element.tag == "mfrac"
        && (nested || inline && element.attribute("bevelled") == Some("true"));
    let leveled = outer.wrapped && level > 0;
    let state = Outer {
        tag: element.tag,
        nested,
        level,
        wrapped,
    };
    element.children = std::mem::take(&mut element.children)
        .into_iter()
        .enumerate()
        .map(|(index, child)| resize(child, state, index, inline))
        .collect();
    if wrapped {
        element = Element::new("mstyle", vec![element]).with("displaystyle", "true");
    }
    if leveled {
        element = Element::new("mstyle", vec![element]).with("scriptlevel", level.to_string());
    }
    element
}
