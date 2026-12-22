//! OMML 的元素树，JSON 形态是 fast-xml-parser 的 preserveOrder 输出：元素
//! `{标签: [子节点], ":@": {"@_属性": 值}}`，文字 `{"#text": 值}`。
//!
//! 写出的键顺序与网页版的 `JSON.stringify` 相同，`rawXml` 与指纹都以这份文本为准。

use std::fmt;

use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{DeserializeSeed, Error as _, IgnoredAny, MapAccess, SeqAccess, Visitor},
    ser::SerializeMap,
};

/// 元素嵌套的上限，防止恶意文件耗尽栈；LaTeX 文法只允许 64 层，正常公式远达不到。
const MAX_DEPTH: usize = 256;

const ATTRIBUTES: &str = ":@";
const TEXT: &str = "#text";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OmmlNode {
    Text(String),
    Element(OmmlElement),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OmmlElement {
    pub tag: String,
    pub children: Vec<OmmlNode>,
    /// 属性，名称带 `@_` 前缀；没有 `:@` 键与空的 `:@` 是两种状态。
    pub attributes: Option<Vec<(String, String)>>,
}

impl OmmlElement {
    pub fn new(tag: impl Into<String>, children: Vec<OmmlNode>) -> Self {
        Self {
            tag: tag.into(),
            children,
            attributes: None,
        }
    }

    /// 读取 `rawXml` 里的 JSON。
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        let mut deserializer = serde_json::Deserializer::from_str(json);
        deserializer.disable_recursion_limit();
        let node = NodeSeed(0).deserialize(&mut deserializer)?;
        deserializer.end()?;
        match node {
            OmmlNode::Element(element) => Ok(element),
            OmmlNode::Text(_) => Err(serde_json::Error::custom("公式的根不是元素")),
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("元素树总能写成 JSON")
    }

    pub fn attribute(&self, name: &str) -> Option<&str> {
        let (_, value) = self
            .attributes
            .iter()
            .flatten()
            .find(|(key, _)| key == name)?;
        Some(value)
    }

    /// `m:val` 属性，OMML 的设置项都写在这里。
    pub(crate) fn value(&self) -> Option<&str> {
        self.attribute("@_m:val")
    }

    /// 子元素，不含文字与只管显示的 `m:ctrlPr`。
    pub(crate) fn elements(&self) -> impl Iterator<Item = &OmmlElement> {
        self.children
            .iter()
            .filter_map(OmmlNode::as_element)
            .filter(|element| element.tag != "m:ctrlPr")
    }

    pub(crate) fn child(&self, tag: &str) -> Option<&OmmlElement> {
        self.elements().find(|element| element.tag == tag)
    }

    /// 直接子节点里的文字。
    pub(crate) fn text(&self) -> String {
        self.children
            .iter()
            .filter_map(|node| match node {
                OmmlNode::Text(text) => Some(text.as_str()),
                OmmlNode::Element(_) => None,
            })
            .collect()
    }
}

impl OmmlNode {
    pub fn as_element(&self) -> Option<&OmmlElement> {
        match self {
            Self::Element(element) => Some(element),
            Self::Text(_) => None,
        }
    }
}

impl From<OmmlElement> for OmmlNode {
    fn from(element: OmmlElement) -> Self {
        Self::Element(element)
    }
}

impl Serialize for OmmlNode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Text(text) => {
                let mut map = serializer.serialize_map(Some(1))?;
                map.serialize_entry(TEXT, text)?;
                map.end()
            }
            Self::Element(element) => element.serialize(serializer),
        }
    }
}

impl Serialize for OmmlElement {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry(&self.tag, &self.children)?;
        if let Some(attributes) = &self.attributes {
            map.serialize_entry(ATTRIBUTES, &Attributes(attributes))?;
        }
        map.end()
    }
}

struct Attributes<'a>(&'a [(String, String)]);

impl Serialize for Attributes<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().map(|(key, value)| (key, value)))
    }
}

/// 读取一个节点，带着已经嵌套的层数。
struct NodeSeed(usize);

impl<'de> DeserializeSeed<'de> for NodeSeed {
    type Value = OmmlNode;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<OmmlNode, D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for NodeSeed {
    type Value = OmmlNode;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("preserveOrder 形态的节点")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<OmmlNode, A::Error> {
        if self.0 >= MAX_DEPTH {
            return Err(A::Error::custom("公式嵌套过深"));
        }
        let mut text = None;
        let mut element = None;
        let mut attributes = None;
        while let Some(key) = map.next_key::<String>()? {
            if key == TEXT {
                text = Some(map.next_value::<Scalar>()?.0);
            } else if key == ATTRIBUTES {
                attributes = Some(map.next_value::<AttributeList>()?.0);
            } else if element.is_none() {
                element = Some((key, map.next_value_seed(ChildrenSeed(self.0 + 1))?));
            } else {
                map.next_value::<IgnoredAny>()?;
            }
        }
        Ok(match (text, element) {
            (None, Some((tag, children))) => OmmlNode::Element(OmmlElement {
                tag,
                children,
                attributes,
            }),
            (text, _) => OmmlNode::Text(text.unwrap_or_default()),
        })
    }
}

struct ChildrenSeed(usize);

impl<'de> DeserializeSeed<'de> for ChildrenSeed {
    type Value = Vec<OmmlNode>;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_seq(self)
    }
}

impl<'de> Visitor<'de> for ChildrenSeed {
    type Value = Vec<OmmlNode>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("子节点数组")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut children = Vec::new();
        while let Some(child) = seq.next_element_seed(NodeSeed(self.0))? {
            children.push(child);
        }
        Ok(children)
    }
}

/// 文字与属性值；不是字符串时按 JSON 的写法取文本。
struct Scalar(String);

impl<'de> Deserialize<'de> for Scalar {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(Self(match serde_json::Value::deserialize(deserializer)? {
            serde_json::Value::String(text) => text,
            other => other.to_string(),
        }))
    }
}

struct AttributeList(Vec<(String, String)>);

impl<'de> Deserialize<'de> for AttributeList {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Entries;
        impl<'de> Visitor<'de> for Entries {
            type Value = AttributeList;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("属性表")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<AttributeList, A::Error> {
                let mut entries = Vec::new();
                while let Some((key, Scalar(value))) = map.next_entry()? {
                    entries.push((key, value));
                }
                Ok(AttributeList(entries))
            }
        }
        deserializer.deserialize_map(Entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_round_trips_byte_for_byte() {
        let json = "{\"m:oMath\":[{\"#text\":\"\\n\\u0001\"},{\"m:r\":[],\":@\":{}},\
                    {\"m:t\":[{\"#text\":\"a\\\"𝒜\"}],\":@\":{\"@_z\":\"1\",\"@_a\":\"2\"}}]}";
        assert_eq!(OmmlElement::from_json(json).unwrap().to_json(), json);
    }

    #[test]
    fn nesting_is_bounded() {
        let nested = |depth: usize| format!("{}{}", "{\"m:e\":[".repeat(depth), "]}".repeat(depth));
        assert!(OmmlElement::from_json(&nested(MAX_DEPTH)).is_ok());
        assert!(OmmlElement::from_json(&nested(MAX_DEPTH + 1)).is_err());
    }
}
