//! 选区的检查与修正，对应 `visual/selection.ts`。

use super::{Caret, Selection, Slot};

/// 选区的两端是否都在现有的同一个槽位里。
pub fn is_valid(slots: &[Slot], selection: &Selection) -> bool {
    let Some(slot) = slots.iter().find(|slot| slot.id == selection.focus.slot) else {
        return false;
    };
    let within = |caret: &Caret| caret.slot == slot.id && caret.index <= slot.children.len();
    within(&selection.focus) && selection.anchor.as_ref().is_none_or(within)
}

/// 源码换过以后的选区：槽位不在了就回到整个公式，位置不超出内容。
pub fn restore(slots: &[Slot], selection: &Selection) -> Selection {
    let found = slots.iter().find(|slot| slot.id == selection.focus.slot);
    let slot = found.unwrap_or(&slots[0]);
    let within = |caret: &Caret| Caret::new(&*slot.id, caret.index.min(slot.children.len()));
    let anchor = selection.anchor.as_ref();
    Selection {
        focus: within(&selection.focus),
        anchor: anchor.filter(|anchor| anchor.slot == slot.id).map(within),
    }
}
