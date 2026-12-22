//! MathML 的语义树：属性的默认值与继承、运算符属性、TeX 间距类，
//! 对应 MathJax 的 `core/MmlTree`。

use super::font::{Definition, Font, Form};
use crate::{js::is_space, mathml::Element};

pub(super) type Id = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Math,
    /// `mrow`，以及只收一个内容的元素里自动加的一行。
    Row,
    Identifier,
    Number,
    Operator,
    Text,
    Space,
    Fraction,
    Sqrt,
    Root,
    Sub,
    Sup,
    SubSup,
    Under,
    Over,
    UnderOver,
    Multiscripts,
    Prescripts,
    /// 补出来的空角标。
    Missing,
    Style,
    Padded,
    Phantom,
    Enclose,
    Table,
    TableRow,
    Cell,
}

use Kind::*;

impl Kind {
    fn parse(tag: &str) -> Self {
        match tag {
            "math" => Math,
            "mi" => Identifier,
            "mn" => Number,
            "mo" => Operator,
            "mtext" => Text,
            "mspace" => Space,
            "mfrac" => Fraction,
            "msqrt" => Sqrt,
            "mroot" => Root,
            "msub" => Sub,
            "msup" => Sup,
            "msubsup" => SubSup,
            "munder" => Under,
            "mover" => Over,
            "munderover" => UnderOver,
            "mmultiscripts" => Multiscripts,
            "mprescripts" => Prescripts,
            "mstyle" => Style,
            "mpadded" => Padded,
            "mphantom" => Phantom,
            "menclose" => Enclose,
            "mtable" => Table,
            "mtr" => TableRow,
            "mtd" => Cell,
            _ => Row,
        }
    }

    pub fn is_token(self) -> bool {
        matches!(self, Identifier | Number | Operator | Text | Space)
    }

    /// 内容收进自动加的一行里。
    fn wraps_content(self) -> bool {
        matches!(
            self,
            Math | Style | Padded | Phantom | Enclose | Sqrt | Cell
        )
    }

    /// 间距与伸缩都取决于内容的元素。
    fn is_transparent(self) -> bool {
        matches!(self, Math | Style | Padded | Phantom)
    }

    pub fn is_limits(self) -> bool {
        matches!(self, Under | Over | UnderOver)
    }

    /// 第一个子元素是主体的元素。
    fn has_base(self) -> bool {
        self.is_limits() || matches!(self, Fraction | Sub | Sup | SubSup | Multiscripts | Cell)
    }
}

/// TeX 的间距类。
pub(super) mod class {
    pub const NONE: i8 = -1;
    pub const ORD: i8 = 0;
    pub const OP: i8 = 1;
    pub const BIN: i8 = 2;
    pub const REL: i8 = 3;
    pub const OPEN: i8 = 4;
    pub const CLOSE: i8 = 5;
    pub const PUNCT: i8 = 6;
    pub const INNER: i8 = 7;
}

/// 相邻两类之间的间距档位，负数表示上下标里也保留。
const SPACING: [[i8; 8]; 8] = [
    [0, -1, 2, 3, 0, 0, 0, 1],
    [-1, -1, 0, 3, 0, 0, 0, 1],
    [2, 2, 0, 0, 2, 0, 0, 2],
    [3, 3, 0, 0, 3, 0, 0, 3],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, -1, 2, 3, 0, 0, 0, 1],
    [1, 1, 0, 1, 1, 1, 1, 1],
    [1, -1, 2, 3, 1, 0, 1, 1],
];

pub(super) struct Node {
    pub kind: Kind,
    pub parent: Option<Id>,
    pub children: Vec<Id>,
    pub text: String,
    pub attributes: Vec<(&'static str, String)>,
    /// 是否自动加的一行。
    pub inferred: bool,
    /// 显示样式与上下标级别，`mstyle` 自己写明的值只影响它的内容。
    pub display: bool,
    pub level: u32,
    pub variant: Option<usize>,
    /// 上标压低。
    pub cramped: bool,
    pub class: Option<i8>,
    pub previous: Option<(i8, u32)>,
    /// 名称较长的标识符，按函数名处理间距。
    pub auto_operator: bool,
    /// 两端是可伸长括号的一行。
    pub fenced: bool,
    pub operator: Definition,
    pub form: Form,
    pub in_dictionary: bool,
    /// 撇号一类的记号：`Some(false)` 表示与下标同排，要换用专门的字形。
    pub pseudo_script: Option<bool>,
    /// 重音记号：`Some(true)` 表示画的时候不占宽度。
    pub accent: Option<bool>,
    /// 由上下的记号推出的 `accent` 与 `accentunder`。
    pub inherited_accents: [Option<bool>; 2],
    pub align: Option<String>,
    pub embellished: bool,
    pub spacelike: bool,
    /// 一行里唯一的运算符。
    pub core: Option<Id>,
}

/// 从外层传下来的属性。
#[derive(Clone, Default)]
struct Inherited {
    variant: Option<usize>,
    align: Option<String>,
}

pub(super) struct Tree {
    pub nodes: Vec<Node>,
    pub font: &'static Font,
}

impl Tree {
    /// 根节点的编号是 0。
    pub fn new(math: &Element) -> Self {
        let mut tree = Self {
            nodes: Vec::new(),
            font: Font::get(),
        };
        let root = tree.add(math, None);
        tree.inherit(root, &Inherited::default(), false, 0, false);
        tree.mark_fences();
        tree.classify(root, None);
        tree
    }

    fn push(&mut self, kind: Kind, parent: Option<Id>) -> Id {
        self.nodes.push(Node {
            kind,
            parent,
            children: Vec::new(),
            text: String::new(),
            attributes: Vec::new(),
            inferred: false,
            display: false,
            level: 0,
            variant: None,
            cramped: false,
            class: match kind {
                Identifier | Number | Text | Sqrt | Root | Phantom | Enclose | Table => {
                    Some(class::ORD)
                }
                Space => Some(class::NONE),
                _ => None,
            },
            previous: None,
            auto_operator: false,
            fenced: false,
            operator: Definition::default(),
            form: Form::Infix,
            in_dictionary: true,
            pseudo_script: None,
            accent: None,
            inherited_accents: [None; 2],
            align: None,
            embellished: kind == Operator,
            spacelike: false,
            core: None,
        });
        self.nodes.len() - 1
    }

    fn add(&mut self, element: &Element, parent: Option<Id>) -> Id {
        let kind = Kind::parse(element.tag);
        let id = self.push(kind, parent);
        self.nodes[id].attributes.clone_from(&element.attributes);
        if kind.is_token() {
            self.nodes[id].text = token_text(&element.text);
        }
        let owner = if kind.wraps_content() {
            let row = self.push(Row, Some(id));
            self.nodes[row].inferred = true;
            self.nodes[id].children.push(row);
            row
        } else {
            id
        };
        for child in &element.children {
            let child = self.add(child, Some(owner));
            self.nodes[owner].children.push(child);
        }
        if kind == Multiscripts {
            self.pair_scripts(id);
        }
        if owner != id {
            self.describe(owner);
        }
        self.describe(id);
        id
    }

    /// 上下标要成对，缺的补上空位。
    fn pair_scripts(&mut self, id: Id) {
        let children = &self.nodes[id].children;
        let split = children
            .iter()
            .position(|&child| self.nodes[child].kind == Prescripts);
        if let Some(split) = split.filter(|split| split % 2 == 0) {
            let none = self.push(Missing, Some(id));
            self.nodes[id].children.insert(split, none);
        }
        if self.nodes[id].children.len() % 2 == usize::from(split.is_some()) {
            let none = self.push(Missing, Some(id));
            self.nodes[id].children.push(none);
        }
    }

    /// 判断这部分是不是只围绕一个运算符，或者只有空白。
    fn describe(&mut self, id: Id) {
        let node = &self.nodes[id];
        let first = node.children.first().copied();
        let (mut embellished, mut spacelike, mut core) = (node.embellished, false, None);
        match node.kind {
            Row => {
                spacelike = node.children.iter().all(|&c| self.nodes[c].spacelike);
                for &child in &node.children {
                    if self.nodes[child].embellished {
                        if embellished {
                            embellished = false;
                            break;
                        }
                        embellished = true;
                        core = Some(child);
                    } else if !self.nodes[child].spacelike {
                        embellished = false;
                        break;
                    }
                }
            }
            Text => spacelike = node.text.chars().all(is_space),
            Space => {
                // 写明了高度的空白算作内容。
                let solid = ["linebreak", "height", "depth"];
                spacelike = solid.iter().all(|name| node.attribute(name).is_none())
                    && !node.attribute("width").is_some_and(|w| w.starts_with('-'));
            }
            kind if kind.is_transparent() || kind.has_base() => {
                embellished = first.is_some_and(|first| self.nodes[first].embellished);
                spacelike =
                    kind.is_transparent() && first.is_some_and(|first| self.nodes[first].spacelike);
            }
            _ => {}
        }
        let node = &mut self.nodes[id];
        node.embellished = embellished;
        node.spacelike = spacelike;
        node.core = core.filter(|_| embellished);
    }

    pub fn is_embellished(&self, id: Id) -> bool {
        self.nodes[id].embellished
    }

    pub fn core(&self, id: Id) -> Id {
        let node = &self.nodes[id];
        match node.kind {
            Row => node.core.unwrap_or(id),
            kind if kind.is_transparent() || kind.has_base() => node.children[0],
            _ => id,
        }
    }

    /// 决定间距与伸缩的运算符；没有时是内容最里层的元素。
    pub fn core_operator(&self, id: Id) -> Id {
        let core = self.core(id);
        if core == id {
            id
        } else {
            self.core_operator(core)
        }
    }

    /// 完全围绕这个运算符的最外层元素。
    pub fn core_parent(&self, operator: Id) -> Id {
        let mut outer = operator;
        while let Some(parent) = self.nodes[outer].parent {
            if !self.nodes[parent].embellished
                || self.core_operator(parent) != operator
                || self.nodes[parent].kind == Math
            {
                break;
            }
            outer = parent;
        }
        outer
    }

    /// 上一层不透明的元素。
    fn real_parent(&self, id: Id) -> Option<Id> {
        let mut parent = self.nodes[id].parent;
        while let Some(current) = parent {
            let node = &self.nodes[current];
            let single = || self.nodes[node.children[0]].children.len() == 1;
            if !(node.inferred || node.kind == Style && single()) {
                break;
            }
            parent = node.parent;
        }
        parent
    }

    /// 排版时补出的运算符，例如根号；它不是 `owner` 的子元素。
    pub fn create_operator(&mut self, owner: Id, text: &str) -> Id {
        let (display, level) = (self.display(owner), self.level(owner));
        let cramped = self.nodes[owner].cramped;
        let id = self.push(Operator, None);
        self.nodes[id].text = text.to_owned();
        self.nodes[id].attributes.push(("stretchy", "true".into()));
        self.inherit(id, &Inherited::default(), display, level, cramped);
        self.nodes[id].parent = self.nodes[owner].parent;
        id
    }

    pub fn set_attribute(&mut self, id: Id, name: &'static str, value: &str) {
        self.nodes[id].attributes.push((name, value.to_owned()));
    }

    pub fn display(&self, id: Id) -> bool {
        let node = &self.nodes[id];
        node.flag("displaystyle").unwrap_or(node.display)
    }

    pub fn level(&self, id: Id) -> u32 {
        let node = &self.nodes[id];
        node.attribute("scriptlevel")
            .and_then(|level| level.parse().ok())
            .unwrap_or(node.level)
    }

    /// 元素自己的字体；`None` 表示没有写明也没有继承到。
    pub fn variant(&self, id: Id) -> Option<usize> {
        self.explicit_variant(id).or(self.nodes[id].variant)
    }

    pub fn explicit_variant(&self, id: Id) -> Option<usize> {
        self.font.variant(self.nodes[id].attribute("mathvariant")?)
    }

    /// 运算符的开关属性，依次取写明的值、运算符表和 `false`。
    pub fn operator_flag(&self, id: Id, name: &str) -> bool {
        let node = &self.nodes[id];
        if node.kind != Operator {
            return false;
        }
        let flags = node.operator.3.unwrap_or_default();
        node.flag(name).unwrap_or(match name {
            "stretchy" => flags.stretchy,
            "symmetric" => flags.symmetric,
            "fence" => flags.fence,
            "largeop" => flags.largeop,
            "movablelimits" => flags.movablelimits,
            _ => flags.accent,
        })
    }

    /// 上限（`accent`）或下限（`accentunder`）是否当作重音符贴近内容。
    pub fn accented(&self, id: Id, under: bool) -> bool {
        let name = if under { "accentunder" } else { "accent" };
        let node = &self.nodes[id];
        node.flag(name)
            .or(node.inherited_accents[usize::from(under)])
            .unwrap_or(false)
    }

    pub fn column_align(&self, cell: Id) -> &str {
        self.nodes[cell].align.as_deref().unwrap_or("center")
    }

    /// 运算符写明了左右间距，或者是自带零间距的撇号。
    pub fn has_spacing(&self, id: Id) -> bool {
        if !self.nodes[id].embellished {
            return false;
        }
        let node = &self.nodes[self.core_operator(id)];
        node.pseudo_script == Some(true)
            || node.attribute("lspace").is_some()
            || node.attribute("rspace").is_some()
    }

    fn inherit(&mut self, id: Id, outer: &Inherited, display: bool, level: u32, cramped: bool) {
        let kind = self.nodes[id].kind;
        let node = &mut self.nodes[id];
        node.display = display;
        node.level = level;
        node.cramped |= cramped;
        if kind.is_token() && outer.variant.is_some() {
            node.variant = outer.variant;
        }
        if matches!(kind, Table | TableRow | Cell) && outer.align.is_some() {
            node.align.clone_from(&outer.align);
        }
        let children = node.children.clone();
        match kind {
            Identifier => {
                if outer.variant.is_none() && is_single_character(&self.nodes[id].text) {
                    self.nodes[id].variant = self.font.variant("italic");
                }
            }
            Operator => self.inherit_operator(id),
            Math => {
                let display = self.nodes[id].attribute("display") == Some("block");
                self.nodes[id].display = display;
                self.inherit_all(&children, outer, display, level, cramped);
            }
            Style => {
                let node = &self.nodes[id];
                let restyled = node
                    .attribute("scriptlevel")
                    .or(node.attribute("displaystyle"));
                let cramped = cramped && restyled.is_none();
                let outer = Inherited {
                    variant: self.explicit_variant(id).or(outer.variant),
                    ..outer.clone()
                };
                let (display, level) = (self.display(id), self.level(id));
                self.inherit_all(&children, &outer, display, level, cramped);
            }
            Fraction => {
                let level = if !display || level > 0 {
                    level + 1
                } else {
                    level
                };
                self.inherit(children[0], outer, false, level, cramped);
                self.inherit(children[1], outer, false, level, true);
            }
            Sqrt => self.inherit(children[0], outer, display, level, true),
            Root => {
                self.inherit(children[0], outer, display, level, true);
                self.inherit(children[1], outer, false, level + 2, cramped);
            }
            Sub | Sup | SubSup => {
                self.inherit(children[0], outer, display, level, cramped);
                self.inherit(children[1], outer, false, level + 1, cramped || kind != Sup);
                if let Some(&sup) = children.get(2) {
                    self.inherit(sup, outer, false, level + 1, cramped);
                }
            }
            Multiscripts => {
                self.inherit(children[0], outer, display, level, cramped);
                let scripts = children[1..].iter();
                let scripts = scripts.filter(|&&child| self.nodes[child].kind != Prescripts);
                for (index, &child) in scripts.copied().collect::<Vec<_>>().iter().enumerate() {
                    self.inherit(child, outer, false, level + 1, cramped || index % 2 == 0);
                }
            }
            Under | Over | UnderOver => {
                self.inherit_limits(&children, id, outer, display, level, cramped);
            }
            Table => {
                let align = self.nodes[id].attribute("columnalign").map(str::to_owned);
                let outer = Inherited {
                    align: align.or_else(|| self.nodes[id].align.clone()),
                    ..outer.clone()
                };
                self.inherit_all(&children, &outer, false, level, false);
            }
            TableRow => {
                let aligns = self.nodes[id].align.clone().unwrap_or_default();
                let mut aligns = aligns.split_whitespace();
                let mut align = "center";
                for child in children {
                    align = aligns.next().unwrap_or(align);
                    let outer = Inherited {
                        align: Some(align.to_owned()),
                        ..outer.clone()
                    };
                    self.inherit(child, &outer, display, level, cramped);
                }
            }
            Cell => {
                let outer = Inherited {
                    align: None,
                    ..outer.clone()
                };
                self.inherit_all(&children, &outer, display, level, cramped);
            }
            _ => self.inherit_all(&children, outer, display, level, cramped),
        }
    }

    fn inherit_all(
        &mut self,
        children: &[Id],
        outer: &Inherited,
        display: bool,
        level: u32,
        cramped: bool,
    ) {
        for &child in children {
            self.inherit(child, outer, display, level, cramped);
        }
    }

    fn inherit_limits(
        &mut self,
        children: &[Id],
        id: Id,
        outer: &Inherited,
        display: bool,
        level: u32,
        cramped: bool,
    ) {
        let kind = self.nodes[id].kind;
        let base = children[0];
        self.inherit(base, outer, display, level, cramped || kind != Under);
        let side = !display && self.operator_flag(self.core_operator(base), "movablelimits");
        for (index, &script) in children[1..].iter().enumerate() {
            let under = kind != Over && index == 0;
            let script_level = |tree: &Self| level + u32::from(side || !tree.accented(id, under));
            let first = script_level(self);
            self.inherit(script, outer, false, first, cramped || under);
            let name = if under { "accentunder" } else { "accent" };
            if self.nodes[id].flag(name).is_some() || !self.nodes[script].embellished {
                continue;
            }
            let accent = self.operator_flag(self.core_operator(script), "accent");
            self.nodes[id].inherited_accents[usize::from(under)] = Some(accent);
            if accent {
                let level = script_level(self);
                self.inherit(script, &Inherited::default(), display, level, cramped);
            }
        }
    }

    fn inherit_operator(&mut self, id: Id) {
        let text = self.nodes[id].text.clone();
        let forms = self.forms(id);
        let (operator, known) = self.font.operator(&text, forms);
        let node = &mut self.nodes[id];
        node.class = Some(operator.2);
        node.operator = operator;
        node.form = forms[0];
        node.in_dictionary = known;
        if !text.is_empty() && text.chars().all(is_pseudo_script) {
            let parent = self.real_parent(self.core_parent(id));
            let beside = parent.is_some_and(|parent| {
                matches!(self.nodes[parent].kind, Sup | SubSup | Multiscripts)
            });
            self.nodes[id].pseudo_script = Some(!beside);
        }
        self.check_accent(id, &text);
    }

    /// 运算符在所在一行里的位置，决定查表的先后。
    fn forms(&self, id: Id) -> [Form; 3] {
        let outer = {
            let mut outer = id;
            let mut parent = self.nodes[id].parent;
            let mut real = self.real_parent(id);
            let mut core = None::<Id>;
            while let Some(current) = real.filter(|&real| self.nodes[real].embellished) {
                core = parent;
                parent = self.nodes[current].parent;
                real = self.real_parent(current);
            }
            if let Some(core) = core {
                outer = core;
            }
            (parent, outer)
        };
        if let (Some(parent), outer) = outer
            && self.nodes[parent].kind == Row
        {
            let solid = |&&child: &&Id| !self.nodes[child].spacelike;
            let children = &self.nodes[parent].children;
            if children.iter().filter(solid).count() != 1 {
                if children.iter().find(solid) == Some(&outer) {
                    return [Form::Prefix, Form::Infix, Form::Postfix];
                }
                if children.iter().rev().find(solid) == Some(&outer) {
                    return [Form::Postfix, Form::Infix, Form::Prefix];
                }
            }
        }
        [Form::Infix, Form::Prefix, Form::Postfix]
    }

    fn check_accent(&mut self, id: Id, text: &str) {
        let Some(parent) = self.real_parent(id) else {
            return;
        };
        let node = &self.nodes[parent];
        if self.nodes[id].accent.is_some() || !node.kind.is_limits() {
            return;
        }
        let owns = |child: Id| self.nodes[child].embellished && self.core_operator(child) == id;
        // `munderover` 只认下面的记号，与网页版一致。
        if owns(node.children[0]) || !owns(node.children[1]) {
            return;
        }
        let mut chars = text.chars();
        let accent = match (chars.next(), chars.next()) {
            (Some(c), None) if is_accent(c) => Some(true),
            (Some('←' | '→' | '↔' | '⏜' | '⏝' | '⏞' | '⏟'), None) => Some(false),
            _ => None,
        };
        self.nodes[id].accent = accent;
    }

    /// 运算符单独放在内容上下方、上下限又没有写明是不是重音时，按运算符表判断。
    pub fn is_accent_mark(&self, id: Id) -> bool {
        let Some(parent) = self.nodes[self.core_parent(id)].parent else {
            return false;
        };
        let node = &self.nodes[parent];
        let name = match node.kind {
            Over => "accent",
            Under => "accentunder",
            UnderOver if self.core_operator(node.children[2]) == id => "accent",
            UnderOver if self.core_operator(node.children[1]) == id => "accentunder",
            _ => return false,
        };
        node.flag(name).is_none() && self.operator_flag(id, "accent")
    }

    fn mark_fences(&mut self) {
        for id in 0..self.nodes.len() {
            let node = &self.nodes[id];
            if node.kind != Row || node.inferred || node.children.len() < 2 {
                continue;
            }
            let fence = |id: Option<&Id>| {
                id.is_some_and(|&id| {
                    self.operator_flag(id, "fence") && self.operator_flag(id, "stretchy")
                })
            };
            let fenced = fence(node.children.first()) && fence(node.children.last());
            self.nodes[id].fenced = fenced;
        }
    }

    fn follow(&mut self, id: Id, previous: Option<Id>) {
        if let Some(previous) = previous {
            let level = self.level(previous);
            let class = self.nodes[previous].class;
            self.nodes[id].previous = class.map(|class| (class, level));
        }
    }

    /// 把内容的间距类提到外层。
    fn adopt_class(&mut self, id: Id, from: Id) {
        let previous = self.nodes[from].previous.take();
        self.nodes[id].previous = previous;
        self.nodes[id].class = self.nodes[from].class;
    }

    /// 依次决定各部分的间距类，返回下一部分要参照的元素。
    fn classify(&mut self, id: Id, previous: Option<Id>) -> Option<Id> {
        let kind = self.nodes[id].kind;
        let children = self.nodes[id].children.clone();
        match kind {
            Space => previous,
            Identifier => {
                self.follow(id, previous);
                let text = &self.nodes[id].text;
                let named = text.len() > 1
                    && text.starts_with(|c: char| c.is_ascii_alphabetic())
                    && text.chars().all(|c| c.is_ascii_alphanumeric());
                if named && self.variant(id).is_none_or(|variant| variant == 0) {
                    self.nodes[id].class = Some(class::OP);
                    self.nodes[id].auto_operator = true;
                }
                Some(id)
            }
            Operator => self.classify_operator(id, previous),
            Row if self.nodes[id].fenced => {
                self.follow(id, previous);
                let mut last = None;
                for child in children {
                    last = self.classify(child, last);
                }
                self.nodes[id].class.get_or_insert(class::INNER);
                Some(id)
            }
            Row => {
                let mut last = previous;
                for &child in &children {
                    last = self.classify(child, last);
                }
                if let Some(&first) = children.first() {
                    self.adopt_class(id, first);
                }
                last
            }
            Math | Style | Padded | Phantom | Enclose => {
                let last = self.classify(children[0], previous);
                self.adopt_class(id, children[0]);
                last
            }
            Sub | Sup | SubSup | Under | Over | UnderOver | Multiscripts => {
                self.follow(id, previous);
                self.nodes[id].class = Some(class::ORD);
                let base = children[0];
                let mut result = None;
                if self.nodes[id].embellished || self.nodes[base].kind == Identifier {
                    result = self.classify(base, previous);
                    self.adopt_class(id, base);
                } else {
                    self.classify(base, None);
                }
                for &child in &children[1..] {
                    self.classify(child, None);
                }
                result.or(Some(id))
            }
            Number | Text | Prescripts | Missing => {
                self.follow(id, previous);
                self.nodes[id].class.map_or(previous, |_| Some(id))
            }
            Fraction | Sqrt | Root | Table | TableRow | Cell => {
                self.follow(id, previous);
                for child in children {
                    self.classify(child, None);
                }
                Some(id)
            }
        }
    }

    fn classify_operator(&mut self, id: Id, previous: Option<Id>) -> Option<Id> {
        if self.has_spacing(id) {
            return None;
        }
        let mut own = self.nodes[id].class.unwrap_or(class::ORD);
        if own == class::REL && self.operator_flag(id, "fence") {
            own = match self.nodes[id].form {
                Form::Prefix => class::OPEN,
                Form::Postfix => class::CLOSE,
                Form::Infix => own,
            };
            self.nodes[id].class = Some(own);
        }
        if own == class::NONE {
            return previous;
        }
        let mut before = class::NONE;
        if let Some(previous) = previous {
            let node = &mut self.nodes[previous];
            if node.auto_operator && matches!(own, class::BIN | class::REL) {
                node.class = Some(class::ORD);
            }
            before = node.class.unwrap_or(class::ORD);
        }
        let level = self.nodes[id].level;
        use class::{BIN, CLOSE, NONE, OP, OPEN, ORD, PUNCT, REL};
        if own == BIN && matches!(before, NONE | BIN | OP | REL | OPEN | PUNCT) {
            self.nodes[id].class = Some(ORD);
        } else if before == BIN && matches!(own, REL | CLOSE | PUNCT) {
            if let Some(previous) = previous {
                self.nodes[previous].class = Some(ORD);
            }
            before = ORD;
        } else if own == BIN && self.ends_row(id) {
            self.nodes[id].class = Some(ORD);
        }
        self.nodes[id].previous = Some((before, level));
        Some(id)
    }

    /// 二元运算符后面没有内容。
    fn ends_row(&self, id: Id) -> bool {
        let mut child = id;
        let mut parent = self.nodes[id].parent;
        while let Some(current) = parent {
            let node = &self.nodes[current];
            let around = node.children.len() == 1
                || node.kind != Row && self.core(current) == child && child != id
                || node.kind != Row && self.core(current) == id;
            if node.parent.is_none() || !node.embellished || !around {
                return node.children.last() == Some(&child);
            }
            child = current;
            parent = node.parent;
        }
        false
    }

    /// 与前一部分之间的 TeX 间距（em）。
    pub fn spacing(&self, id: Id) -> f64 {
        let node = &self.nodes[id];
        let Some((before, level)) = node.previous else {
            return 0.0;
        };
        let own = node.class.unwrap_or(class::ORD);
        if before == class::NONE || own == class::NONE {
            return 0.0;
        }
        let space = SPACING[before as usize][own as usize];
        if space >= 0 && (level > 0 || self.level(id) > 0) {
            return 0.0;
        }
        [0.0, 3.0, 4.0, 5.0][usize::from(space.unsigned_abs())] / 18.0
    }
}

impl Node {
    pub fn attribute(&self, name: &str) -> Option<&str> {
        let (_, value) = self.attributes.iter().rev().find(|(key, _)| *key == name)?;
        Some(value)
    }

    pub fn flag(&self, name: &str) -> Option<bool> {
        self.attribute(name).map(|value| value == "true")
    }

    /// `menclose` 的线型名称。
    pub fn notations(&self) -> impl Iterator<Item = &str> {
        self.attribute("notation").unwrap_or_default().split(' ')
    }
}

/// 换行与制表当作空格，连续的空格合成一个，首尾的去掉。
fn token_text(text: &str) -> String {
    let words = text.split([' ', '\t', '\n', '\r']);
    words
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// 一个字符，后面可以带组合用的附加符号。
fn is_single_character(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some()
        && chars.all(|c| {
            matches!(c, '\u{300}'..='\u{36F}' | '\u{1AB0}'..='\u{1ABE}' | '\u{1DC0}'..='\u{1DFF}' | '\u{20D0}'..='\u{20EF}')
        })
}

/// 撇号、上标数字一类本身就在上标位置的字符。
fn is_pseudo_script(c: char) -> bool {
    matches!(
        c,
        '"' | '\'' | '*' | '`' | 'ª' | '°' | '²'..='´' | '¹' | 'º'
            | '\u{2018}'..='\u{201F}'
            | '\u{2032}'..='\u{2037}'
            | '\u{2057}'
            | '\u{2070}' | '\u{2071}'
            | '\u{2074}'..='\u{207F}'
            | '\u{2080}'..='\u{208E}'
    )
}

fn is_accent(c: char) -> bool {
    matches!(
        c,
        '´' | '`' | '¨' | '~' | '¯' | '^'
            | '\u{300}'..='\u{304}' | '\u{306}'..='\u{308}' | '\u{30A}' | '\u{30C}'
            | '\u{2C6}' | '\u{2C7}' | '\u{2C9}'..='\u{2CB}' | '\u{2D8}'..='\u{2DA}' | '\u{2DC}'
            | '\u{20D0}' | '\u{20D1}' | '\u{20D6}' | '\u{20D7}' | '\u{20DB}' | '\u{20DC}' | '\u{20E1}'
    )
}
