//! 上下方的标注、重音与横线，对应 `decode/over-under.ts`。

use super::{Result, group, properties::properties, tables::accent_command, unsupported};
use crate::omml::OmmlElement;

/// 分组符号的字符、位置与基线对齐，省略的取默认值。
struct Group<'a> {
    character: &'a str,
    position: &'a str,
    alignment: &'a str,
}

impl<'a> Group<'a> {
    fn read(node: &'a OmmlElement) -> Result<Self> {
        let allowed = ["m:chr", "m:pos", "m:vertJc"];
        let values = properties(node, "m:groupChrPr", &allowed, "分组符号")?;
        Ok(Self {
            character: values.get("m:chr").unwrap_or("⏟"),
            position: values.get("m:pos").unwrap_or("bot"),
            alignment: values.get("m:vertJc").unwrap_or("top"),
        })
    }

    fn is_overbrace(&self) -> bool {
        (self.character, self.position, self.alignment) == ("⏞", "top", "bot")
    }

    fn is_under(&self) -> bool {
        (self.position, self.alignment) == ("bot", "top")
    }

    fn is_underbrace(&self) -> bool {
        self.character == "⏟" && self.is_under()
    }
}

/// 长箭头写成包着公式组合框的分组符号；返回命令与箭头上方的内容。
fn extensible_arrow(node: &OmmlElement) -> Result<Option<(&'static str, Option<&OmmlElement>)>> {
    let Group {
        character,
        position,
        alignment,
    } = Group::read(node)?;
    let mut content = node
        .child("m:e")
        .into_iter()
        .flat_map(|base| base.elements());
    let (Some(only), None) = (content.next(), content.next()) else {
        return Ok(None);
    };
    if position != "bot" || alignment != "bot" || only.tag != "m:box" {
        return Ok(None);
    }
    let command = match character {
        "→" => "xrightarrow",
        "←" => "xleftarrow",
        _ => return Ok(None),
    };
    properties(only, "m:boxPr", &[], "公式组合框")?;
    Ok(Some((command, only.child("m:e"))))
}

pub fn decode_group_character(node: &OmmlElement) -> Result<String> {
    if let Some((command, base)) = extensible_arrow(node)? {
        return Ok(format!("\\{command}{}", group(base)?));
    }
    let symbol = Group::read(node)?;
    let base = group(node.child("m:e"))?;
    let command = match symbol.character {
        _ if symbol.is_overbrace() => "overbrace",
        _ if symbol.is_underbrace() => "underbrace",
        "→" if symbol.is_under() => "underrightarrow",
        "←" if symbol.is_under() => "underleftarrow",
        "↔" if symbol.is_under() => "underleftrightarrow",
        _ => return unsupported("不支持该分组符号"),
    };
    Ok(format!("\\{command}{base}"))
}

pub fn decode_limit(node: &OmmlElement) -> Result<String> {
    properties(node, &format!("{}Pr", node.tag), &[], "上下限")?;
    let lower = node.tag == "m:limLow";
    let limit = group(node.child("m:lim"))?;
    let mut base = node
        .child("m:e")
        .into_iter()
        .flat_map(|base| base.elements());
    if let (Some(inner), None) = (base.next(), base.next())
        && inner.tag == "m:groupChr"
    {
        if lower && let Some((command, base)) = extensible_arrow(inner)? {
            let below = &limit[1..limit.len() - 1];
            return Ok(format!("\\{command}[{below}]{}", group(base)?));
        }
        let symbol = Group::read(inner)?;
        if !lower && symbol.is_overbrace() {
            return Ok(format!("\\overbrace{}^{limit}", group(inner.child("m:e"))?));
        }
        if lower && symbol.is_underbrace() {
            return Ok(format!(
                "\\underbrace{}_{limit}",
                group(inner.child("m:e"))?
            ));
        }
    }
    let command = if lower { "underset" } else { "overset" };
    Ok(format!("\\{command}{limit}{}", group(node.child("m:e"))?))
}

pub fn decode_accent(node: &OmmlElement) -> Result<String> {
    let values = properties(node, "m:accPr", &["m:chr"], "重音")?;
    let character = values.get("m:chr").unwrap_or("\u{302}");
    let Some(command) = accent_command(character) else {
        return unsupported(format!("不支持的重音符号“{character}”"));
    };
    Ok(format!("\\{command}{}", group(node.child("m:e"))?))
}

pub fn decode_bar(node: &OmmlElement) -> Result<String> {
    let values = properties(node, "m:barPr", &["m:pos"], "横线")?;
    let command = if values.get("m:pos") == Some("top") {
        "overline"
    } else {
        "underline"
    };
    Ok(format!("\\{command}{}", group(node.child("m:e"))?))
}
