//! 在公式的结构上编辑，对应 `packages/math` 的 `visual`。
//!
//! 公式是一组嵌套的槽位，光标在槽位里两个成分之间。每次编辑只替换源码中对应的一段，
//! 整体解析成功才算数，没有改到的部分保留原来的写法。

mod edit;
mod input;
mod labels;
mod navigation;
mod scripts;
mod selection;
mod slots;
mod text;

use serde::{Deserialize, Serialize};

pub use edit::{delete, insert_template, insert_text};
pub use labels::slot_label;
pub use navigation::{Direction, move_selection};
pub(crate) use selection::{is_valid, restore};
pub use slots::{Slot, caret_at_source, child_span, slots};

/// 光标：槽位里第 `index` 个成分之前。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Caret {
    /// 槽位的路径，例如 `root/2/numerator`。
    pub slot: String,
    pub index: usize,
}

impl Caret {
    pub fn new(slot: impl Into<String>, index: usize) -> Self {
        Self {
            slot: slot.into(),
            index,
        }
    }
}

/// 选区，两端在同一个槽位里；没有 `anchor` 时只是光标。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Selection {
    pub focus: Caret,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<Caret>,
}

impl Selection {
    pub fn at(slot: impl Into<String>, index: usize) -> Self {
        Self {
            focus: Caret::new(slot, index),
            anchor: None,
        }
    }

    /// 选中槽位里从 `from` 到 `to` 的成分。
    pub fn span(slot: impl Into<String>, from: usize, to: usize) -> Self {
        let slot = slot.into();
        Self {
            anchor: Some(Caret::new(slot.clone(), from)),
            focus: Caret::new(slot, to),
        }
    }

    /// 选中的成分的起止序号，光标的起止相同。
    pub fn bounds(&self) -> (usize, usize) {
        let focus = self.focus.index;
        let anchor = self.anchor.as_ref().map_or(focus, |anchor| anchor.index);
        (focus.min(anchor), focus.max(anchor))
    }

    pub fn is_empty(&self) -> bool {
        let (low, high) = self.bounds();
        low == high
    }
}

/// 一次编辑的结果：新的源码和选区。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    pub latex: String,
    pub selection: Selection,
}

/// 源码的 UTF-16 码元，语法树的位置都按它计。
fn units(latex: &str) -> Vec<u16> {
    latex.encode_utf16().collect()
}

fn text_of(units: &[u16]) -> String {
    String::from_utf16_lossy(units)
}
