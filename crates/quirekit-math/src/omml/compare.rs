//! 公式的等价比较与指纹，对应 `compare.ts`：去掉字符格式、默认值与文字切分方式的差别后，
//! 以 JSON 文本比较。指纹写进文档，算法不能变。

use super::{
    OmmlElement, OmmlNode,
    defaults::{Siblings, is_default_property, property_value},
};
use crate::js;

/// 规范化后的 JSON 文本；整个元素都被略去时为空。
pub fn canonical_omml(element: &OmmlElement) -> String {
    normalize(element).map_or_else(String::new, |element| element.to_json())
}

pub fn same_omml(left: &OmmlElement, right: &OmmlElement) -> bool {
    canonical_omml(left) == canonical_omml(right)
}

/// 规范化文本的 64 位 FNV-1a 散列，写成 16 位十六进制。Word 保存时给独占一段的公式
/// 套上的 `m:oMathPara` 不计入。
pub fn omml_fingerprint(element: &OmmlElement) -> String {
    let content = if element.tag == "m:oMathPara" {
        element
            .elements()
            .filter(|child| child.tag == "m:oMath")
            .map(canonical_omml)
            .collect()
    } else {
        canonical_omml(element)
    };
    let hash = content
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)
        });
    format!("{hash:016x}")
}

/// 与公式内容无关的元素。
fn is_routine(tag: &str) -> bool {
    matches!(tag, "w:rPr" | "m:ctrlPr")
}

fn normalize(element: &OmmlElement) -> Option<OmmlElement> {
    let tag = element.tag.as_str();
    if is_routine(tag) {
        return None;
    }
    let is_container = tag.starts_with("m:") && tag.ends_with("Pr");
    let children = if is_container {
        normalize_properties(element)
    } else {
        let is_text = matches!(tag, "m:t" | "w:t");
        element
            .children
            .iter()
            .filter_map(|child| normalize_node(child, is_text))
            .collect()
    };
    let mut children = merge_runs(children);
    if is_container && children.is_empty() {
        return None;
    }
    if tag == "m:eqArr" {
        children = strip_single_alignment_max_dist(children);
    }
    if tag == "m:r" && !is_normal_text(&children) {
        unify_minus(&mut children);
    }
    let mut attributes: Vec<_> = element
        .attributes
        .iter()
        .flatten()
        .filter(|(key, _)| key != "@_xml:space" && !key.starts_with("@_xmlns"))
        .cloned()
        .collect();
    attributes.sort_by(|(a, _), (b, _)| js::locale_compare(a, b));
    Some(OmmlElement {
        tag: element.tag.clone(),
        children,
        attributes: (!attributes.is_empty()).then_some(attributes),
    })
}

/// 文字元素以外的空白只是 XML 的缩进。
fn normalize_node(node: &OmmlNode, in_text: bool) -> Option<OmmlNode> {
    match node {
        OmmlNode::Text(text) if !in_text && text.chars().all(js::is_space) => None,
        OmmlNode::Text(_) => Some(node.clone()),
        OmmlNode::Element(element) => normalize(element).map(OmmlNode::Element),
    }
}

fn normalize_properties(container: &OmmlElement) -> Vec<OmmlNode> {
    let properties = || container.children.iter().filter_map(OmmlNode::as_element);
    let siblings: Siblings<'_> = properties()
        .map(|property| (property.tag.as_str(), property_value(property)))
        .collect();
    properties()
        .filter_map(|property| {
            let tag = property.tag.as_str();
            if is_routine(tag) {
                return None;
            }
            // `m:mcs` 之类的设置项带的是结构，不是值。
            if !property.children.is_empty() {
                return normalize(property);
            }
            let (_, value) = *siblings.iter().rev().find(|(name, _)| *name == tag)?;
            if is_default_property(&container.tag, tag, value, &siblings) {
                return None;
            }
            Some(OmmlElement {
                tag: property.tag.clone(),
                children: Vec::new(),
                attributes: value.map(|value| vec![("@_m:val".to_owned(), value.to_owned())]),
            })
        })
        .map(OmmlNode::Element)
        .collect()
}

fn as_tag<'a>(node: &'a OmmlNode, tag: &str) -> Option<&'a OmmlElement> {
    node.as_element().filter(|element| element.tag == tag)
}

/// 合并格式相同的相邻文字；合并后只留下格式与公式文字。
fn merge_runs(children: Vec<OmmlNode>) -> Vec<OmmlNode> {
    let mut merged: Vec<OmmlNode> = Vec::with_capacity(children.len());
    for child in children {
        if let (Some(previous), Some(run)) = (
            merged.last().and_then(|node| as_tag(node, "m:r")),
            as_tag(&child, "m:r"),
        ) && run_properties(previous).eq(run_properties(run))
        {
            let text = run_text(previous) + &run_text(run);
            let mut content: Vec<OmmlNode> =
                run_properties(previous).cloned().map(Into::into).collect();
            content.push(OmmlElement::new("m:t", vec![OmmlNode::Text(text)]).into());
            merged.pop();
            merged.push(OmmlElement::new("m:r", content).into());
        } else {
            merged.push(child);
        }
    }
    merged
}

fn run_properties(run: &OmmlElement) -> impl Iterator<Item = &OmmlElement> {
    run.elements().filter(|element| element.tag == "m:rPr")
}

fn run_text(run: &OmmlElement) -> String {
    run.elements()
        .filter(|element| element.tag == "m:t")
        .map(OmmlElement::text)
        .collect()
}

fn is_normal_text(run: &[OmmlNode]) -> bool {
    run.iter()
        .find_map(|node| as_tag(node, "m:rPr"))
        .is_some_and(|properties| properties.child("m:nor").is_some())
}

/// 公式文字里的减号，Word 写连字符，也有软件写减号本身。
fn unify_minus(run: &mut [OmmlNode]) {
    for node in run {
        let OmmlNode::Element(element) = node else {
            continue;
        };
        if element.tag != "m:t" {
            continue;
        }
        for child in &mut element.children {
            let text = match child {
                OmmlNode::Text(text) => text.replace('\u{2212}', "-"),
                OmmlNode::Element(_) => String::new(),
            };
            *child = OmmlNode::Text(text);
        }
    }
}

/// 一行里对齐记号的个数。
fn row_alignments(row: &OmmlElement) -> usize {
    row.elements()
        .filter(|item| item.tag == "m:r" && !is_normal_text(&item.children))
        .map(|run| run_text(run).matches('&').count())
        .sum()
}

/// 只有一列对齐时，分布对齐开不开都一样。
fn strip_single_alignment_max_dist(children: Vec<OmmlNode>) -> Vec<OmmlNode> {
    let alignments = children
        .iter()
        .filter_map(|node| as_tag(node, "m:e"))
        .map(row_alignments)
        .max();
    if alignments != Some(1) {
        return children;
    }
    children
        .into_iter()
        .filter_map(|node| {
            let Some(properties) = as_tag(&node, "m:eqArrPr") else {
                return Some(node);
            };
            let kept: Vec<OmmlNode> = properties
                .children
                .iter()
                .filter(|property| as_tag(property, "m:maxDist").is_none())
                .cloned()
                .collect();
            (!kept.is_empty()).then(|| OmmlElement::new("m:eqArrPr", kept).into())
        })
        .collect()
}
