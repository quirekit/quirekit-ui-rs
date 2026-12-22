//! 可伸长的字符：选取合适的大小，或用部件拼接。

use super::{
    build::{Layout, Size, parse_length},
    font::{Delimiter, Direction},
    tree::{Id, Kind},
};

/// 运算符正在使用的伸长数据。
#[derive(Debug, Clone, Copy)]
pub(super) struct Stretch {
    pub delimiter: &'static Delimiter,
    /// 换用的字符。
    pub c: Option<u32>,
}

impl Layout {
    /// 这部分的核心是不是可以朝这个方向伸长的字符，并记下它的伸长数据。
    pub fn can_stretch(&mut self, id: Id, direction: Direction) -> bool {
        match self.kind(id) {
            Kind::Fraction => return false,
            Kind::Operator => {
                if let Some(stretch) = self.items[id].stretch {
                    return stretch.delimiter.dir == direction;
                }
                let mut chars = self.tree.nodes[id].text.chars();
                let (Some(c), None) = (chars.next(), chars.next()) else {
                    return false;
                };
                if self.tree.operator_flag(id, "stretchy") {
                    self.items[id].stretch = self
                        .font()
                        .delimiter(c.into())
                        .filter(|delimiter| delimiter.dir == direction)
                        .map(|delimiter| Stretch {
                            delimiter,
                            c: delimiter.c,
                        });
                }
            }
            _ => {
                self.items[id].stretch = None;
                if self.tree.is_embellished(id) {
                    let core = self.tree.core(id);
                    if core != id && self.can_stretch(core, direction) {
                        self.items[id].stretch = self.items[core].stretch;
                    }
                }
            }
        }
        self.items[id].stretch.is_some()
    }

    /// 从 `id` 到它核心的运算符，字号缩小的总倍数。
    pub fn core_scale(&self, id: Id) -> f64 {
        let mut scale = self.items[id].bbox.rscale;
        let mut node = self.tree.core_operator(id);
        while node != id {
            scale *= self.items[node].bbox.rscale;
            let Some(owner) = self.items[node].owner else {
                break;
            };
            node = owner;
        }
        scale
    }

    /// 一行里的括号伸长到与其余内容同高。
    pub fn stretch_row(&mut self, id: Id) {
        let children = self.tree.nodes[id].children.clone();
        let stretchy = self.stretchy(&children, Direction::Vertical);
        if stretchy.is_empty() || children.len() < 2 {
            return;
        }
        let all = stretchy.len() == children.len();
        let (mut height, mut depth) = (0.0_f64, 0.0_f64);
        for &child in &children {
            if all || self.items[child].stretch.is_none() {
                let bbox = self.bbox(child);
                height = height.max(bbox.h * bbox.rscale);
                depth = depth.max(bbox.d * bbox.rscale);
            }
        }
        for child in stretchy {
            let scale = self.core_scale(child);
            let core = self.tree.core_operator(child);
            self.stretch_to(core, &[height / scale, depth / scale], false);
        }
    }

    /// 上下的箭头、横线等伸长到与内容同宽。
    pub fn stretch_limits(&mut self, id: Id) {
        let children = self.tree.nodes[id].children.clone();
        let stretchy = self.stretchy(&children, Direction::Horizontal);
        if stretchy.is_empty() {
            return;
        }
        let all = stretchy.len() > 1 && stretchy.len() == children.len();
        let mut width = 0.0_f64;
        for &child in &children {
            let fixed = self.items[child].stretch.is_none();
            if all || fixed {
                let bbox = if fixed {
                    self.bbox(child)
                } else {
                    self.provisional_bbox(child)
                };
                width = width.max(bbox.w * bbox.rscale);
            }
        }
        for child in stretchy {
            let core = self.tree.core_operator(child);
            if self.items[core].size.is_none() {
                self.stretch_to(core, &[width / self.core_scale(child)], false);
            }
        }
    }

    pub fn stretchy(&mut self, ids: &[Id], direction: Direction) -> Vec<Id> {
        let mut stretchy = ids.to_vec();
        stretchy.retain(|&id| self.can_stretch(id, direction));
        stretchy
    }

    /// 让字符伸长到给定的宽度，或给定的高与深；`exact` 时不允许略短。
    pub fn stretch_to(&mut self, id: Id, extent: &[f64], exact: bool) {
        let Some(mut stretch) = self.items[id].stretch else {
            return;
        };
        let node = &self.tree.nodes[id];
        let params = &self.font().params;
        let axis = params.axis_height;
        let symmetric = self.tree.operator_flag(id, "symmetric");
        let wanted = match *extent {
            [h, d] if symmetric => 2.0 * (h - axis).max(d + axis),
            _ => extent.iter().sum(),
        };
        let size = |name| node.attribute(name).map(parse_length);
        let least = size("minsize").unwrap_or(0.0);
        let wanted = least.max(size("maxsize").unwrap_or(f64::INFINITY).min(wanted));
        let (factor, shortfall) = (params.delimiterfactor / 1000.0, params.delimitershortfall);
        let accent = node.accent == Some(true);
        let enough = if least != 0.0 || exact {
            wanted
        } else if accent {
            (wanted / factor).min(wanted + shortfall)
        } else {
            (wanted * factor).max(wanted - shortfall)
        };
        let c = node.text.chars().next().map_or(0, u32::from);
        if !matches!(self.items[id].size, None | Some(Size::Variant(0))) {
            stretch.c = stretch.delimiter.c;
            self.items[id].stretch = Some(stretch);
            self.items[id].size = None;
        }
        let c = stretch.c.unwrap_or(c);
        let sizes = &stretch.delimiter.sizes;
        let found = sizes.iter().position(|size| *size >= enough);
        match found {
            Some(index) => {
                self.choose_size(id, stretch, c, index.saturating_sub(usize::from(accent)));
            }
            None if !stretch.delimiter.stretch.is_empty() => {
                self.items[id].size = Some(Size::Assembled);
                self.invalidate(id);
                self.assemble(id, extent, wanted, stretch.delimiter, symmetric);
            }
            None => self.choose_size(id, stretch, c, sizes.len().saturating_sub(1)),
        }
    }

    fn choose_size(&mut self, id: Id, stretch: Stretch, c: u32, size: usize) {
        self.invalidate(id);
        let chars = &stretch.delimiter.schar;
        let schar = chars.get(size.min(chars.len().saturating_sub(1))).copied();
        let item = &mut self.items[id];
        item.variant = self.tree.font.size_variant(c, size);
        item.size = Some(Size::Variant(size));
        item.stretch = Some(Stretch {
            c: Some(schar.filter(|&schar| schar != 0).unwrap_or(c)),
            ..stretch
        });
    }

    /// 拼接而成的字符的尺寸。
    fn assemble(
        &mut self,
        id: Id,
        extent: &[f64],
        wanted: f64,
        delimiter: &Delimiter,
        symmetric: bool,
    ) {
        let mut length = wanted;
        if let Some([extender, ends]) = delimiter.full {
            length = ends + ((length - ends).max(0.0) / extender).ceil() * extender;
        }
        let [h, d, w] = delimiter.extent;
        let params = &self.font().params;
        let (h, d, w) = if delimiter.dir == Direction::Horizontal {
            let [inner_h, inner_d] = delimiter.hd.unwrap_or([h, d]);
            let t = params.extender_factor;
            (
                h * (1.0 - t) + inner_h * t,
                d * (1.0 - t) + inner_d * t,
                length,
            )
        } else {
            let axis = params.axis_height;
            let given = match *extent {
                [h, d] if h + d == length => Some((h, d)),
                _ => None,
            };
            let (total, depth) = match given {
                Some((h, d)) if symmetric => {
                    let total = 2.0 * (h - axis).max(d + axis);
                    (total, total / 2.0 - axis)
                }
                None if symmetric => (length, length / 2.0 - axis),
                Some((h, d)) => (h + d, d),
                None => (length, d * (length / (h + d))),
            };
            (total - depth, depth, w)
        };
        let bbox = &mut self.items[id].bbox;
        (bbox.h, bbox.d, bbox.w) = (h, d, w);
    }
}
