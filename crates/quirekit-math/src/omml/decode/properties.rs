//! 读取设置项，对应 `decode/nodes.ts`。

use super::{Result, unsupported};
use crate::omml::OmmlElement;

/// 一个容器里的设置项与它们的值。
pub struct Properties<'a>(Vec<(&'a str, &'a str)>);

impl<'a> Properties<'a> {
    /// 重复的项以最后一个为准。
    pub fn get(&self, tag: &str) -> Option<&'a str> {
        let (_, value) = self.0.iter().rev().find(|(name, _)| *name == tag)?;
        Some(value)
    }

    pub fn is_on(&self, tag: &str) -> bool {
        self.get(tag) == Some("1")
    }
}

/// 读取 `container` 的设置；出现 `allowed` 以外的项时放弃，`label` 用在原因里。
pub fn properties<'a>(
    node: &'a OmmlElement,
    container: &str,
    allowed: &[&str],
    label: &str,
) -> Result<Properties<'a>> {
    let mut values = Vec::new();
    let container = node.child(container);
    for property in container.iter().flat_map(|container| container.elements()) {
        let tag = property.tag.as_str();
        if !allowed.contains(&tag) {
            return unsupported(format!("不支持{label}的“{}”设置", short_name(tag)));
        }
        let value = match property.value() {
            None | Some("on" | "true") => "1",
            Some("off" | "false") => "0",
            Some(value) => value,
        };
        values.push((tag, value));
    }
    Ok(Properties(values))
}

pub fn short_name(tag: &str) -> &str {
    tag.strip_prefix("m:").unwrap_or(tag)
}
