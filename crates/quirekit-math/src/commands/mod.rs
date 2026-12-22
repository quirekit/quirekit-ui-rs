//! 插入命令的目录与搜索，对应 `packages/math` 的 `commands`。

mod names;
mod preview;

use std::{collections::HashSet, sync::OnceLock};

use icu_properties::{CodePointMapData, props::Script};

use crate::{
    geometry::Area,
    latex::{model::Document, parse_math_latex, symbols::SYMBOLS},
    templates::{Group, templates},
    visual::Direction,
};

pub use preview::template_preview;

/// 选中后插入一个模板，或一个符号。
#[derive(Debug, Clone)]
pub struct Command {
    /// 模板的 id，或 `symbol:` 加上符号。
    pub value: String,
    pub label: String,
    pub english: String,
    pub keywords: Vec<String>,
    pub group: Group,
    /// 图样，空位里填了例子。
    pub document: Document,
}

/// 全部命令：先是模板，再是每个符号一个。
pub fn commands() -> &'static [Command] {
    static COMMANDS: OnceLock<Vec<Command>> = OnceLock::new();
    COMMANDS.get_or_init(|| {
        let templates = templates().iter().map(|template| Command {
            value: template.id.clone(),
            label: template.label.clone(),
            english: template.english.clone(),
            keywords: template.keywords.iter().map(|&one| one.into()).collect(),
            group: template.group,
            document: template_preview(template),
        });
        templates.chain(symbols()).collect()
    })
}

fn symbols() -> impl Iterator<Item = Command> {
    let mut seen = HashSet::new();
    let single = |symbol: &str| symbol.chars().count() == 1;
    let named = |name: &str| name.chars().all(|c| c.is_ascii_alphabetic());
    let mut own = SYMBOLS.iter();
    std::iter::from_fn(move || {
        let found = own.find(|(name, value)| named(name) && single(value) && seen.insert(*value));
        found.map(|(name, value)| symbol(name, value))
    })
}

fn symbol(name: &str, value: &str) -> Command {
    let scripts = CodePointMapData::<Script>::new();
    let greek = value.chars().any(|c| scripts.get(c) == Script::Greek);
    let (label, english) = names::of_symbol(name, value);
    let kind = if greek {
        "希腊 greek"
    } else {
        "运算 operator"
    };
    Command {
        value: format!("symbol:{value}"),
        label,
        english,
        keywords: [name, value, kind, "符号 symbol"].map(str::to_owned).into(),
        group: if greek { Group::Greek } else { Group::Symbols },
        document: parse_math_latex(&format!("\\{name}")).expect("符号命令可以解析"),
    }
}

impl Command {
    /// 名称和别名里是否有 `query` 的每个词。
    pub fn matches(&self, query: &str) -> bool {
        let own = [&self.label, &self.english];
        let all: Vec<_> = own.into_iter().chain(&self.keywords).cloned().collect();
        let text = all.join(" ").to_lowercase();
        let query = query.to_lowercase();
        query.split_whitespace().all(|word| text.contains(word))
    }
}

/// 没有输入搜索词时 `\` 菜单列出的命令。
pub const FEATURED: [&str; 17] = [
    "fraction",
    "square-root",
    "cube-root",
    "superscript",
    "subscript",
    "square",
    "definite-integral",
    "summation",
    "function-sin",
    "integral",
    "product",
    "limit",
    "log-base",
    "matrix-bmatrix",
    "parentheses",
    "symbol:π",
    "symbol:∞",
];

/// 图库里按方向键走到的下一格，按各格实际的位置找最近的。
pub fn next_choice(tiles: &[Area], current: usize, direction: Direction) -> usize {
    let Some(origin) = tiles.get(current) else {
        return 0;
    };
    let (horizontal, sign) = match direction {
        Direction::Left => (true, -1.),
        Direction::Right => (true, 1.),
        Direction::Up => (false, -1.),
        Direction::Down => (false, 1.),
        _ => return current,
    };
    let center = |tile: &Area| [tile.left + tile.width / 2., tile.top + tile.height / 2.];
    let [x, y] = center(origin);
    let mut nearest = (f64::INFINITY, current);
    for (index, tile) in tiles.iter().enumerate() {
        let [own_x, own_y] = center(tile);
        let (dx, dy) = (own_x - x, own_y - y);
        let (along, across) = if horizontal { (dx, dy) } else { (dy, dx) };
        let same_row = across.abs() <= origin.height.max(tile.height) / 2.;
        if along * sign <= 1. || horizontal && !same_row {
            continue;
        }
        let score = along.abs() + across.abs() * 2.;
        if score < nearest.0 {
            nearest = (score, index);
        }
    }
    nearest.1
}
