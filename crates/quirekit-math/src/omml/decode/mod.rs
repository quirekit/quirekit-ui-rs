//! OMML 转 LaTeX，对应 `decode`。遇到表达不了的设置就放弃，给出面向用户的原因。

mod arrays;
mod named;
mod over_under;
mod properties;
mod tables;
mod text;

use properties::properties;

use super::OmmlElement;

/// 放弃的原因。
pub struct DecodeError(pub String);

type Result<T> = std::result::Result<T, DecodeError>;

fn unsupported<T>(reason: impl Into<String>) -> Result<T> {
    Err(DecodeError(reason.into()))
}

pub fn decode_formula(element: &OmmlElement) -> Result<String> {
    if element.tag != "m:oMathPara" {
        return slot(Some(element), false);
    }
    let mut formulas = element.elements().filter(|item| item.tag == "m:oMath");
    let formula = formulas.next();
    let others = element
        .elements()
        .any(|item| !matches!(item.tag.as_str(), "m:oMath" | "m:oMathParaPr"));
    if formula.is_none() || formulas.next().is_some() || others {
        return unsupported("一个独立公式段落中含有多个公式");
    }
    slot(formula, false)
}

/// 元素的全部内容；`alignment` 时文字里的 `&` 是对齐记号。
fn slot(element: Option<&OmmlElement>, alignment: bool) -> Result<String> {
    let mut latex = String::new();
    for item in element.iter().flat_map(|element| element.elements()) {
        latex.push_str(&decode_element(item, alignment)?);
    }
    Ok(latex)
}

/// 带花括号的内容。
fn group(element: Option<&OmmlElement>) -> Result<String> {
    Ok(format!("{{{}}}", slot(element, false)?))
}

fn decode_element(node: &OmmlElement, alignment: bool) -> Result<String> {
    match node.tag.as_str() {
        "m:r" => text::decode_run(node, alignment),
        "m:f" => decode_fraction(node),
        "m:rad" => decode_radical(node),
        "m:sSub" | "m:sSup" | "m:sSubSup" => decode_scripts(node),
        "m:nary" => named::decode_nary(node),
        "m:d" => named::decode_delimiter(node),
        "m:func" => named::decode_function(node),
        "m:limLow" | "m:limUpp" => over_under::decode_limit(node),
        "m:acc" => over_under::decode_accent(node),
        "m:bar" => over_under::decode_bar(node),
        "m:groupChr" => over_under::decode_group_character(node),
        "m:m" => arrays::decode_matrix(node, "matrix"),
        "m:eqArr" => arrays::decode_equation_array(node),
        "m:borderBox" => {
            properties(node, "m:borderBoxPr", &[], "方框")?;
            Ok(format!("\\boxed{}", group(node.child("m:e"))?))
        }
        "m:phant" => decode_phantom(node),
        "m:sPre" => unsupported("不支持左侧上下标"),
        "m:box" => unsupported("不支持公式组合框"),
        tag => unsupported(format!("公式中含有不支持的“{tag}”")),
    }
}

fn decode_fraction(node: &OmmlElement) -> Result<String> {
    let values = properties(node, "m:fPr", &["m:type"], "分数")?;
    let numerator = slot(node.child("m:num"), false)?;
    let denominator = slot(node.child("m:den"), false)?;
    match values.get("m:type").unwrap_or("bar") {
        "bar" => Ok(format!("\\frac{{{numerator}}}{{{denominator}}}")),
        "noBar" => Ok(format!("{{{numerator}\\atop {denominator}}}")),
        _ => unsupported("不支持斜分数与线性分数"),
    }
}

fn decode_radical(node: &OmmlElement) -> Result<String> {
    if properties(node, "m:radPr", &["m:degHide"], "根式")?.is_on("m:degHide") {
        return Ok(format!("\\sqrt{}", group(node.child("m:e"))?));
    }
    // 显示着的空次数写成空的可选参数。
    let degree = slot(node.child("m:deg"), false)?;
    Ok(format!("\\sqrt[{degree}]{}", group(node.child("m:e"))?))
}

fn decode_scripts(node: &OmmlElement) -> Result<String> {
    properties(node, &format!("{}Pr", node.tag), &[], "上下标")?;
    let content = slot(node.child("m:e"), false)?;
    let mut latex = if is_single_token(&content) {
        content
    } else {
        format!("{{{content}}}")
    };
    for (tag, mark) in [("m:sub", '_'), ("m:sup", '^')] {
        if let Some(script) = node.child(tag) {
            latex.push(mark);
            latex.push_str(&group(Some(script))?);
        }
    }
    Ok(latex)
}

/// 单个字母、数字或命令，作上下标的底不用花括号。
fn is_single_token(latex: &str) -> bool {
    match latex.strip_prefix('\\') {
        Some(command) => {
            let name = command.strip_suffix(' ').unwrap_or(command);
            !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_alphabetic())
        }
        None => latex.len() == 1 && latex.as_bytes()[0].is_ascii_alphanumeric(),
    }
}

fn decode_phantom(node: &OmmlElement) -> Result<String> {
    let allowed = ["m:show", "m:zeroWid", "m:zeroAsc", "m:zeroDesc"];
    let values = properties(node, "m:phantPr", &allowed, "占位")?;
    if values.get("m:show") != Some("0") {
        return unsupported("不支持可见的占位");
    }
    let zero = |tag| values.is_on(tag);
    let command = match (zero("m:zeroWid"), zero("m:zeroAsc"), zero("m:zeroDesc")) {
        (false, false, false) => "phantom",
        (false, true, true) => "hphantom",
        (true, false, false) => "vphantom",
        _ => return unsupported("不支持该占位尺寸组合"),
    };
    Ok(format!("\\{command}{}", group(node.child("m:e"))?))
}
