//! 在槽位之间移动光标，对应 `visual/navigation.ts`。

use super::{Caret, Selection, Slot};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
    /// 下一个槽位，到末尾后回到开头。
    Next,
    Previous,
    /// 当前槽位的开头。
    Home,
    End,
}

use Direction::*;

/// 移动一步后的选区；`extend` 时左右移动改为扩大或缩小选区。
pub fn move_selection(
    slots: &[Slot],
    selection: &Selection,
    direction: Direction,
    extend: bool,
) -> Selection {
    let index = selection.focus.index;
    let found = slots
        .iter()
        .position(|slot| slot.id == selection.focus.slot);
    let place = found.unwrap_or(0);
    let current = &slots[place];
    let count = current.children.len();
    let at = |slot: &Slot, index| Selection::at(&*slot.id, index);
    match direction {
        Left | Right if extend => Selection {
            focus: Caret::new(
                &*current.id,
                match direction {
                    Left => index.saturating_sub(1),
                    _ => (index + 1).min(count),
                },
            ),
            anchor: selection.anchor.clone().or(Some(selection.focus.clone())),
        },
        Home => at(current, 0),
        End => at(current, count),
        Next => at(&slots[(place + 1) % slots.len()], 0),
        Previous => at(&slots[(place + slots.len() - 1) % slots.len()], 0),
        Up | Down => match vertical(slots, current, direction == Up) {
            Some(slot) => at(slot, index.min(slot.children.len())),
            None => Selection {
                focus: selection.focus.clone(),
                anchor: None,
            },
        },
        Left | Right => {
            let (low, high) = selection.bounds();
            if low != high {
                return at(current, if direction == Left { low } else { high });
            }
            Selection {
                focus: horizontal(slots, current, index, direction == Left),
                anchor: None,
            }
        }
    }
}

/// 左右移动：先进入旁边成分的槽位，再到同一成分的下一个槽位，最后退到外层。
fn horizontal(slots: &[Slot], current: &Slot, index: usize, left: bool) -> Caret {
    let enter = |slot: &Slot| Caret::new(&*slot.id, if left { slot.children.len() } else { 0 });
    let beside = if left {
        index.checked_sub(1)
    } else {
        Some(index)
    };
    if let Some(beside) = beside.filter(|&beside| beside < current.children.len()) {
        let inside = |slot: &&Slot| {
            let parent = slot.parent.as_ref();
            parent.is_some_and(|parent| parent.slot == current.id && parent.index == beside)
        };
        let entry = match left {
            true => slots.iter().rfind(inside),
            false => slots.iter().find(inside),
        };
        let next = if left { beside } else { index + 1 };
        return entry.map_or_else(|| Caret::new(&*current.id, next), enter);
    }
    let Some(parent) = &current.parent else {
        return Caret::new(&*current.id, index);
    };
    let siblings: Vec<&Slot> = siblings(slots, current).collect();
    let own = siblings.iter().position(|slot| slot.id == current.id);
    let sibling = own.and_then(|own| match left {
        true => siblings.get(own.checked_sub(1)?),
        false => siblings.get(own + 1),
    });
    sibling.map_or_else(
        || Caret::new(&*parent.slot, parent.index + usize::from(!left)),
        |slot| enter(slot),
    )
}

/// 同一成分的槽位，包括自己。
fn siblings<'s, 'a>(
    slots: &'s [Slot<'a>],
    current: &'s Slot<'a>,
) -> impl Iterator<Item = &'s Slot<'a>> {
    slots
        .iter()
        .filter(|slot| slot.parent.is_some() && slot.parent == current.parent)
}

/// 上下相邻的槽位；自己这一层没有时看外层。
fn vertical<'s, 'a>(
    slots: &'s [Slot<'a>],
    current: &'s Slot<'a>,
    up: bool,
) -> Option<&'s Slot<'a>> {
    let parent = current.parent.as_ref()?;
    let sibling = |role: &str| siblings(slots, current).find(|slot| slot.role == role);
    let cell = cell(&current.role).and_then(|(row, column)| {
        let row = if up { row.checked_sub(1)? } else { row + 1 };
        Some(format!("cell-{row}-{column}"))
    });
    let targets: &[&str] = match (&*current.role, up) {
        ("denominator", true) => &["numerator"],
        ("numerator", false) => &["denominator"],
        ("base", true) => &["superscript"],
        ("base", false) => &["subscript"],
        ("subscript", true) | ("superscript", false) => &["argument", "base"],
        ("radicand", true) => &["degree"],
        ("degree", false) => &["radicand"],
        ("body", true) => &["upper"],
        ("body", false) => &["lower"],
        ("lower", true) | ("upper", false) => &["body"],
        ("argument", true) => &["superscript"],
        ("argument", false) => &["subscript"],
        _ => &[],
    };
    let mut targets = cell.as_deref().into_iter().chain(targets.iter().copied());
    targets.find_map(sibling).or_else(|| {
        let outer = slots.iter().find(|slot| slot.id == parent.slot)?;
        vertical(slots, outer, up)
    })
}

/// `cell-行-列`。
pub fn cell(role: &str) -> Option<(usize, usize)> {
    let (row, column) = role.strip_prefix("cell-")?.split_once('-')?;
    Some((row.parse().ok()?, column.parse().ok()?))
}
