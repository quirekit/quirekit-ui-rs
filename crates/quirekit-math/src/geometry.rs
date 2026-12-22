//! 公式各部分在屏幕上的位置，对应 `packages/math` 的 `geometry`。

use crate::{
    latex::model::Document,
    layout::{Formula, Unsupported, layout_slots},
    mathml::editable_mathml,
    visual::{Caret, Selection, slots},
};

/// 矩形，纵坐标向下。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl Area {
    pub fn right(&self) -> f64 {
        self.left + self.width
    }

    pub fn bottom(&self) -> f64 {
        self.top + self.height
    }

    fn distance(&self, x: f64, y: f64) -> f64 {
        let dx = (self.left - x).max(0.).max(x - self.right());
        let dy = (self.top - y).max(0.).max(y - self.bottom());
        dx.hypot(dy)
    }

    fn placed(&self, left: f64, top: f64, scale: f64) -> Self {
        Self {
            left: left + self.left * scale,
            top: top + self.top * scale,
            width: self.width * scale,
            height: self.height * scale,
        }
    }
}

/// 一个槽位的位置。
#[derive(Debug, Clone, PartialEq)]
pub struct SlotArea {
    pub id: String,
    pub area: Area,
    /// 各个成分的位置。
    pub children: Vec<Area>,
    /// 光标在每个成分之前以及末尾时的横坐标。
    pub boundaries: Vec<f64>,
    /// 空槽位占位框的中央。
    pub empty_center: Option<f64>,
    /// 所属成分在外层槽位中的位置。
    pub parent: Option<Caret>,
}

/// 按可编辑的结构排版。位置以 em 计，从图形左上角算起，顺序与 [`slots`] 相同。
pub fn layout_editable(document: &Document) -> Result<(Formula, Vec<SlotArea>), Unsupported> {
    let (formula, mut areas) = layout_slots(&editable_mathml(document))?;
    let ordered = slots(document).into_iter().filter_map(|slot| {
        let index = areas.iter().position(|area| area.id == slot.id)?;
        Some(SlotArea {
            parent: slot.parent,
            ..areas.swap_remove(index)
        })
    });
    let ordered = ordered.collect();
    Ok((formula, ordered))
}

/// 换算到屏幕：图形左上角在 (`left`, `top`)，一个 em 长 `scale`。
pub fn project(areas: &[SlotArea], left: f64, top: f64, scale: f64) -> Vec<SlotArea> {
    let place = |area: &Area| area.placed(left, top, scale);
    let slot = |slot: &SlotArea| SlotArea {
        id: slot.id.clone(),
        area: place(&slot.area),
        children: slot.children.iter().map(place).collect(),
        boundaries: slot.boundaries.iter().map(|x| left + x * scale).collect(),
        empty_center: slot.empty_center.map(|x| left + x * scale),
        parent: slot.parent.clone(),
    };
    areas.iter().map(slot).collect()
}

/// 点在槽位外这么远以内仍算点中，细窄的槽位才好点。
const TOLERANCE: f64 = 3.;

/// 离某一点最近的光标：先取最里层的槽位，同层取最近的。
pub fn hit(areas: &[SlotArea], x: f64, y: f64) -> Caret {
    let depth = |slot: &SlotArea| slot.id.matches('/').count();
    let near = areas
        .iter()
        .filter(|slot| slot.area.distance(x, y) <= TOLERANCE);
    let best = near.min_by(|a, b| {
        let nearer = || a.area.distance(x, y).total_cmp(&b.area.distance(x, y));
        depth(b).cmp(&depth(a)).then_with(nearer)
    });
    let Some(slot) = best.or(areas.first()) else {
        return Caret::new("root", 0);
    };
    let boundaries = slot.boundaries.iter().enumerate();
    let nearest = boundaries.min_by(|(_, a), (_, b)| (x - **a).abs().total_cmp(&(x - **b).abs()));
    Caret::new(&*slot.id, nearest.map_or(0, |(index, _)| index))
}

/// 从 `anchor` 拖到 `focus` 的选区。两端在不同槽位时，选中共同外层里的完整成分。
pub fn drag(areas: &[SlotArea], anchor: &Caret, focus: &Caret) -> Selection {
    let parent = |caret: &Caret| {
        let slot = areas.iter().find(|slot| slot.id == caret.slot)?;
        slot.parent.clone()
    };
    let path = |caret: &Caret| -> Vec<Caret> {
        std::iter::successors(Some(caret.clone()), parent).collect()
    };
    if anchor.slot == focus.slot {
        return Selection {
            focus: focus.clone(),
            anchor: Some(anchor.clone()),
        };
    }
    let ends = path(focus);
    for origin in path(anchor) {
        let Some(end) = ends.iter().find(|end| end.slot == origin.slot) else {
            continue;
        };
        // 从外层看，里层的一端占着整个成分。
        let past = |caret: &Caret, own: &Caret| caret.index + usize::from(caret.slot != own.slot);
        let high = past(&origin, anchor).max(past(end, focus));
        return Selection::span(&*origin.slot, origin.index.min(end.index), high);
    }
    Selection {
        focus: focus.clone(),
        anchor: None,
    }
}

/// 要画在公式上的光标与选区。
#[derive(Debug, Clone, PartialEq)]
pub struct Overlay {
    /// 光标所在的槽位。
    pub active: Area,
    pub caret: Area,
    /// 选中的各个成分。
    pub selected: Vec<Area>,
}

const CARET_HEIGHT: (f64, f64) = (14., 40.);

pub fn overlay(areas: &[SlotArea], selection: &Selection) -> Option<Overlay> {
    let slot = areas.iter().find(|slot| slot.id == selection.focus.slot)?;
    let index = selection.focus.index;
    let last = slot.children.len().saturating_sub(1);
    let child = slot.children.get(index.min(last)).unwrap_or(&slot.area);
    let boundary = slot.boundaries.get(index).copied();
    let (low, high) = selection.bounds();
    Some(Overlay {
        active: slot.area,
        caret: Area {
            left: slot.empty_center.or(boundary).unwrap_or(slot.area.left),
            top: child.top,
            width: 1.,
            height: child.height.min(CARET_HEIGHT.1).max(CARET_HEIGHT.0),
        },
        selected: slot.children.get(low..high).unwrap_or_default().to_vec(),
    })
}

/// 让公式放得进 `available` 宽的字号，不超过 `base`，也不小到看不清。
pub fn fit_font_size(width: f64, available: f64, base: f64) -> f64 {
    const LEAST: f64 = 12.;
    if width > 0. && available > 0. {
        (available / width).min(base).max(LEAST.min(base))
    } else {
        base
    }
}
