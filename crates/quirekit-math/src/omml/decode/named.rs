//! 大型运算符、括号与函数，对应 `decode/named.ts`。

use super::{
    Result,
    arrays::decode_matrix,
    group,
    properties::properties,
    slot,
    tables::{delimiter_spelling, fenced_matrix, is_side_operator, limit_operator, nary_command},
    unsupported,
};
use crate::{latex::commands::FUNCTIONS, omml::OmmlElement};

pub fn decode_nary(node: &OmmlElement) -> Result<String> {
    let allowed = ["m:chr", "m:limLoc", "m:grow", "m:subHide", "m:supHide"];
    let values = properties(node, "m:naryPr", &allowed, "大型运算符")?;
    if values.is_on("m:grow") {
        return unsupported("不支持随内容伸缩的大型运算符");
    }
    let character = values.get("m:chr").unwrap_or("∫");
    let Some(command) = nary_command(character) else {
        return unsupported(format!("不支持的大型运算符“{character}”"));
    };
    let default_location = if is_side_operator(command) {
        "subSup"
    } else {
        "undOvr"
    };
    let placement = match values.get("m:limLoc") {
        None => "",
        Some(location) if location == default_location => "",
        Some("subSup") => "\\nolimits",
        Some(_) => "\\limits",
    };
    let mut latex = format!("\\{command}{placement}");
    for (tag, hide, mark) in [("m:sub", "m:subHide", '_'), ("m:sup", "m:supHide", '^')] {
        if !values.is_on(hide) {
            latex.push(mark);
            latex.push_str(&group(node.child(tag))?);
        }
    }
    latex.push_str(&group(node.child("m:e"))?);
    Ok(latex)
}

pub fn decode_delimiter(node: &OmmlElement) -> Result<String> {
    let allowed = ["m:begChr", "m:endChr", "m:sepChr", "m:grow", "m:shp"];
    let values = properties(node, "m:dPr", &allowed, "括号")?;
    if values.get("m:grow") == Some("0") {
        return unsupported("不支持固定大小的括号");
    }
    if values.get("m:shp").unwrap_or("centered") != "centered" {
        return unsupported("不支持与内容等高的括号形状");
    }
    let open = values.get("m:begChr").unwrap_or("(");
    let close = values.get("m:endChr").unwrap_or(")");
    let separator = values.get("m:sepChr").unwrap_or("|");
    let slots: Vec<_> = node.elements().filter(|item| item.tag != "m:dPr").collect();
    if let [content] = slots.as_slice()
        && let Some(only) = only_element(content)
    {
        if open == "("
            && close == ")"
            && only.tag == "m:f"
            && properties(only, "m:fPr", &["m:type"], "分数")?.get("m:type") == Some("noBar")
        {
            let numerator = group(only.child("m:num"))?;
            return Ok(format!("\\binom{numerator}{}", group(only.child("m:den"))?));
        }
        if only.tag == "m:m"
            && let Some(environment) = fenced_matrix(open, close)
        {
            return decode_matrix(only, environment);
        }
    }
    let (Some(left), Some(right), Some(middle)) = (
        delimiter_spelling(open),
        delimiter_spelling(close),
        delimiter_spelling(separator),
    ) else {
        return unsupported("不支持该括号字符");
    };
    let slots: Result<Vec<_>> = slots.iter().map(|item| slot(Some(item), false)).collect();
    let content = slots?.join(&format!("\\middle{middle}"));
    Ok(format!("\\left{left}{content}\\right{right}"))
}

/// 唯一的子元素。
fn only_element(node: &OmmlElement) -> Option<&OmmlElement> {
    let mut elements = node.elements();
    elements.next().filter(|_| elements.next().is_none())
}

/// 直立文字的内容，函数名写成这样。
fn upright_name(node: Option<&OmmlElement>) -> Option<String> {
    let node = node.filter(|node| node.tag == "m:r")?;
    if node.child("m:rPr")?.child("m:sty")?.value() != Some("p") {
        return None;
    }
    let text = node.child("m:t")?;
    text.elements().next().is_none().then(|| text.text())
}

pub fn decode_function(node: &OmmlElement) -> Result<String> {
    properties(node, "m:funcPr", &[], "函数")?;
    let Some(head) = node.child("m:fName").and_then(only_element) else {
        return unsupported("不支持复合函数名");
    };
    let base_name = || upright_name(head.child("m:e").and_then(|base| base.elements().next()));
    let mut suffix = String::new();
    let name = match head.tag.as_str() {
        "m:r" => upright_name(Some(head)),
        "m:limLow" | "m:limUpp" => {
            suffix.push(if head.tag == "m:limLow" { '_' } else { '^' });
            suffix.push_str(&group(head.child("m:lim"))?);
            base_name().filter(|name| limit_operator(name).is_some())
        }
        "m:sSub" | "m:sSup" | "m:sSubSup" => {
            let name = base_name();
            if name.as_deref().and_then(limit_operator).is_some() {
                suffix.push_str("\\nolimits");
            }
            for (tag, mark) in [("m:sub", '_'), ("m:sup", '^')] {
                if let Some(script) = head.child(tag) {
                    suffix.push(mark);
                    suffix.push_str(&group(Some(script))?);
                }
            }
            name
        }
        _ => None,
    };
    let Some(name) = name else {
        return unsupported("不支持该函数名写法");
    };
    let command = if FUNCTIONS.contains(&name.as_str()) {
        format!("\\{name}")
    } else if let Some(operator) = limit_operator(&name) {
        format!("\\{operator}")
    } else {
        format!("\\operatorname{{{name}}}")
    };
    Ok(format!("{command}{suffix}{}", group(node.child("m:e"))?))
}
