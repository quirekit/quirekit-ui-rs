//! 上下标与上下限。

use super::{
    bbox::Bbox,
    build::Layout,
    tree::{Id, Kind},
};

/// 主体的数据，以及前后角标的尺寸。
#[derive(Debug, Clone)]
pub(super) struct Scripts {
    /// 去掉外层包装的主体。
    core: Id,
    scale: f64,
    italic: f64,
    /// 角标不随主体的斜体修正右移。
    removes_italic: bool,
    is_char: bool,
    /// 主体是放着重音符的单个字符。
    is_accent: bool,
    accent_over: bool,
    accent_under: bool,
    /// 上下方是横线。
    line_above: bool,
    line_below: bool,
    /// `mmultiscripts` 前面角标的下标与上标。
    prescripts: [Bbox; 2],
}

/// 主体、下方与上方内容的位置。
pub(super) struct Limits {
    pub base: f64,
    pub under: Option<[f64; 2]>,
    pub over: Option<[f64; 2]>,
}

impl Layout {
    pub fn build_scripts(&mut self, id: Id) {
        let kind = self.kind(id);
        if !matches!(
            kind,
            Kind::Sub | Kind::Sup | Kind::SubSup | Kind::Multiscripts
        ) && !kind.is_limits()
        {
            return;
        }
        let mut accents = [None; 2];
        let mut core = self.child(id, 0);
        let mut note = |layout: &Self, core: Id| {
            if layout.kind(core).is_limits() {
                accents[0].get_or_insert(layout.tree.accented(core, false));
                accents[1].get_or_insert(layout.tree.accented(core, true));
            }
        };
        loop {
            let children = &self.tree.nodes[core].children;
            let wrapper = matches!(
                self.kind(core),
                Kind::Row | Kind::Style | Kind::Padded | Kind::Phantom
            ) && children.len() == 1;
            let accented = self.kind(core).is_limits()
                && self.items[core]
                    .scripts
                    .as_ref()
                    .is_some_and(|scripts| scripts.is_accent);
            if !wrapper && !accented {
                break;
            }
            note(self, core);
            core = self.child(core, 0);
        }
        note(self, core);

        let italic = self.bbox(core).ic;
        let mut scale = 1.0;
        let mut node = core;
        while node != id {
            scale *= self.items[node].bbox.rscale;
            node = self.items[node].owner.expect("主体在角标元素里面");
        }
        let is_char = match self.kind(core) {
            Kind::Operator => self.items[core].size.is_none(),
            Kind::Identifier | Kind::Number => true,
            _ => false,
        } && self.items[core].bbox.rscale == 1.0
            && self.tree.nodes[core].text.chars().count() == 1;
        let script = self.child(
            id,
            if matches!(kind, Kind::SubSup | Kind::UnderOver | Kind::Multiscripts) {
                2
            } else {
                1
            },
        );
        let is_line = |id: Id| self.tree.nodes[self.tree.core_operator(id)].text == "\u{2015}";
        let is_accent = is_char && {
            let core = self.tree.core_operator(script);
            self.tree.nodes[core].accent.is_some()
        };
        let line_above = matches!(kind, Kind::Over | Kind::UnderOver) && is_line(script);
        let line_below =
            matches!(kind, Kind::Under | Kind::UnderOver) && is_line(self.child(id, 1));
        let uses_italic = matches!(kind, Kind::Sup | Kind::Over);
        self.items[id].scripts = Some(Box::new(Scripts {
            core,
            scale,
            italic: italic * scale,
            removes_italic: !line_above && !line_below && (!uses_italic || is_accent),
            is_char,
            is_accent,
            accent_over: accents[0].unwrap_or(false),
            accent_under: accents[1].unwrap_or(false),
            line_above,
            line_below,
            prescripts: [Bbox::empty(); 2],
        }));
        if kind.is_limits() {
            self.stretch_limits(id);
        } else if kind == Kind::Multiscripts {
            let (mut below, mut above) = (Bbox::empty(), Bbox::empty());
            for pair in self.tree.nodes[id].children.clone()[2..].chunks(2) {
                let boxes = [self.bbox(pair[0]), self.bbox(pair[1])];
                let width = (boxes[0].w * boxes[0].rscale).max(boxes[1].w * boxes[1].rscale);
                for (total, script) in [&mut below, &mut above].into_iter().zip(boxes) {
                    total.w += width;
                    total.h = total.h.max(script.h * script.rscale);
                    total.d = total.d.max(script.d * script.rscale);
                }
            }
            self.scripts_mut(id).prescripts = [below, above];
        }
    }

    fn scripts(&self, id: Id) -> &Scripts {
        self.items[id].scripts.as_ref().expect("建立时已有角标数据")
    }

    fn scripts_mut(&mut self, id: Id) -> &mut Scripts {
        self.items[id].scripts.as_mut().expect("建立时已有角标数据")
    }

    /// 角标的起点。
    fn script_start(&mut self, id: Id) -> f64 {
        let base = self.bbox(self.child(id, 0));
        let scripts = self.scripts(id);
        let removed = if scripts.removes_italic {
            scripts.italic
        } else {
            0.0
        };
        base.w * base.rscale - removed + self.font().params.extra_ic
    }

    fn adjusted_italic(&self, id: Id) -> f64 {
        let italic = self.scripts(id).italic;
        if italic == 0.0 {
            0.0
        } else {
            1.05 * italic + 0.05
        }
    }

    /// 主体是没有放大的单个字符时，角标的高低不看它的大小。
    fn unless_char(&self, id: Id, value: f64) -> f64 {
        let scripts = self.scripts(id);
        let core = scripts.core;
        let sized = matches!(
            self.items[core].size,
            Some(super::build::Size::Assembled | super::build::Size::Variant(1..))
        );
        let plain = scripts.is_char
            && !self.tree.operator_flag(core, "largeop")
            && !sized
            && scripts.scale == 1.0;
        if plain { 0.0 } else { value }
    }

    /// 下标下移的距离。
    fn lowered(&mut self, id: Id, script: Id) -> f64 {
        let core = self.bbox(self.scripts(id).core);
        let script = self.bbox(script);
        let params = &self.font().params;
        let drop = core.d * self.scripts(id).scale + params.sub_drop * script.rscale;
        self.unless_char(id, drop)
            .max(params.sub1)
            .max(script.h * script.rscale - 0.8 * params.x_height)
    }

    /// 上标上移的距离。
    fn raised(&mut self, id: Id, script: Id) -> f64 {
        let core = self.bbox(self.scripts(id).core);
        let script = self.bbox(script);
        let params = &self.font().params;
        let shift = if self.tree.nodes[id].cramped {
            params.sup3
        } else if self.tree.display(id) {
            params.sup1
        } else {
            params.sup2
        };
        let rise = core.h * self.scripts(id).scale - params.sup_drop * script.rscale;
        self.unless_char(id, rise)
            .max(shift)
            .max(script.d * script.rscale + 0.25 * params.x_height)
    }

    /// 上下标同时出现时各自移动的距离，中间至少留出空隙。
    fn both_shifts(&mut self, id: Id, below: &Bbox, above: &Bbox) -> [f64; 2] {
        let core = self.bbox(self.scripts(id).core);
        let mut up = self.raised(id, self.child(id, 2));
        let params = &self.font().params;
        let gap = 3.0 * params.rule_thickness;
        let drop = core.d * self.scripts(id).scale + params.sub_drop * below.rscale;
        let mut down = self.unless_char(id, drop).max(params.sub2);
        let above = up - above.d * above.rscale;
        let between = above - (below.h * below.rscale - down);
        if between < gap {
            down += gap - between;
            let raise = 0.8 * params.x_height - above;
            if raise > 0.0 {
                up += raise;
                down -= raise;
            }
        }
        [down, up]
    }

    /// 下标与上标相对主体的位置。
    pub fn script_positions(&mut self, id: Id) -> Vec<(Id, [f64; 2])> {
        let start = self.script_start(id);
        let italic = self.adjusted_italic(id);
        let scripts = self.scripts(id);
        let (is_char, removes) = (scripts.is_char, scripts.removes_italic);
        let own = scripts.italic;
        let first = self.child(id, 1);
        match self.kind(id) {
            Kind::Sub | Kind::Under => {
                let x = if is_char { 0.0 } else { italic };
                vec![(first, [start + x, -self.lowered(id, first)])]
            }
            Kind::Sup | Kind::Over => {
                let x = italic - if removes { 0.0 } else { own };
                vec![(first, [start + x, self.raised(id, first)])]
            }
            _ => {
                let second = self.child(id, 2);
                let (below, above) = (self.bbox(first), self.bbox(second));
                let [down, up] = self.both_shifts(id, &below, &above);
                let x = if is_char { 0.0 } else { italic };
                vec![(first, [start + x, -down]), (second, [start + italic, up])]
            }
        }
    }

    /// 行内公式里，上下限改放在右侧。
    pub fn has_side_limits(&self, id: Id) -> bool {
        let core = self.tree.core_operator(self.child(id, 0));
        !self.tree.display(id) && self.tree.operator_flag(core, "movablelimits")
    }

    /// 内容与上方、下方之间的空隙，以及它们的位置。
    fn limit_shift(&mut self, id: Id, base: &Bbox, script: &Bbox, under: bool) -> f64 {
        let params = &self.font().params;
        let scripts = self.scripts(id);
        let rule = params.rule_thickness * params.separation_factor;
        let (accented, line, least, total) = if under {
            let least = (params.big_op_spacing2, params.big_op_spacing4);
            (scripts.accent_under, scripts.line_below, least.0, least.1)
        } else {
            let least = (params.big_op_spacing1, params.big_op_spacing3);
            (scripts.accent_over, scripts.line_above, least.0, least.1)
        };
        let removed = if accented { rule } else { 0.0 };
        let (facing, own) = if under {
            (script.h * script.rscale, base.d * base.rscale)
        } else {
            (script.d * script.rscale, base.h * base.rscale)
        };
        let gap = if self.tree.accented(id, under) {
            if line {
                3.0 * params.rule_thickness
            } else {
                rule
            }
        } else if under {
            least.max(total - facing)
        } else {
            least.max(total - facing.max(0.0))
        };
        let shift = own + gap - removed + facing;
        if under { -shift } else { shift }
    }

    /// 上下方内容为对准主体的横向修正。
    fn limit_skew(&mut self, id: Id, script: Id, under: bool) -> f64 {
        let scripts = self.scripts(id);
        let scale = scripts.scale;
        let core = self.bbox(scripts.core);
        let skew = if self.tree.accented(id, false) && !under {
            core.sk - self.bbox(script).sk
        } else {
            0.0
        };
        (skew + 0.75 * core.ic) * scale
    }

    /// 主体与上下方内容居中后的位置。
    pub fn limits(&mut self, id: Id) -> Limits {
        let kind = self.kind(id);
        let base = self.bbox(self.child(id, 0));
        let under = matches!(kind, Kind::Under | Kind::UnderOver).then(|| self.child(id, 1));
        let over = match kind {
            Kind::Over => Some(self.child(id, 1)),
            Kind::UnderOver => Some(self.child(id, 2)),
            _ => None,
        };
        let mut parts = vec![(base, 0.0, 0.0)];
        for (script, below) in [(under, true), (over, false)] {
            let Some(script) = script else { continue };
            let bbox = self.bbox(script);
            let scripts = self.scripts(id);
            let skew = match (below, scripts.line_below, scripts.line_above) {
                (true, true, _) | (false, _, true) => 0.0,
                (true, ..) => -self.limit_skew(id, script, true),
                (false, ..) => self.limit_skew(id, script, false),
            };
            let shift = self.limit_shift(id, &base, &bbox, below);
            parts.push((bbox, skew, shift));
        }
        let scripts = self.scripts(id);
        let mut widths: Vec<f64> = parts
            .iter()
            .map(|(bbox, ..)| bbox.w * bbox.rscale)
            .collect();
        if scripts.removes_italic && !self.tree.operator_flag(scripts.core, "largeop") {
            widths[0] -= scripts.italic;
        }
        let width = widths.iter().copied().fold(f64::MIN, f64::max);
        let mut least = 0.0;
        let mut offsets = Vec::new();
        for (own, (_, skew, _)) in widths.iter().zip(&parts) {
            let offset = (width - own) / 2.0 + skew;
            if offset < least {
                least = -offset;
            }
            offsets.push(offset);
        }
        for (index, offset) in offsets.iter_mut().enumerate() {
            *offset += least;
            if index > 0 {
                *offset += parts[index].0.dx * base.rscale;
            }
        }
        let mut scripts = offsets[1..]
            .iter()
            .zip(&parts[1..])
            .map(|(&x, part)| [x, part.2]);
        Limits {
            base: offsets[0],
            under: under.and_then(|_| scripts.next()),
            over: over.and_then(|_| scripts.next()),
        }
    }

    pub fn measure_scripts(&mut self, id: Id, bbox: &mut Bbox) {
        let kind = self.kind(id);
        let first = self.child(id, 0);
        bbox.clear();
        if kind.is_limits() && !self.has_side_limits(id) {
            self.bbox(first);
            if kind != Kind::Under && self.tree.accented(id, false) {
                let least = self.font().params.x_height * self.scripts(id).scale;
                let base = &mut self.items[first].bbox;
                base.h = base.h.max(least);
            }
            let limits = self.limits(id);
            let base = self.bbox(first);
            bbox.combine(&base, limits.base, 0.0);
            let margin = self.font().params.big_op_spacing5;
            let over = if kind == Kind::UnderOver { 2 } else { 1 };
            if let Some([x, y]) = limits.over {
                let script = self.bbox(self.child(id, over));
                bbox.combine(&script, x, y);
            }
            if let Some([x, y]) = limits.under {
                let script = self.bbox(self.child(id, 1));
                bbox.combine(&script, x, y);
                bbox.d += margin;
            }
            if limits.over.is_some() {
                bbox.h += margin;
            }
        } else if kind == Kind::Multiscripts {
            let [down, up] = self.prescript_shifts(id);
            let [below, above] = self.scripts(id).prescripts;
            let space = self.font().params.scriptspace;
            bbox.combine(&above, space, up);
            bbox.combine(&below, space, -down);
            bbox.append(&self.bbox(first));
        } else {
            bbox.append(&self.bbox(first));
            for (script, [x, y]) in self.script_positions(id) {
                bbox.combine(&self.bbox(script), x, y);
            }
            bbox.w += self.font().params.scriptspace;
        }
        bbox.clean();
    }

    /// 前角标中下标与上标移动的距离。
    pub fn prescript_shifts(&mut self, id: Id) -> [f64; 2] {
        let [below, above] = self.scripts(id).prescripts;
        if below.w == 0.0 {
            [0.0, self.raised(id, self.child(id, 2))]
        } else if above.w == 0.0 {
            [0.0, -self.lowered(id, self.child(id, 2))]
        } else {
            self.both_shifts(id, &below, &above)
        }
    }

    /// 前角标占的宽度，不含它前面的空隙。
    pub fn prescript_width(&self, id: Id) -> f64 {
        self.scripts(id).prescripts[0].w
    }
}
