//! 设置项的默认值，对应 `defaults.ts`。各家软件会省略或写明默认值，比较前要统一。

use super::OmmlElement;

/// 开关类设置项。
const TOGGLES: &[&str] = &[
    "m:degHide",
    "m:subHide",
    "m:supHide",
    "m:grow",
    "m:hideTop",
    "m:hideBot",
    "m:hideLeft",
    "m:hideRight",
    "m:strikeH",
    "m:strikeV",
    "m:strikeBLTR",
    "m:strikeTLBR",
    "m:show",
    "m:zeroWid",
    "m:zeroAsc",
    "m:zeroDesc",
    "m:transp",
    "m:alnScr",
    "m:plcHide",
    "m:opEmu",
    "m:noBreak",
    "m:diff",
    "m:aln",
    "m:maxDist",
    "m:objDist",
    "m:lit",
    "m:nor",
];

fn default_value(container: &str, tag: &str) -> Option<&'static str> {
    Some(match (container, tag) {
        ("m:fPr", "m:type") => "bar",
        ("m:radPr", "m:degHide") => "0",
        ("m:naryPr", "m:chr") => "∫",
        ("m:naryPr", "m:grow" | "m:subHide" | "m:supHide") => "0",
        ("m:dPr", "m:begChr") => "(",
        ("m:dPr", "m:endChr") => ")",
        ("m:dPr", "m:sepChr") => "|",
        ("m:dPr", "m:grow") => "1",
        ("m:dPr", "m:shp") => "centered",
        ("m:accPr", "m:chr") => "\u{302}",
        ("m:barPr", "m:pos") => "bot",
        ("m:groupChrPr", "m:chr") => "⏟",
        ("m:groupChrPr", "m:pos") => "bot",
        ("m:groupChrPr", "m:vertJc") => "top",
        (
            "m:borderBoxPr",
            "m:hideTop" | "m:hideBot" | "m:hideLeft" | "m:hideRight" | "m:strikeH" | "m:strikeV"
            | "m:strikeBLTR" | "m:strikeTLBR",
        ) => "0",
        ("m:phantPr", "m:show") => "1",
        ("m:phantPr", "m:zeroWid" | "m:zeroAsc" | "m:zeroDesc" | "m:transp") => "0",
        ("m:sSubSupPr", "m:alnScr") => "0",
        ("m:mPr" | "m:eqArrPr", "m:baseJc") => "center",
        ("m:mPr", "m:plcHide" | "m:rSpRule" | "m:cSpRule" | "m:rSp" | "m:cSp" | "m:cGp") => "0",
        ("m:mcPr", "m:mcJc") => "center",
        ("m:eqArrPr", "m:maxDist" | "m:objDist" | "m:rSpRule" | "m:rSp") => "0",
        ("m:boxPr", "m:noBreak") => "1",
        ("m:boxPr", "m:opEmu" | "m:diff" | "m:aln") => "0",
        _ => return None,
    })
}

/// 设置项的值，开关统一成 `1` 与 `0`。
pub fn property_value(property: &OmmlElement) -> Option<&str> {
    let value = property.value();
    if !TOGGLES.contains(&property.tag.as_str()) {
        return value;
    }
    Some(match value {
        None | Some("on" | "true" | "1") => "1",
        Some(_) => "0",
    })
}

/// 同一容器里各设置项的值。
pub type Siblings<'a> = Vec<(&'a str, Option<&'a str>)>;

/// 设置项写的是不是默认值。既没有值、也没有已知默认值的项同样算默认。
pub fn is_default_property(
    container: &str,
    tag: &str,
    value: Option<&str>,
    siblings: &Siblings<'_>,
) -> bool {
    // 重复的项以最后一个为准。
    let sibling = |name: &str| siblings.iter().rev().find(|(tag, _)| *tag == name);
    if container == "m:naryPr" && tag == "m:limLoc" {
        let operator = sibling("m:chr")
            .and_then(|(_, value)| *value)
            .unwrap_or("∫");
        let integral = matches!(operator, "∫" | "∬" | "∭" | "⨌" | "∮" | "∯" | "∰");
        return value == Some(if integral { "subSup" } else { "undOvr" });
    }
    // 普通文字本来就是直立的，有的软件会多写一个直立样式。
    if container == "m:rPr"
        && tag == "m:sty"
        && value == Some("p")
        && sibling("m:nor").is_some_and(|(_, value)| *value != Some("0"))
    {
        return true;
    }
    default_value(container, tag) == value
}
