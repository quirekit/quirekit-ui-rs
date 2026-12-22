//! 排版状态的建立与各种元素的尺寸，对应 `output/common/Wrappers`。

use super::{
    Formula, Shape as Drawn, Unsupported,
    bbox::Bbox,
    font::{Direction, Font},
    scripts::Scripts,
    stretch::Stretch,
    table::Table,
    tree::{Id, Kind, Tree},
};
use crate::{geometry::SlotArea, mathml::Element};

/// 一个元素的排版状态，与语义树的节点一一对应。
pub(super) struct Item {
    /// 外层；排版时补出的根号等也有外层，却不在语义树的子元素里。
    pub owner: Option<Id>,
    pub bbox: Bbox,
    /// `bbox` 的宽、高、深已经算好。
    pub computed: bool,
    pub variant: usize,
    pub stretch: Option<Stretch>,
    /// 可伸长字符选中的大小。
    pub size: Option<Size>,
    pub scripts: Option<Box<Scripts>>,
    /// 根号，或斜分式的斜线。
    pub mark: Option<Id>,
    /// 根号要盖住的高度。
    surd_height: f64,
    pub table: Option<Box<Table>>,
    /// `menclose` 的线在上、右、下、左各占的宽度。
    pub borders: [f64; 4],
    /// 多个公式分行时各行的范围与尺寸。
    pub lines: Vec<Line>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Size {
    Variant(usize),
    /// 用部件拼接。
    Assembled,
}

#[derive(Debug, Clone)]
pub(super) struct Line {
    pub children: std::ops::Range<usize>,
    pub bbox: Bbox,
    pub x: f64,
    pub y: f64,
}

pub(super) struct Layout {
    pub tree: Tree,
    pub items: Vec<Item>,
    pub shapes: Vec<Drawn>,
    /// 公式里有数学字体没有的符号。
    pub missing: bool,
    /// 已经画到的槽位；画的时候纵坐标从基线算起。
    pub slots: Vec<SlotArea>,
    /// 正在画的内容属于哪个槽位。
    pub slot: Option<usize>,
}

/// 分式上下的位置。
pub(super) struct Stacked {
    pub up: f64,
    pub down: f64,
}

/// 斜分式的尺寸与位置。
pub(super) struct Bevel {
    height: f64,
    pub overlap: f64,
    pub up: f64,
    pub down: f64,
}

/// `menclose` 的线宽与留白。
pub(super) const THICKNESS: f64 = 0.067;
const PADDING: f64 = 0.2;
/// 空公式的宽与高。
const LEAST: f64 = 0.016;
/// 行与行之间另加的空隙。
const LEADING: f64 = 0.2;

impl Layout {
    pub fn new(math: &Element) -> Self {
        let mut layout = Self {
            tree: Tree::new(math),
            items: Vec::new(),
            shapes: Vec::new(),
            missing: false,
            slots: Vec::new(),
            slot: None,
        };
        layout.build(0, None);
        layout
    }

    pub fn finish(mut self) -> Result<(Formula, Vec<SlotArea>), Unsupported> {
        let bbox = self.bbox(0);
        let stacked = !self.items[self.tree.nodes[0].children[0]].lines.is_empty();
        if stacked && !self.tree.display(0) {
            return Err(Unsupported);
        }
        self.draw_root();
        if self.missing {
            return Err(Unsupported);
        }
        for slot in &mut self.slots {
            let areas = std::iter::once(&mut slot.area).chain(&mut slot.children);
            areas.for_each(|area| area.top += bbox.h);
        }
        let formula = Formula {
            width: bbox.w.max(LEAST),
            height: (bbox.h + bbox.d).max(LEAST),
            baseline: bbox.h,
            shapes: self.shapes,
        };
        Ok((formula, self.slots))
    }

    pub fn font(&self) -> &'static Font {
        self.tree.font
    }

    pub fn kind(&self, id: Id) -> Kind {
        self.tree.nodes[id].kind
    }

    pub fn child(&self, id: Id, index: usize) -> Id {
        self.tree.nodes[id].children[index]
    }

    pub fn build(&mut self, id: Id, owner: Option<Id>) {
        let mut bbox = Bbox::zero();
        let outer = owner.map_or(1.0, |owner| self.items[owner].bbox.scale);
        bbox.scale = if self.tree.nodes[id].inferred {
            outer
        } else {
            std::f64::consts::FRAC_1_SQRT_2.powi(self.tree.level(id).min(2) as i32)
        };
        bbox.rscale = bbox.scale / outer;
        let item = Item {
            owner,
            bbox,
            computed: false,
            variant: self.variant(id),
            stretch: None,
            size: None,
            scripts: None,
            mark: None,
            surd_height: 0.0,
            table: None,
            borders: [0.0; 4],
            lines: Vec::new(),
        };
        while self.items.len() <= id {
            self.items.push(Item {
                owner: None,
                scripts: None,
                table: None,
                lines: Vec::new(),
                ..item
            });
        }
        self.items[id] = item;
        self.space(id);
        for child in self.tree.nodes[id].children.clone() {
            self.build(child, Some(id));
        }
        match self.kind(id) {
            Kind::Row => self.stretch_row(id),
            Kind::Fraction if self.tree.nodes[id].flag("bevelled") == Some(true) => {
                let height = self.bevel(id).height;
                let mark = self.create_operator(id, "/");
                self.tree.set_attribute(mark, "symmetric", "true");
                self.can_stretch(mark, Direction::Vertical);
                self.stretch_to(mark, &[height], true);
                self.items[id].mark = Some(mark);
            }
            Kind::Sqrt | Kind::Root => {
                let mark = self.create_operator(id, "√");
                self.items[id].mark = Some(mark);
                self.can_stretch(mark, Direction::Vertical);
                let params = &self.font().params;
                let base = self.bbox(self.child(id, 0));
                let height = base.h
                    + base.d
                    + params.rule_thickness
                    + params.surd_height
                    + self.surd_gap(id) / 4.0;
                self.items[id].surd_height = height;
                self.stretch_to(mark, &[height - base.d, base.d], true);
            }
            Kind::Enclose => self.items[id].borders = self.enclose(id),
            Kind::Table => self.build_table(id),
            _ => self.build_scripts(id),
        }
    }

    fn create_operator(&mut self, owner: Id, text: &str) -> Id {
        let id = self.tree.create_operator(owner, text);
        self.build(id, Some(owner));
        id
    }

    fn variant(&self, id: Id) -> usize {
        let node = &self.tree.nodes[id];
        let named = |name| self.font().variant(name).unwrap_or(0);
        if node.kind == Kind::Operator {
            if self.tree.operator_flag(id, "largeop") {
                return named(if self.tree.display(id) {
                    "-largeop"
                } else {
                    "-smallop"
                });
            }
            if self.tree.explicit_variant(id).is_none() && node.pseudo_script == Some(false) {
                return named("-tex-variant");
            }
        }
        self.tree.variant(id).unwrap_or(0)
    }

    /// 左右的间距。
    fn space(&mut self, id: Id) {
        if !self.tree.has_spacing(id) {
            self.items[id].bbox.l = self.tree.spacing(id);
            return;
        }
        let parent = self.tree.nodes[id].parent;
        if parent.is_some_and(|parent| self.tree.is_embellished(parent)) {
            return;
        }
        let operator = self.tree.core_operator(id);
        let outer = self.tree.core_parent(operator);
        let Some(row) = self.tree.nodes[outer].parent else {
            return;
        };
        let siblings = &self.tree.nodes[row].children;
        if self.kind(row) != Kind::Row || siblings.len() == 1 {
            return;
        }
        let Some(index) = siblings.iter().position(|&child| child == outer) else {
            return;
        };
        let previous = index.checked_sub(1).map(|index| siblings[index]);
        let node = &self.tree.nodes[operator];
        let script = self.tree.level(operator) > 0;
        let side = |name, default: f64| match node.attribute(name) {
            Some(length) => parse_length(length).max(0.0),
            None if node.pseudo_script == Some(true) => 0.0,
            None if !node.in_dictionary => f64::from(if script { 2 } else { 5 }) / 18.0,
            None if script && default < 2.0 => 0.0,
            None if script => 2.0 / 18.0,
            None => default / 18.0,
        };
        let (mut left, right) = (
            side("lspace", node.operator.0),
            side("rspace", node.operator.1),
        );
        if let Some(previous) = previous.filter(|&previous| self.tree.is_embellished(previous)) {
            left = (left - self.bbox(previous).r).max(0.0);
        }
        self.items[id].bbox.l = left;
        self.items[id].bbox.r = right;
    }

    pub fn bbox(&mut self, id: Id) -> Bbox {
        if !self.items[id].computed {
            let bbox = self.measure(id, self.items[id].bbox);
            self.items[id].bbox = bbox;
            self.items[id].computed = true;
        }
        self.items[id].bbox
    }

    /// 尺寸，不留作以后使用，供之后还会伸长的字符使用。
    pub fn provisional_bbox(&mut self, id: Id) -> Bbox {
        if self.items[id].computed {
            return self.items[id].bbox;
        }
        let Bbox { scale, rscale, .. } = self.items[id].bbox;
        let bbox = self.measure(id, Bbox::zero());
        Bbox {
            scale,
            rscale,
            ..bbox
        }
    }

    /// 内容变了，连同外层一起重新计算；单元格以外的部分由表格负责。
    pub fn invalidate(&mut self, id: Id) {
        let mut next = Some(id);
        while let Some(id) = next {
            if !self.items[id].computed {
                break;
            }
            self.items[id].computed = false;
            next = self.items[id].owner.filter(|_| self.kind(id) != Kind::Cell);
        }
    }

    fn measure(&mut self, id: Id, mut bbox: Bbox) -> Bbox {
        match self.kind(id) {
            Kind::Operator => self.measure_operator(id, &mut bbox),
            Kind::Identifier => {
                let text = self.measure_text(id);
                self.adopt_text(&mut bbox, &text);
            }
            Kind::Number | Kind::Text => {
                let text = self.measure_text(id);
                (bbox.h, bbox.d, bbox.w) = (text.h, text.d, text.w);
            }
            Kind::Space => {
                let width = self.tree.nodes[id].attribute("width");
                (bbox.h, bbox.d, bbox.w) = (0.0, 0.0, width.map_or(0.0, parse_length));
            }
            Kind::Fraction => self.measure_fraction(id, &mut bbox),
            Kind::Sqrt | Kind::Root => self.measure_root(id, &mut bbox),
            Kind::Sub
            | Kind::Sup
            | Kind::SubSup
            | Kind::Under
            | Kind::Over
            | Kind::UnderOver
            | Kind::Multiscripts => self.measure_scripts(id, &mut bbox),
            Kind::Padded => {
                let content = self.bbox(self.child(id, 0));
                let node = &self.tree.nodes[id];
                let size = |name, own| node.attribute(name).map_or(own, parse_length);
                bbox.w = size("width", content.w);
                bbox.h = size("height", content.h);
                bbox.d = size("depth", content.d);
            }
            Kind::Enclose => {
                let [top, right, bottom, left] = self.items[id].borders;
                let content = self.bbox(self.child(id, 0));
                (bbox.h, bbox.d, bbox.w) = (0.0, 0.0, 0.0);
                bbox.combine(&content, left, 0.0);
                bbox.h += top;
                bbox.d += bottom;
                bbox.w += right;
            }
            Kind::Table => self.measure_table(id, &mut bbox),
            _ => {
                bbox.clear();
                for child in self.tree.nodes[id].children.clone() {
                    bbox.append(&self.bbox(child));
                }
                bbox.clean();
                if self.kind(id) == Kind::Row {
                    self.break_lines(id, &mut bbox);
                }
            }
        }
        bbox
    }

    /// 一段里有几个公式时各占一行，居中对齐。
    fn break_lines(&mut self, id: Id, bbox: &mut Bbox) {
        let children = self.tree.nodes[id].children.clone();
        let newline = |layout: &Self, child: Id| {
            layout.tree.nodes[child].attribute("linebreak") == Some("newline")
        };
        if !children.iter().any(|&child| newline(self, child)) {
            return;
        }
        let blank = Bbox {
            h: 0.75,
            d: 0.25,
            ..Bbox::zero()
        };
        let mut lines = Vec::new();
        let mut start = 0;
        for end in 0..=children.len() {
            if end < children.len() && !newline(self, children[end]) {
                continue;
            }
            let mut line = blank;
            for (index, &child) in children[start..end].iter().enumerate() {
                let mut child = self.bbox(child);
                if start > 0 && index == 0 {
                    child.l = 0.0;
                }
                line.append(&child);
            }
            lines.push(Line {
                children: start..end,
                bbox: line,
                x: 0.0,
                y: 0.0,
            });
            start = end + 1;
        }
        bbox.clear();
        let mut y = 0.0;
        for index in 0..lines.len() {
            let next = lines.get(index + 1).map_or(0.0, |line| line.bbox.h);
            let line = &mut lines[index];
            line.y = y;
            bbox.combine(&line.bbox, 0.0, y);
            y -= line.bbox.d.max(0.25) + LEADING + next.max(0.75);
        }
        for line in &mut lines {
            line.x = (bbox.w - line.bbox.w) / 2.0;
        }
        self.items[id].lines = lines;
    }

    /// 要画的字符；可伸长字符选中大小后可能换成另一个。
    pub fn characters(&self, id: Id) -> Vec<u32> {
        let (node, item, font) = (&self.tree.nodes[id], &self.items[id], self.font());
        if let Some(c) = item.stretch.as_ref().and_then(|stretch| stretch.c) {
            return vec![c];
        }
        let mut chars: Vec<u32> = node
            .text
            .chars()
            .map(|c| font.remapped(item.variant, c.into()))
            .collect();
        let minus = font.remapped(item.variant, '−'.into());
        match node.kind {
            Kind::Number => {
                if let Some(first) = chars.first_mut().filter(|c| **c == u32::from('-')) {
                    *first = minus;
                }
            }
            Kind::Operator => {
                let primes: Option<Vec<u32>> = node.text.chars().map(prime).collect();
                if let Some(primes) = primes.filter(|primes| !primes.is_empty()) {
                    return primes;
                }
                if let [c] = chars[..] {
                    let accent = self
                        .tree
                        .is_accent_mark(id)
                        .then(|| font.accent(c))
                        .flatten();
                    if let Some(accent) = accent {
                        let remap = |c: char| font.remapped(item.variant, c.into());
                        chars = accent.chars().map(remap).collect();
                    } else if c == u32::from('-') && !self.tree.is_accent_mark(id) {
                        chars = vec![minus];
                    }
                }
            }
            _ => {}
        }
        chars
    }

    /// 文字本身的尺寸。
    pub fn measure_text(&self, id: Id) -> Bbox {
        let variant = self.items[id].variant;
        let chars = self.characters(id);
        let mut bbox = Bbox::empty();
        let mut add = |w: f64, h: f64, d: f64| {
            bbox.w += w;
            bbox.h = bbox.h.max(h);
            bbox.d = bbox.d.max(d);
        };
        let (mut ic, mut sk, mut dx) = (0.0, 0.0, 0.0);
        for (index, &c) in chars.iter().enumerate() {
            let Some(glyph) = self.font().glyph(variant, c) else {
                add(fallback_width(c), 0.75, 0.2);
                continue;
            };
            add(glyph.width, glyph.height, glyph.depth);
            (ic, sk, dx) = (glyph.italic, glyph.skew, glyph.shift);
            if glyph.outer != 0.0 && index + 1 == chars.len() && !self.joins_next(id) {
                ic = glyph.outer;
            }
        }
        bbox.ic = ic;
        bbox.sk = if chars.len() > 1 { 0.0 } else { sk };
        bbox.dx = dx;
        bbox.clean();
        bbox
    }

    /// 后面紧接同一字体的文字。
    fn joins_next(&self, id: Id) -> bool {
        let Some(owner) = self.items[id]
            .owner
            .filter(|&row| self.kind(row) == Kind::Row)
        else {
            return false;
        };
        let siblings = &self.tree.nodes[owner].children;
        let Some(index) = siblings.iter().position(|&child| child == id) else {
            return false;
        };
        let mut rest = siblings[index + 1..].iter().copied();
        let mut next = rest.next();
        let times = |id: Id| {
            let node = &self.tree.nodes[id];
            node.kind == Kind::Operator && node.text == "\u{2062}"
        };
        if next.is_some_and(times) {
            next = rest.next();
        }
        next.is_some_and(|next| {
            self.kind(next).is_token()
                && self.tree.variant(next).unwrap_or(0) == self.items[id].variant
        })
    }

    /// 把文字的尺寸与修正值用作元素的尺寸。
    pub fn adopt_text(&self, bbox: &mut Bbox, text: &Bbox) {
        (bbox.h, bbox.d, bbox.w) = (text.h, text.d, text.w);
        for (own, text) in [(&mut bbox.sk, text.sk), (&mut bbox.dx, text.dx)] {
            if text != 0.0 {
                *own = text;
            }
        }
        if text.ic != 0.0 {
            bbox.ic = text.ic;
            bbox.w += text.ic;
        }
    }

    fn is_display_fraction(&self, id: Id) -> bool {
        self.tree.display(id) && self.tree.level(id) == 0
    }

    pub fn has_rule(&self, id: Id) -> bool {
        self.tree.nodes[id].attribute("linethickness") != Some("0")
    }

    /// 分子、分母相对基线的位置。
    pub fn fraction_shifts(&mut self, id: Id) -> Stacked {
        let display = self.is_display_fraction(id);
        let (top, bottom) = (self.bbox(self.child(id, 0)), self.bbox(self.child(id, 1)));
        let params = &self.font().params;
        if self.has_rule(id) {
            let axis = params.axis_height;
            let gap = if display { 3.5 } else { 1.5 } * params.rule_thickness;
            let (up, down) = if display {
                (params.num1, params.denom1)
            } else {
                (params.num2, params.denom2)
            };
            return Stacked {
                up: axis + gap + (top.d * top.rscale).max(up - axis - gap),
                down: gap - axis + (bottom.h * bottom.rscale).max(down + axis - gap),
            };
        }
        let (mut up, mut down) = if display {
            (params.num1, params.denom1)
        } else {
            (params.num3, params.denom2)
        };
        let least = if display { 7.0 } else { 3.0 } * params.rule_thickness;
        let gap = up - top.d * top.scale - (bottom.h * bottom.scale - down);
        if gap < least {
            up += (least - gap) / 2.0;
            down += (least - gap) / 2.0;
        }
        Stacked { up, down }
    }

    /// 斜分式两部分的位置与斜线的高度。
    pub fn bevel(&mut self, id: Id) -> Bevel {
        let (top, bottom) = (self.bbox(self.child(id, 0)), self.bbox(self.child(id, 1)));
        let overlap = if self.is_display_fraction(id) {
            0.4
        } else {
            0.15
        };
        let axis = self.font().params.axis_height;
        let extent = |bbox: &Bbox| bbox.scale * (bbox.h + bbox.d);
        let middle = |bbox: &Bbox| bbox.scale * (bbox.d - bbox.h) / 2.0 + axis;
        Bevel {
            height: extent(&top).max(extent(&bottom)) + 2.0 * overlap,
            overlap,
            up: middle(&top) + overlap,
            down: middle(&bottom) - overlap,
        }
    }

    fn measure_fraction(&mut self, id: Id, bbox: &mut Bbox) {
        let (top, bottom) = (self.bbox(self.child(id, 0)), self.bbox(self.child(id, 1)));
        bbox.clear();
        if let Some(mark) = self.items[id].mark {
            let bevel = self.bevel(id);
            let slash = self.bbox(mark);
            bbox.combine(&top, 0.0, bevel.up);
            bbox.combine(&slash, bbox.w - bevel.overlap / 2.0, 0.0);
            bbox.combine(&bottom, bbox.w - bevel.overlap / 2.0, bevel.down);
        } else {
            let shifts = self.fraction_shifts(id);
            bbox.combine(&top, 0.0, shifts.up);
            bbox.combine(&bottom, 0.0, -shifts.down);
            bbox.w += 2.0 * self.font().params.nulldelimiterspace;
            if self.has_rule(id) {
                bbox.w += 0.2;
            }
        }
        bbox.clean();
    }

    fn surd_gap(&self, id: Id) -> f64 {
        let params = &self.font().params;
        if self.tree.display(id) {
            params.x_height
        } else {
            params.rule_thickness
        }
    }

    /// 根号横线与内容之间的空隙。
    pub fn root_gap(&mut self, id: Id) -> f64 {
        let surd = self.surd(id);
        let params = &self.font().params;
        let gap = self.surd_gap(id);
        let extent = surd.h + surd.d;
        let wanted = self.items[id].surd_height;
        if extent > wanted {
            (extent - (wanted - params.rule_thickness - params.surd_height - gap / 2.0)) / 2.0
        } else {
            params.surd_height + gap / 4.0
        }
    }

    pub fn surd(&mut self, id: Id) -> Bbox {
        let mark = self.items[id].mark.expect("根式建立时已有根号");
        self.bbox(mark)
    }

    /// 根号的起点，以及次数的纵横位置；`top` 是根号顶端的高度。
    pub fn degree_position(&mut self, id: Id, top: f64) -> [f64; 3] {
        if self.kind(id) != Kind::Root {
            return [0.0; 3];
        }
        let surd = self.surd(id);
        let degree = self.bbox(self.child(id, 1));
        let mark = self.items[id].mark.expect("根式建立时已有根号");
        let assembled = self.items[mark].size == Some(Size::Assembled);
        let offset = if assembled { 0.5 } else { 0.6 } * surd.w;
        let width = degree.w.max(offset / degree.rscale);
        let extent = surd.h + surd.d;
        let rise = if assembled { 1.9 } else { 0.55 * extent } - (extent - top);
        [
            width * degree.rscale - offset,
            rise + (degree.d * degree.rscale).max(0.0),
            (width - degree.w).max(0.0) * degree.rscale,
        ]
    }

    fn measure_root(&mut self, id: Id, bbox: &mut Bbox) {
        let surd = self.surd(id);
        let base = self.bbox(self.child(id, 0)).bare();
        let params = &self.font().params;
        let top = base.h + self.root_gap(id) + params.rule_thickness;
        let [x, rise, _] = self.degree_position(id, top);
        bbox.clear();
        bbox.h = top + params.surd_height;
        if self.kind(id) == Kind::Root {
            let degree = self.bbox(self.child(id, 1));
            bbox.combine(&degree, 0.0, rise);
        }
        bbox.combine(&surd, x, top - surd.h);
        bbox.combine(&base, x + surd.w, 0.0);
        bbox.clean();
    }

    fn enclose(&self, id: Id) -> [f64; 4] {
        let mut borders = [0.0_f64; 4];
        let both = PADDING + THICKNESS;
        for name in self.tree.nodes[id].notations() {
            let sides = match name {
                "top" => [both, 0.0, 0.0, 0.0],
                "right" => [0.0, both, 0.0, 0.0],
                "bottom" => [0.0, 0.0, both, 0.0],
                "left" => [0.0, 0.0, 0.0, both],
                "horizontalstrike" => [0.0, PADDING, 0.0, PADDING],
                "verticalstrike" => [PADDING, 0.0, PADDING, 0.0],
                _ => [both; 4],
            };
            for (border, side) in borders.iter_mut().zip(sides) {
                *border = border.max(side);
            }
        }
        borders
    }

    fn measure_operator(&mut self, id: Id, bbox: &mut Bbox) {
        let stretchy = self.items[id].stretch.is_some();
        if stretchy && self.items[id].size.is_none() {
            self.stretch_to(id, &[0.0], false);
        }
        let assembled = stretchy && self.items[id].size == Some(Size::Assembled);
        if assembled {
            let own = self.items[id].bbox;
            (bbox.h, bbox.d, bbox.w) = (own.h, own.d, own.w);
        } else {
            let text = self.measure_text(id);
            self.adopt_text(bbox, &text);
        }
        if self.is_centered(id) {
            let shift = self.center_shift(bbox);
            bbox.h += shift;
            bbox.d -= shift;
        }
        if self.tree.nodes[id].accent == Some(true) && !assembled {
            bbox.w = 0.0;
        }
    }

    /// 上下对称于分数线高度的运算符。
    pub fn is_centered(&self, id: Id) -> bool {
        let horizontal = self.items[id]
            .stretch
            .as_ref()
            .is_some_and(|stretch| stretch.delimiter.dir == Direction::Horizontal);
        self.tree.operator_flag(id, "symmetric") && !horizontal
    }

    pub fn center_shift(&self, bbox: &Bbox) -> f64 {
        (bbox.h + bbox.d) / 2.0 + self.font().params.axis_height - bbox.h
    }
}

/// `em` 为单位的长度。
pub(super) fn parse_length(length: &str) -> f64 {
    length.trim_end_matches("em").parse().unwrap_or(0.0)
}

/// 数学字体没有的字符排版时占的宽度：全角字符一个 em，其余 0.6 个。
pub(super) fn fallback_width(c: u32) -> f64 {
    let wide = matches!(
        c,
        0x1100..=0x115F
            | 0x2329
            | 0x232A
            | 0x2E80..=0x303E
            | 0x3040..=0x3247
            | 0x3250..=0x4DBF
            | 0x4E00..=0xA4C6
            | 0xA960..=0xA97C
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE10..=0xFE19
            | 0xFE30..=0xFE6B
            | 0xFF01..=0xFF60
            | 0xFFE0..=0xFFE6
            | 0x1B000..=0x1B001
            | 0x1F200..=0x1F251
            | 0x20000..=0x3FFFD
    );
    if wide { 1.0 } else { 0.6 }
}

/// 用引号输入的撇号对应的字符。
fn prime(c: char) -> Option<u32> {
    Some(match c {
        '\'' | '\u{2019}' | '\u{201A}' => 0x2032,
        '"' | '\u{201D}' | '\u{201E}' => 0x2033,
        '\u{2018}' | '\u{201B}' => 0x2035,
        '\u{201C}' | '\u{201F}' => 0x2036,
        _ => return None,
    })
}
