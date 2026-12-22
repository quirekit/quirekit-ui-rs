//! 按算好的尺寸写出字形与线条，对应 `output/svg/Wrappers`。

use super::{
    Rect, Shape as Drawn,
    build::{Layout, Size, THICKNESS, fallback_width},
    font::{Direction, Shape},
    table::LINE,
    tree::{Id, Kind},
};
use crate::{
    geometry::{Area, SlotArea},
    mathml::{BOUNDARY, CHILD, PLACEHOLDER, SLOT},
};

/// 拼接时重复的部件伸进两端的长度，避免露出接缝。
const OVERLAP: f64 = 0.07;
/// 替代文字的字号。
const FALLBACK_SIZE: f64 = 0.884;

/// 一个部分的原点与字号。
#[derive(Debug, Clone, Copy)]
struct Frame {
    x: f64,
    y: f64,
    scale: f64,
}

impl Frame {
    fn at(self, x: f64, y: f64) -> Self {
        Self {
            x: self.x + x * self.scale,
            y: self.y + y * self.scale,
            ..self
        }
    }

    fn scaled(self, scale: f64) -> Self {
        Self {
            scale: self.scale * scale,
            ..self
        }
    }

    fn rect(self, x: f64, y: f64, width: f64, height: f64) -> Rect {
        Rect {
            x: self.x + x * self.scale,
            y: self.y + y * self.scale,
            width: width * self.scale,
            height: height * self.scale,
        }
    }
}

impl Layout {
    pub fn draw_root(&mut self) {
        self.draw(
            0,
            Frame {
                x: 0.0,
                y: 0.0,
                scale: 1.0,
            },
        );
    }

    fn line(&mut self, frame: Frame, from: [f64; 2], to: [f64; 2], thickness: f64) {
        let place = |[x, y]: [f64; 2]| {
            let frame = frame.at(x, y);
            [frame.x, frame.y]
        };
        self.shapes.push(Drawn::Line {
            from: place(from),
            to: place(to),
            thickness: thickness * frame.scale,
        });
    }

    /// 把一个部分画在外层坐标 `outer` 处。
    fn draw(&mut self, id: Id, outer: Frame) {
        let slot = self.slot;
        self.record(id, outer);
        self.draw_content(id, outer);
        self.slot = slot;
    }

    /// 记下槽位、成分和光标位置在哪里。
    fn record(&mut self, id: Id, outer: Frame) {
        let node = &self.tree.nodes[id];
        let Some((name, value)) = node.attributes.first() else {
            return;
        };
        let (name, value) = (*name, value.clone());
        if ![SLOT, CHILD, BOUNDARY, PLACEHOLDER].contains(&name) {
            return;
        }
        let bbox = self.bbox(id);
        let rect = outer
            .scaled(bbox.rscale)
            .rect(0.0, -bbox.d, bbox.w, bbox.h + bbox.d);
        // 负的空白占的范围在它左边。
        let area = Area {
            left: rect.x.min(rect.x + rect.width),
            top: -(rect.y + rect.height),
            width: rect.width.abs(),
            height: rect.height,
        };
        if name == SLOT {
            self.slot = Some(self.slots.len());
            self.slots.push(SlotArea {
                id: value,
                area,
                children: Vec::new(),
                boundaries: Vec::new(),
                empty_center: None,
                parent: None,
            });
        } else if let Some(slot) = self.slot {
            let slot = &mut self.slots[slot];
            match name {
                CHILD => slot.children.push(area),
                BOUNDARY => slot.boundaries.push(area.left),
                _ => slot.empty_center = Some(area.left + area.width / 2.0),
            }
        }
    }

    fn draw_content(&mut self, id: Id, outer: Frame) {
        let bbox = self.bbox(id);
        let frame = outer.scaled(bbox.rscale);
        let children = self.tree.nodes[id].children.clone();
        match self.kind(id) {
            Kind::Operator => self.draw_operator(id, outer),
            Kind::Identifier | Kind::Number | Kind::Text => {
                let in_text = self.kind(id) == Kind::Text;
                let chars = self.characters(id);
                self.draw_characters(&chars, self.items[id].variant, frame, in_text);
            }
            Kind::Space | Kind::Phantom | Kind::Prescripts | Kind::Missing => {}
            Kind::Style if self.tree.nodes[id].attribute("mathcolor") == Some("transparent") => {
                // 看不见的内容仍占位置，也能把光标放进去。
                let (count, missing) = (self.shapes.len(), self.missing);
                self.draw(children[0], frame);
                self.shapes.truncate(count);
                self.missing = missing;
            }
            Kind::Row if !self.items[id].lines.is_empty() => {
                for line in self.items[id].lines.clone() {
                    let mut x = line.x;
                    for index in line.children {
                        let child = children[index];
                        let bbox = self.bbox(child);
                        let left = if x == line.x && line.y != 0.0 {
                            0.0
                        } else {
                            bbox.l
                        };
                        x += left * bbox.rscale;
                        self.draw(child, frame.at(x, line.y));
                        x += (bbox.w + bbox.r) * bbox.rscale;
                    }
                }
            }
            Kind::Fraction => self.draw_fraction(id, frame),
            Kind::Sqrt | Kind::Root => self.draw_root_sign(id, frame),
            Kind::Multiscripts => {
                let [down, up] = self.prescript_shifts(id);
                let mut x = self.font().params.scriptspace;
                let start = x;
                for pair in children[2..].chunks(2) {
                    let boxes = [self.bbox(pair[0]), self.bbox(pair[1])].map(|b| b.w * b.rscale);
                    let width = boxes[0].max(boxes[1]);
                    self.draw(pair[0], frame.at(x + width - boxes[0], -down));
                    self.draw(pair[1], frame.at(x + width - boxes[1], up));
                    x += width;
                }
                self.draw(children[0], frame.at(start + self.prescript_width(id), 0.0));
            }
            kind if kind.is_limits() && !self.has_side_limits(id) => {
                let limits = self.limits(id);
                self.draw(children[0], frame.at(limits.base, 0.0));
                if let Some([x, y]) = limits.under {
                    self.draw(children[1], frame.at(x, y));
                }
                if let Some([x, y]) = limits.over {
                    let over = children[if kind == Kind::UnderOver { 2 } else { 1 }];
                    self.draw(over, frame.at(x, y));
                }
            }
            kind if kind.is_limits() || matches!(kind, Kind::Sub | Kind::Sup | Kind::SubSup) => {
                self.draw(children[0], frame);
                for (script, [x, y]) in self.script_positions(id) {
                    self.draw(script, frame.at(x, y));
                }
            }
            Kind::Enclose => self.draw_enclosure(id, frame),
            Kind::Table => self.draw_table(id, frame),
            _ => {
                let mut x = 0.0;
                for child in children {
                    let bbox = self.bbox(child);
                    self.draw(child, frame.at(x + bbox.l * bbox.rscale, 0.0));
                    x += bbox.full_width();
                }
            }
        }
    }

    /// 画一串字符，返回总宽度；数学字体没有的字符连成一段文字。
    fn draw_characters(
        &mut self,
        chars: &[u32],
        variant: usize,
        frame: Frame,
        in_text: bool,
    ) -> f64 {
        let mut x = 0.0;
        let mut fallback = String::new();
        let mut fallback_start = 0.0;
        for &c in chars {
            let Some(glyph) = self.font().glyph(variant, c) else {
                if fallback.is_empty() {
                    fallback_start = x;
                }
                fallback.extend(char::from_u32(c));
                x += fallback_width(c);
                continue;
            };
            let text = std::mem::take(&mut fallback);
            self.draw_fallback(text, variant, frame.at(fallback_start, 0.0), in_text);
            let place = frame.at(x, 0.0);
            match &glyph.shape {
                Shape::Outline(glyph) => self.shapes.push(Drawn::Glyph {
                    glyph: *glyph,
                    at: [place.x, place.y],
                    scale: [place.scale; 2],
                    clip: None,
                }),
                Shape::Characters(chars) => {
                    let remap = |&c: &u32| self.font().remapped(variant, c);
                    let chars: Vec<_> = chars.iter().map(remap).collect();
                    x += self.draw_characters(&chars, variant, place, in_text);
                    continue;
                }
                Shape::Blank | Shape::Remap(_) => {}
            }
            x += glyph.width;
        }
        self.draw_fallback(fallback, variant, frame.at(fallback_start, 0.0), in_text);
        x
    }

    fn draw_fallback(&mut self, text: String, variant: usize, frame: Frame, in_text: bool) {
        if text.is_empty() {
            return;
        }
        self.missing |= !in_text;
        let (bold, italic) = self.font().fallback_style(variant);
        let width: f64 = text.chars().map(|c| fallback_width(c.into())).sum();
        self.shapes.push(Drawn::Text {
            text,
            at: [frame.x, frame.y],
            size: FALLBACK_SIZE * frame.scale,
            width: width * frame.scale,
            bold,
            italic,
        });
    }

    fn draw_operator(&mut self, id: Id, outer: Frame) {
        let frame = outer.scaled(self.items[id].bbox.rscale);
        if self.items[id].size == Some(Size::Assembled) {
            return self.draw_assembled(id, frame);
        }
        let text = self.measure_text(id);
        let mut own = text;
        self.adopt_text(&mut own, &text);
        let up = if self.is_centered(id) || self.tree.operator_flag(id, "largeop") {
            self.center_shift(&text)
        } else {
            0.0
        };
        let left = if self.tree.nodes[id].accent == Some(true) {
            -own.w / 2.0
        } else {
            0.0
        };
        // 与网页版一致：有偏移时不再缩小到自己的字号。
        let shifted = up.abs() >= 5e-5 || left.abs() >= 5e-5;
        let frame = if shifted { outer.at(left, up) } else { frame };
        let chars = self.characters(id);
        self.draw_characters(&chars, self.items[id].variant, frame, false);
    }

    /// 用部件拼出长括号、长箭头。
    fn draw_assembled(&mut self, id: Id, frame: Frame) {
        let bbox = self.bbox(id);
        let stretch = self.items[id].stretch.expect("拼接的字符有伸长数据");
        let own = self.tree.nodes[id].text.chars().next().map_or(0, u32::from);
        // 部件的字体按整个字符查，不按部件查。
        let whole = stretch.c.unwrap_or(own);
        let parts = &stretch.delimiter.stretch;
        let font = self.font();
        let part = |index: usize| {
            let c = *parts.get(index).filter(|c| **c != 0)?;
            let variant = font.stretch_variant(whole, index);
            Some((c, variant, font.glyph(variant, c)?))
        };
        let (start, extender, end, middle) = (part(0), part(1), part(2), part(3));
        if stretch.delimiter.dir == Direction::Vertical {
            let center = |width: f64| (bbox.w - width) / 2.0;
            let mut put = |part: Option<(u32, usize, &super::font::Glyph)>,
                           y: &dyn Fn(f64, f64) -> f64| {
                let Some((c, variant, glyph)) = part else {
                    return 0.0;
                };
                let place = frame.at(center(glyph.width), y(glyph.height, glyph.depth));
                self.draw_characters(&[c], variant, place, true);
                glyph.height + glyph.depth
            };
            let top = put(start, &|h, _| bbox.h - h);
            let bottom = put(end, &|_, d| d - bbox.d);
            let axis = font.params.axis_height;
            put(middle, &|h, d| (d - h) / 2.0 + axis);
            let spans = match middle {
                Some((_, _, glyph)) => {
                    let half = (glyph.height + glyph.depth) / 2.0;
                    vec![
                        (axis + half, bbox.h, 0.0, top),
                        (-bbox.d, axis - half, bottom, 0.0),
                    ]
                }
                None if parts.len() == 4 => {
                    vec![(0.0, bbox.h, 0.0, top), (-bbox.d, 0.0, bottom, 0.0)]
                }
                None => vec![(-bbox.d, bbox.h, bottom, top)],
            };
            let Some((_, _, glyph)) = extender else {
                return;
            };
            for (low, high, below, above) in spans {
                let low = low + (below - OVERLAP).max(0.0);
                let length = high - (above - OVERLAP).max(0.0) - low;
                if length <= 0.0 {
                    continue;
                }
                let scale = 1.5 * length / (glyph.height + glyph.depth);
                let hidden = (scale * (glyph.height - glyph.depth) - length) / 2.0;
                let x = center(glyph.width);
                self.draw_extender(
                    &glyph.shape,
                    frame.at(x, low - hidden),
                    [1.0, scale],
                    frame.rect(x, low, glyph.width, length),
                );
            }
        } else {
            let mut put = |part: Option<(u32, usize, &super::font::Glyph)>,
                           x: &dyn Fn(f64) -> f64| {
                let Some((c, variant, glyph)) = part else {
                    return 0.0;
                };
                self.draw_characters(&[c], variant, frame.at(x(glyph.width), 0.0), true)
            };
            let left = put(start, &|_| 0.0);
            let right = put(end, &|w| bbox.w - w);
            put(middle, &|w| (bbox.w - w) / 2.0);
            let half = bbox.w / 2.0;
            let spans = if parts.len() == 4 {
                let own = middle.map_or(half * 2.0, |(_, _, glyph)| glyph.width);
                vec![
                    (0.0, half, left, own / 2.0),
                    (half, bbox.w, own / 2.0, right),
                ]
            } else {
                vec![(0.0, bbox.w, left, right)]
            };
            let Some((_, _, glyph)) = extender else {
                return;
            };
            for (from, to, left, right) in spans {
                let from = from + (left - OVERLAP).max(0.0);
                let length = to - (right - OVERLAP).max(0.0) - from;
                if length <= 0.0 {
                    continue;
                }
                let scale = 1.5 * length / glyph.width;
                let hidden = (scale * glyph.width - length) / 2.0;
                let bottom = -(glyph.depth + OVERLAP);
                let height = glyph.height + glyph.depth + 2.0 * OVERLAP;
                self.draw_extender(
                    &glyph.shape,
                    frame.at(from - hidden, 0.0),
                    [scale, 1.0],
                    frame.rect(from, bottom, length, height),
                );
            }
        }
    }

    fn draw_extender(&mut self, shape: &Shape, frame: Frame, scale: [f64; 2], clip: Rect) {
        if let Shape::Outline(glyph) = shape {
            self.shapes.push(Drawn::Glyph {
                glyph: *glyph,
                at: [frame.x, frame.y],
                scale: scale.map(|scale| scale * frame.scale),
                clip: Some(clip),
            });
        }
    }

    fn draw_fraction(&mut self, id: Id, frame: Frame) {
        let (top, bottom) = (self.child(id, 0), self.child(id, 1));
        let (above, below) = (self.bbox(top), self.bbox(bottom));
        if let Some(mark) = self.items[id].mark {
            let bevel = self.bevel(id);
            let width = above.full_width();
            let slash = self.bbox(mark);
            self.draw(top, frame.at(above.l * above.rscale, bevel.up));
            self.draw(mark, frame.at(width - bevel.overlap / 2.0, 0.0));
            let x = width + slash.w + below.l * below.rscale - bevel.overlap;
            self.draw(bottom, frame.at(x, bevel.down));
            return;
        }
        let params = &self.font().params;
        let shifts = self.fraction_shifts(id);
        let width = above.full_width().max(below.full_width());
        let ruled = self.has_rule(id);
        let overhang = if ruled { 0.1 } else { 0.0 };
        let start = overhang + params.nulldelimiterspace;
        let center = |width_of: f64| (width - width_of) / 2.0 + start;
        self.draw(top, frame.at(center(above.w * above.rscale), shifts.up));
        self.draw(
            bottom,
            frame.at(center(below.w * below.rscale), -shifts.down),
        );
        if ruled {
            let rule = params.rule_thickness;
            let y = params.axis_height - rule / 2.0;
            let rect = frame.rect(params.nulldelimiterspace, y, width + 2.0 * overhang, rule);
            self.shapes.push(Drawn::Rect(rect));
        }
    }

    fn draw_root_sign(&mut self, id: Id, frame: Frame) {
        let base = self.child(id, 0);
        let content = self.bbox(base);
        let surd = self.surd(id);
        let mark = self.items[id].mark.expect("根式建立时已有根号");
        let rule = self.font().params.surd_height * self.items[id].bbox.scale;
        let top = content.h + self.root_gap(id) + rule;
        let [x, rise, inset] = self.degree_position(id, top);
        self.draw(mark, frame.at(x, top - surd.h));
        if self.kind(id) == Kind::Root {
            self.draw(self.child(id, 1), frame.at(inset, rise));
        }
        self.draw(base, frame.at(x + surd.w, 0.0));
        let rect = frame.rect(x + surd.w, top - rule, content.w, rule);
        self.shapes.push(Drawn::Rect(rect));
    }

    fn draw_enclosure(&mut self, id: Id, frame: Frame) {
        let bbox = self.bbox(id);
        let (w, h, d) = (bbox.w, bbox.h, bbox.d);
        let [top, right, bottom, left] = self.items[id].borders;
        self.draw(self.child(id, 0), frame.at(left, 0.0));
        let t = THICKNESS / 2.0;
        let (x, y) = ((right - left) / 2.0, (bottom - top) / 2.0);
        let (middle_x, middle_y) = (w / 2.0 - x, (h - d) / 2.0 - y);
        let sides = [
            ("top", [0.0, h - t], [w, h - t]),
            ("right", [w - t, -d], [w - t, h]),
            ("bottom", [0.0, t - d], [w, t - d]),
            ("left", [t, -d], [t, h]),
            ("horizontalstrike", [0.0, middle_y], [w, middle_y]),
            ("verticalstrike", [middle_x, h], [middle_x, -d]),
            ("updiagonalstrike", [t, t - d], [w - t, h - t]),
            ("downdiagonalstrike", [t, h - t], [w - t, t - d]),
        ];
        let notations: Vec<String> = self.tree.nodes[id].notations().map(str::to_owned).collect();
        for (name, from, to) in sides {
            let boxed = matches!(name, "top" | "right" | "bottom" | "left");
            if notations
                .iter()
                .any(|own| own == name || own == "box" && boxed)
            {
                self.line(frame, from, to, THICKNESS);
            }
        }
    }

    fn draw_table(&mut self, id: Id, frame: Frame) {
        let bbox = self.bbox(id);
        let extents = self.extents(id);
        let table = self.table(id);
        let (space, column_lines) = (table.column_space.clone(), table.column_lines.clone());
        let mut y = bbox.h;
        for (row, cells) in self.cells(id).into_iter().enumerate() {
            y -= extents.heights[row];
            let mut x = 0.0;
            for (column, cell) in cells.into_iter().enumerate() {
                let content = self.bbox(cell);
                let width = extents.widths[column];
                let inset = match self.tree.column_align(cell) {
                    "left" => 0.0,
                    "right" => width - content.w,
                    _ => (width - content.w) / 2.0,
                };
                self.draw(cell, frame.at(x + inset, y));
                x += width;
                if let Some(space) = space.get(column) {
                    x += space + if column_lines[column] { LINE } else { 0.0 };
                }
            }
            y -= extents.depths[row];
            let (gap, line) = self.row_gap(id, row);
            y -= gap / 2.0;
            if let Some(line) = line {
                let y = y - line / 2.0;
                self.line(frame, [0.0, y], [bbox.w, y], line);
            }
            y -= line.unwrap_or(0.0) + gap / 2.0;
        }
        let mut x = 0.0;
        for (column, drawn) in column_lines.into_iter().enumerate() {
            x += extents.widths[column] + space[column] / 2.0;
            if drawn {
                let x = x + LINE / 2.0;
                self.line(frame, [x, -bbox.d], [x, bbox.h], LINE);
            }
            x += space[column] / 2.0 + if drawn { LINE } else { 0.0 };
        }
    }
}
