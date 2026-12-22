//! Where the parts of a block go. A top-level block is laid out by itself, in
//! coordinates from its own top left.

use std::{
    collections::{HashMap, HashSet},
    ops::Range,
    rc::Rc,
    sync::Arc,
};

use gpui_kit::{RenderImage, Rgba};
use quirekit_markdown::reading::{
    ColumnAlign, Definition, Inline, ListItem, Marks, ReadBlock, Text,
};
use quirekit_text::paragraph::{Paragraph, Rect};

use super::{
    code::{self, Code},
    formula::{self, hash},
    palette::Palette,
    text::{Length, Look, Memo, Side, TextSpec, TextSystem, UNLIMITED, natural_width},
};

const SIZE: f32 = 14.;
const LINE: f32 = 22.;
const MONO: f32 = 12.;
const INDENT: f32 = 21.;
/// Between the blocks of a list item.
const TIGHT: f32 = 4.;
const GAP: f32 = 8.;
/// Space beside inline code.
const CHIP: f32 = 4.2;
const CELL: (f32, f32) = (16., 12.);
/// The narrowest table column.
const COLUMN: f32 = 94.;
const CODE_HEADER: f32 = 37.;

/// What a block has to show.
#[derive(Default)]
pub(super) struct Laid {
    pub height: f32,
    /// Space kept above and below it.
    pub above: f32,
    pub below: f32,
    pub shapes: Vec<Shape>,
    pub leaves: Vec<Leaf>,
    /// List numbers, which cannot be selected.
    pub labels: Vec<(f32, f32, Rc<Paragraph>)>,
    pub scrolls: Vec<Scroll>,
    pub codes: Vec<Rc<Code>>,
    pub widgets: Vec<Widget>,
    /// The addresses of its images.
    pub images: HashSet<String>,
    memo: Memo,
}

pub(super) struct Shape {
    pub rect: Rect,
    pub kind: ShapeKind,
    pub scroll: Option<usize>,
}

#[derive(Clone, Copy)]
pub(super) enum ShapeKind {
    Fill(Rgba),
    /// With rounded corners and an edge.
    Frame {
        fill: Rgba,
        edge: Rgba,
        radius: f32,
    },
    /// The mark of a finished task.
    Check(Rgba),
}

/// A part that moves sideways under a fixed window.
pub(super) struct Scroll {
    pub rect: Rect,
    pub content: f32,
}

/// Something to press, drawn by a control of its own.
pub(super) struct Widget {
    pub rect: Rect,
    pub kind: WidgetKind,
}

pub(super) enum WidgetKind {
    Copy(usize),
    /// Opens and closes the part with this number.
    Fold {
        part: usize,
        open: bool,
        label: String,
        /// The whole row answers, not only the arrow.
        row: bool,
    },
}

/// Where a link leads.
#[derive(Clone, PartialEq, Debug)]
pub(super) enum Target {
    /// An address for outside; empty while it is still arriving.
    Address(String),
    /// The definition of a footnote.
    Note(u32),
    /// The first use of a footnote.
    NoteUse(u32),
}

/// Text that is selected as one stretch.
pub(super) struct Leaf {
    pub rect: Rect,
    pub body: Body,
    pub links: Vec<(Range<usize>, Target)>,
    /// Inline code.
    pub chips: Vec<Range<usize>>,
    /// What single characters are copied as.
    pub swaps: Vec<(usize, String)>,
    /// What is copied between the leaf before and this one.
    pub gap: &'static str,
    pub scroll: Option<usize>,
}

pub(super) enum Body {
    Text(String, Rc<Paragraph>),
    /// A line of the code with this number.
    Line(Rc<Code>, usize),
}

impl Leaf {
    pub fn text(&self) -> &str {
        match &self.body {
            Body::Text(text, _) => text,
            Body::Line(code, line) => code.line(*line),
        }
    }

    pub fn len(&self) -> usize {
        self.text().encode_utf16().count()
    }

    pub fn paragraph(&self, system: &mut TextSystem) -> Rc<Paragraph> {
        match &self.body {
            Body::Text(_, paragraph) => paragraph.clone(),
            Body::Line(code, line) => code.paragraph(*line, system),
        }
    }

    /// What `range` is copied as.
    pub fn copied(&self, range: Range<usize>) -> String {
        let units: Vec<u16> = self.text().encode_utf16().collect();
        let (mut result, mut at) = (String::new(), range.start);
        let end = range.end.min(units.len());
        for (position, swap) in &self.swaps {
            if (at..end).contains(position) {
                result.push_str(&String::from_utf16_lossy(&units[at..*position]));
                result.push_str(swap);
                at = position + 1;
            }
        }
        if at < end {
            result.push_str(&String::from_utf16_lossy(&units[at..end]));
        }
        result
    }
}

/// What the layout depends on besides the block.
pub(super) struct Setting<'a> {
    pub system: &'a mut TextSystem,
    pub palette: Palette,
    /// Parts folded or unfolded by the reader.
    pub folds: &'a HashMap<usize, bool>,
    /// Code has no frame and no title.
    pub bare: bool,
    /// Images that have arrived, by address.
    pub images: &'a HashMap<String, Option<Arc<RenderImage>>>,
}

pub(super) fn image_id(url: &str) -> u64 {
    hash(url.as_bytes())
}

/// Lays `block` out, taking from `old` what is set the same.
pub(super) fn lay_out(
    block: &ReadBlock,
    width: f32,
    setting: Setting<'_>,
    old: Option<&Laid>,
) -> Laid {
    let ink = setting.palette.text;
    let mut builder = Builder {
        setting,
        old,
        laid: Laid::default(),
        y: 0.,
        ink,
        tight: false,
        depths: (0, 0),
        scroll: None,
        gap: "\n\n",
        parts: 0,
    };
    let (above, below) = builder.margins(block);
    builder.block(block, 0., width);
    builder.laid.height = builder.y;
    (builder.laid.above, builder.laid.below) = (above, below);
    builder.laid
}

struct Builder<'a> {
    setting: Setting<'a>,
    old: Option<&'a Laid>,
    laid: Laid,
    y: f32,
    ink: Rgba,
    /// Within a list item.
    tight: bool,
    /// How deep in bulleted and in numbered lists.
    depths: (usize, usize),
    scroll: Option<usize>,
    gap: &'static str,
    parts: usize,
}

/// Text ready to be set.
#[derive(Default)]
struct Composed {
    text: String,
    units: usize,
    spans: Vec<(String, Look)>,
    links: Vec<(Range<usize>, Target)>,
    chips: Vec<Range<usize>>,
    swaps: Vec<(usize, String)>,
}

impl Composed {
    fn push(&mut self, text: &str, look: Look) {
        self.text.push_str(text);
        self.units += text.encode_utf16().count();
        match self.spans.last_mut() {
            Some((before, last)) if *last == look && look.object.is_none() => {
                before.push_str(text);
            }
            _ => self.spans.push((text.to_owned(), look)),
        }
    }

    /// A character that is copied as something else.
    fn swap(&mut self, character: &str, copied: &str, look: Look) {
        self.swaps.push((self.units, copied.to_owned()));
        self.push(character, look);
    }
}

fn is_ideograph(character: Option<char>) -> bool {
    character.is_some_and(|c| c >= '\u{2e80}' && c.is_alphabetic())
}

/// `1`, `a` or `i`, by how deep the list is.
fn ordinal(number: u32, depth: usize) -> String {
    match depth % 3 {
        1 if number > 0 => {
            let (mut number, mut letters) = (number, Vec::new());
            while number > 0 {
                letters.push(char::from(b'a' + ((number - 1) % 26) as u8));
                number = (number - 1) / 26;
            }
            letters.iter().rev().collect()
        }
        2 if (1..4000).contains(&number) => {
            let numerals = [
                (1000, "m"),
                (900, "cm"),
                (500, "d"),
                (400, "cd"),
                (100, "c"),
                (90, "xc"),
                (50, "l"),
                (40, "xl"),
                (10, "x"),
                (9, "ix"),
                (5, "v"),
                (4, "iv"),
                (1, "i"),
            ];
            let (mut number, mut result) = (number, String::new());
            for (value, numeral) in numerals {
                while number >= value {
                    result.push_str(numeral);
                    number -= value;
                }
            }
            result
        }
        _ => number.to_string(),
    }
}

impl Builder<'_> {
    fn palette(&self) -> Palette {
        self.setting.palette
    }

    /// The space above and below a block.
    fn margins(&self, block: &ReadBlock) -> (f32, f32) {
        let around = |space| (space, space);
        match block {
            ReadBlock::Heading { .. } => (16., GAP),
            ReadBlock::Code { .. } => around(16.),
            ReadBlock::Rule => around(24.),
            ReadBlock::Math { .. } => around(14.),
            ReadBlock::Paragraph(_) | ReadBlock::List { .. } if self.tight => around(TIGHT),
            _ => around(GAP),
        }
    }

    fn blocks(&mut self, blocks: &[ReadBlock], x: f32, width: f32) {
        let mut below = None::<f32>;
        for block in blocks {
            let (above, next) = self.margins(block);
            if let Some(below) = below {
                self.y += below.max(above);
                self.gap = if self.tight { "\n" } else { "\n\n" };
            }
            below = Some(next);
            self.block(block, x, width);
        }
    }

    fn look(&self) -> Look {
        Look::new(SIZE, self.ink)
    }

    fn block(&mut self, block: &ReadBlock, x: f32, width: f32) {
        let width = width.max(40.);
        match block {
            ReadBlock::Paragraph(text) => self.text(text, self.look(), LINE, x, width),
            ReadBlock::Heading { level, text } => {
                let (size, line) = match level {
                    1 => (28., 36.),
                    2 => (20., 28.),
                    _ => (16., 24.),
                };
                let look = Look {
                    bold: true,
                    ..Look::new(size, self.ink)
                };
                self.text(text, look, line, x, width);
            }
            ReadBlock::Quote(blocks) => {
                let top = self.y;
                let secondary = self.palette().secondary;
                let ink = std::mem::replace(&mut self.ink, secondary);
                let tight = std::mem::take(&mut self.tight);
                self.blocks(blocks, x + 18., width - 18.);
                (self.ink, self.tight) = (ink, tight);
                let bar = self.palette().bar;
                let rect = rect(x, top, 2., self.y - top);
                let kind = ShapeKind::Frame {
                    fill: bar,
                    edge: bar,
                    radius: 1.,
                };
                self.shape(rect, kind);
            }
            ReadBlock::Callout {
                kind,
                title,
                blocks,
            } => self.callout(kind, title.as_deref(), blocks, x, width),
            ReadBlock::List { start, items } => self.list(*start, items, x, width),
            ReadBlock::Code { language, code, .. } => {
                self.code(language.as_deref(), code, x, width);
            }
            ReadBlock::Table {
                aligns,
                header,
                rows,
            } => self.table(aligns, header, rows, x, width),
            ReadBlock::Math { latex, closed } => self.math(latex, *closed, x, width),
            ReadBlock::Definitions(parts) => self.definitions(parts, x, width),
            ReadBlock::Footnote { number, blocks } => {
                let mut composed = Composed::default();
                let link = Look {
                    ink: self.palette().link.into(),
                    underline: true,
                    ..self.look()
                };
                composed.push(&format!("[{number}] ↩"), link);
                composed
                    .links
                    .push((0..composed.units, Target::NoteUse(*number)));
                self.composed(composed, self.look(), LINE, Side::Left, x, width);
                self.y += GAP;
                self.gap = "\n";
                self.blocks(blocks, x, width);
            }
            ReadBlock::Rule => {
                let line = self.palette().line;
                self.shape(rect(x, self.y, width, 1.), ShapeKind::Fill(line));
                self.y += 1.;
            }
            ReadBlock::Source(source) => self.source(source, x, width),
        }
    }

    /// Text shown as written.
    fn source(&mut self, source: &str, x: f32, width: f32) {
        let look = Look {
            mono: true,
            ..Look::new(13., self.palette().secondary)
        };
        let mut composed = Composed::default();
        composed.push(source, look);
        self.composed(composed, look, 20., Side::Left, x, width);
    }

    fn shape(&mut self, rect: Rect, kind: ShapeKind) {
        let scroll = self.scroll;
        self.laid.shapes.push(Shape { rect, kind, scroll });
    }

    fn set(&mut self, spec: TextSpec) -> Rc<Paragraph> {
        if let Some(known) = self.laid.memo.get(&spec) {
            return known.clone();
        }
        let old = self.old.and_then(|old| old.memo.get(&spec).cloned());
        let paragraph = old.unwrap_or_else(|| self.setting.system.set(&spec));
        self.laid.memo.insert(spec, paragraph.clone());
        paragraph
    }

    /// The width of a space.
    fn space(&mut self, look: Look) -> f32 {
        let spec = TextSpec {
            spans: vec![("\u{a0}".to_owned(), look)],
            base: look,
            line: LINE.into(),
            width: UNLIMITED.into(),
            align: Side::Left,
        };
        natural_width(&self.set(spec))
    }

    fn text(&mut self, text: &Text, look: Look, line: f32, x: f32, width: f32) {
        let composed = self.compose(text, look, width);
        self.composed(composed, look, line, Side::Left, x, width);
    }

    fn compose(&mut self, text: &Text, base: Look, width: f32) -> Composed {
        let palette = self.palette();
        let mut out = Composed::default();
        for (index, piece) in text.0.iter().enumerate() {
            let has = |mark| piece.marks.contains(mark);
            let size = base.size.get();
            let mut look = Look {
                bold: base.bold || has(Marks::BOLD),
                italic: has(Marks::ITALIC),
                strike: has(Marks::STRIKE),
                underline: has(Marks::UNDERLINE),
                background: has(Marks::HIGHLIGHT).then(|| palette.highlight.into()),
                ..base
            };
            if has(Marks::SUBSCRIPT) || has(Marks::SUPERSCRIPT) {
                let up = has(Marks::SUPERSCRIPT);
                look.size = (size * 0.75).into();
                look.shift = (size * 0.75 * if up { 0.5 } else { -0.25 }).into();
            }
            if piece.link.is_some() {
                look.ink = palette.link.into();
                look.underline = true;
            }
            let from = out.units;
            match &piece.content {
                Inline::Text(text) => out.push(text, look),
                Inline::Break => out.push("\n", look),
                Inline::Code(code) => {
                    let mono = Look {
                        mono: true,
                        size: (size * MONO / SIZE).into(),
                        ..look
                    };
                    // A space that does not break, set to the width wanted,
                    // keeps the edge of the code on its line.
                    let plain = Look {
                        underline: false,
                        strike: false,
                        ..base
                    };
                    let space = Look {
                        spacing: (CHIP - self.space(plain)).into(),
                        ..plain
                    };
                    if is_ideograph(out.text.chars().next_back()) {
                        out.swap("\u{200b}", "", base);
                    }
                    let start = out.units;
                    out.swap("\u{a0}", "", space);
                    out.push(code, mono);
                    out.swap("\u{a0}", "", space);
                    out.chips.push(start..out.units);
                    let next = text.0.get(index + 1).map(|piece| &piece.content);
                    if let Some(Inline::Text(next)) = next
                        && is_ideograph(next.chars().next())
                    {
                        out.swap("\u{200b}", "", base);
                    }
                }
                Inline::Math(latex) => {
                    let em = look.size.get() * formula::INLINE;
                    match self.setting.system.figure(latex, false, em) {
                        Some((id, figure)) => {
                            let (height, depth) = figure.room(em);
                            let size = [figure.width, height, depth];
                            let object = Look {
                                object: Some((id, size.map(Length::from))),
                                ..look
                            };
                            out.swap("\u{fffc}", &format!("${latex}$"), object);
                        }
                        None => out.push(&format!("${latex}$"), Look { mono: true, ..look }),
                    }
                }
                Inline::Image { url, alt } => {
                    self.laid.images.insert(url.clone());
                    let image = self.setting.images.get(url).and_then(Option::as_ref);
                    match image {
                        Some(image) => {
                            let natural = image.size(0);
                            let (w, h) = (natural.width.0 as f32, natural.height.0 as f32);
                            let shown = w.min(width);
                            let size = [shown, h * shown / w.max(1.), 0.];
                            let object = Look {
                                object: Some((image_id(url), size.map(Length::from))),
                                ..look
                            };
                            out.swap("\u{fffc}", alt, object);
                        }
                        None => {
                            let shown = if alt.is_empty() { url } else { alt };
                            let ink = palette.secondary.into();
                            out.push(shown, Look { ink, ..look });
                        }
                    }
                }
                Inline::Footnote(number) => {
                    let note = Look {
                        size: (size * 0.75).into(),
                        shift: (size * 0.75 * 0.5).into(),
                        ink: palette.link.into(),
                        underline: true,
                        ..look
                    };
                    out.push(&number.to_string(), note);
                    out.links.push((from..out.units, Target::Note(*number)));
                    continue;
                }
            }
            if let Some(link) = &piece.link {
                let target = Target::Address(link.url.clone());
                match out.links.last_mut() {
                    Some((range, last)) if range.end == from && *last == target => {
                        range.end = out.units;
                    }
                    _ => out.links.push((from..out.units, target)),
                }
            }
        }
        out
    }

    fn spec(composed: &Composed, base: Look, line: f32, side: Side, width: f32) -> TextSpec {
        TextSpec {
            spans: composed.spans.clone(),
            base,
            line: line.into(),
            width: width.into(),
            align: side,
        }
    }

    fn composed(
        &mut self,
        composed: Composed,
        base: Look,
        line: f32,
        side: Side,
        x: f32,
        width: f32,
    ) {
        let paragraph = self.set(Self::spec(&composed, base, line, side, width));
        let height = paragraph.height().max(line);
        self.laid.leaves.push(Leaf {
            rect: rect(x, self.y, width, height),
            body: Body::Text(composed.text, paragraph),
            links: composed.links,
            chips: composed.chips,
            swaps: composed.swaps,
            gap: std::mem::replace(&mut self.gap, "\n"),
            scroll: self.scroll,
        });
        self.y += height;
    }

    fn list(&mut self, start: Option<u32>, items: &[ListItem], x: f32, width: f32) {
        let depth = match start {
            Some(_) => self.depths.1,
            None => self.depths.0,
        };
        let tight = std::mem::replace(&mut self.tight, true);
        *match start {
            Some(_) => &mut self.depths.1,
            None => &mut self.depths.0,
        } += 1;
        for (index, item) in items.iter().enumerate() {
            if index > 0 {
                self.y += TIGHT;
                self.gap = "\n";
            }
            let top = self.y;
            let mut inset = INDENT;
            match (item.task, start) {
                (Some(done), _) => {
                    self.task(done, x + INDENT, top);
                    inset += 25.;
                }
                (None, Some(start)) => {
                    let number = start.saturating_add(index as u32);
                    let look = self.look();
                    let spec = TextSpec {
                        spans: vec![(format!("{}.", ordinal(number, depth)), look)],
                        base: look,
                        line: LINE.into(),
                        width: UNLIMITED.into(),
                        align: Side::Left,
                    };
                    let label = self.set(spec);
                    let at = x + INDENT - 4. - natural_width(&label);
                    self.laid.labels.push((at, top, label));
                }
                (None, None) => {
                    let (clear, ink) = (Rgba { a: 0., ..self.ink }, self.ink);
                    let (fill, radius) = match depth {
                        0 => (ink, 2.5),
                        1 => (clear, 2.5),
                        _ => (ink, 0.),
                    };
                    let dot = rect(x + INDENT - 13., top + LINE / 2. - 2.5, 5., 5.);
                    let kind = ShapeKind::Frame {
                        fill,
                        edge: ink,
                        radius,
                    };
                    self.shape(dot, kind);
                }
            }
            self.blocks(&item.blocks, x + inset, width - inset);
            self.y = self.y.max(top + LINE);
        }
        self.tight = tight;
        *match start {
            Some(_) => &mut self.depths.1,
            None => &mut self.depths.0,
        } -= 1;
    }

    fn task(&mut self, done: bool, x: f32, top: f32) {
        let palette = self.palette();
        let square = rect(x, top + 3., 16., 16.);
        let clear = Rgba {
            a: 0.,
            ..palette.text
        };
        let (fill, edge) = match done {
            true => (palette.checked, palette.checked),
            false => (clear, palette.unchecked),
        };
        let radius = 4.;
        self.shape(square, ShapeKind::Frame { fill, edge, radius });
        if done {
            self.shape(square, ShapeKind::Check(palette.check));
        }
    }

    /// The number of the next part that folds, and whether it is open.
    fn part(&mut self, open: bool) -> (usize, bool) {
        self.parts += 1;
        let part = self.parts - 1;
        let chosen = self.setting.folds.get(&part).copied();
        (part, chosen.unwrap_or(open))
    }

    fn callout(
        &mut self,
        kind: &str,
        title: Option<&str>,
        blocks: &[ReadBlock],
        x: f32,
        width: f32,
    ) {
        let (fill, edge) = self.palette().callout(kind);
        let top = self.y;
        let frame = self.laid.shapes.len();
        self.shape(rect(x, top, width, 0.), ShapeKind::Fill(fill));
        let folds = kind == "details";
        let title = title.map_or_else(
            || {
                let shown = match kind {
                    "note" => "说明",
                    "tip" => "提示",
                    "important" => "重要",
                    "warning" => "注意",
                    "caution" | "danger" => "警告",
                    "info" => "信息",
                    "success" => "成功",
                    "decision" => "决定",
                    "details" => "详情",
                    other => other,
                };
                shown.to_owned()
            },
            str::to_owned,
        );
        self.y += 13.;
        let (inner, inner_width) = (x + 17., width - 34.);
        let look = Look {
            bold: true,
            ..self.look()
        };
        let mut composed = Composed::default();
        composed.push(&title, look);
        let title_width = inner_width - if folds { 24. } else { 0. };
        self.composed(composed, look, LINE, Side::Left, inner, title_width);
        let mut open = true;
        if folds {
            let part;
            (part, open) = self.part(false);
            self.laid.widgets.push(Widget {
                rect: rect(x, top, width, self.y + 13. - top),
                kind: WidgetKind::Fold {
                    part,
                    open,
                    label: title,
                    row: true,
                },
            });
        }
        self.y += 12.;
        if open && !blocks.is_empty() {
            let tight = std::mem::take(&mut self.tight);
            self.blocks(blocks, inner, inner_width);
            self.tight = tight;
            self.y += 16.;
        }
        self.y += 1.;
        self.laid.shapes[frame] = Shape {
            rect: rect(x, top, width, self.y - top),
            kind: ShapeKind::Frame {
                fill,
                edge,
                radius: 6.,
            },
            scroll: self.scroll,
        };
    }

    fn definitions(&mut self, parts: &[Definition], x: f32, width: f32) {
        for (index, part) in parts.iter().enumerate() {
            if index > 0 {
                self.gap = "\n";
            }
            match part {
                Definition::Term(text) => {
                    if index > 0 {
                        self.y += GAP;
                    }
                    let look = Look {
                        bold: true,
                        ..self.look()
                    };
                    self.text(text, look, LINE, x, width);
                }
                Definition::Description(blocks) => {
                    self.y += 6.;
                    self.blocks(blocks, x + 16., width - 16.);
                }
            }
        }
    }

    fn math(&mut self, latex: &str, closed: bool, x: f32, width: f32) {
        let em = SIZE * formula::INLINE;
        let figure = match closed {
            true => self.setting.system.figure(latex, true, em),
            false => None,
        };
        let Some((id, figure)) = figure else {
            let end = if closed { "\n$$" } else { "" };
            return self.source(&format!("$$\n{latex}{end}"), x, width);
        };
        let size = [figure.width, figure.height, figure.depth];
        let mut composed = Composed::default();
        let object = Look {
            object: Some((id, size.map(Length::from))),
            ..self.look()
        };
        composed.swap("\u{fffc}", &format!("$$\n{latex}\n$$"), object);
        let outer = self.enter(x, width, figure.width);
        let line = figure.height.max(LINE);
        let width = width.max(figure.width);
        self.composed(composed, self.look(), line, Side::Center, x, width);
        if self.scroll != outer {
            // Room for the scroll bar.
            self.y += 8.;
        }
        self.leave(outer);
    }

    /// Starts a part as wide as `content` that scrolls within `width`, when
    /// that is needed.
    fn enter(&mut self, x: f32, width: f32, content: f32) -> Option<usize> {
        let outer = self.scroll;
        if content > width + 0.5 && outer.is_none() {
            self.scroll = Some(self.laid.scrolls.len());
            let rect = rect(x, self.y, width, 0.);
            self.laid.scrolls.push(Scroll { rect, content });
        }
        outer
    }

    /// Ends what [`enter`](Self::enter) started.
    fn leave(&mut self, outer: Option<usize>) {
        if self.scroll != outer
            && let Some(scroll) = self.laid.scrolls.last_mut()
        {
            scroll.rect.height = self.y - scroll.rect.y;
        }
        self.scroll = outer;
    }

    fn code(&mut self, language: Option<&str>, text: &str, x: f32, width: f32) {
        let palette = self.palette();
        let index = self.laid.codes.len();
        let old = self.old.and_then(|old| old.codes.get(index));
        let old = old.filter(|old| old.dark == palette.dark);
        let code = Rc::new(Code::new(
            text.to_owned(),
            language.map(str::to_owned),
            (palette.text, palette.dark),
            old.map(|old| &**old),
        ));
        self.laid.codes.push(code.clone());
        if self.setting.bare {
            self.lines(&code, x, width, 0.);
            return;
        }
        let (part, open) = self.part(true);
        let top = self.y;
        let body = match open {
            true => 24. + code::LINE * code.line_count() as f32,
            false => 0.,
        };
        let height = CODE_HEADER + 1. + body;
        let clear = Rgba {
            a: 0.,
            ..palette.text
        };
        if open {
            let inside = rect(x + 1., top + CODE_HEADER, width - 2., body);
            self.shape(inside, ShapeKind::Fill(palette.code));
            let line = rect(x, top + CODE_HEADER, width, 1.);
            self.shape(line, ShapeKind::Fill(palette.frame));
        }
        let frame = ShapeKind::Frame {
            fill: clear,
            edge: palette.frame,
            radius: 6.,
        };
        self.shape(rect(x, top, width, height), frame);

        let look = Look::new(13., palette.secondary);
        let name = language.unwrap_or("text").to_owned();
        let label = self.set(TextSpec {
            spans: vec![(name.clone(), look)],
            base: look,
            line: LINE.into(),
            width: UNLIMITED.into(),
            align: Side::Left,
        });
        self.laid.labels.push((x + 17., top + 8., label));
        let button = |from_right: f32| rect(x + width - from_right, top + 5., 28., 28.);
        self.laid.widgets.push(Widget {
            rect: button(33.),
            kind: WidgetKind::Copy(index),
        });
        self.laid.widgets.push(Widget {
            rect: button(65.),
            kind: WidgetKind::Fold {
                part,
                open,
                label: name,
                row: false,
            },
        });
        if !open {
            self.y = top + height;
            return;
        }

        self.y = top + CODE_HEADER + 13.;
        self.lines(&code, x + 1., width - 2., 16.);
        self.y = top + height;
    }

    /// The lines of `code`, with `inset` beside them.
    fn lines(&mut self, code: &Rc<Code>, x: f32, width: f32, inset: f32) {
        let widest = self.set(code.plain(code.widest()));
        let content = natural_width(&widest) + inset * 2.;
        let outer = self.enter(x, width, content);
        for line in 0..code.line_count() {
            let gap = std::mem::replace(&mut self.gap, "\n");
            self.laid.leaves.push(Leaf {
                rect: rect(
                    x + inset,
                    self.y,
                    content.max(width) - inset * 2.,
                    code::LINE,
                ),
                body: Body::Line(code.clone(), line),
                links: Vec::new(),
                chips: Vec::new(),
                swaps: Vec::new(),
                gap: if line > 0 { "\n" } else { gap },
                scroll: self.scroll,
            });
            self.y += code::LINE;
        }
        self.leave(outer);
    }

    fn table(
        &mut self,
        aligns: &[ColumnAlign],
        header: &[Text],
        rows: &[Vec<Text>],
        x: f32,
        width: f32,
    ) {
        let palette = self.palette();
        let plain = self.look();
        let strong = Look {
            bold: true,
            ..plain
        };
        let all = std::iter::once((header, strong)).chain(rows.iter().map(|row| (&row[..], plain)));
        let mut cells: Vec<Vec<(Composed, Look)>> = Vec::new();
        for (row, look) in all {
            let row = row
                .iter()
                .map(|cell| (self.compose(cell, look, width / 2.), look));
            cells.push(row.collect());
        }
        // As browsers size columns: each at least as wide as its longest word,
        // the rest shared by how much wider the text wants to be.
        let mut least = vec![COLUMN; aligns.len()];
        let mut most = vec![COLUMN; aligns.len()];
        for row in &cells {
            for (column, (cell, look)) in row.iter().enumerate() {
                let spec = |width| Self::spec(cell, *look, LINE, Side::Left, width);
                let wide = natural_width(&self.set(spec(UNLIMITED))) + 2. * CELL.0 + 1.;
                most[column] = most[column].max(wide);
                if wide > least[column] {
                    let narrow = natural_width(&self.set(spec(1.))) + 2. * CELL.0 + 1.;
                    least[column] = least[column].max(narrow);
                }
            }
        }
        let widths = share(&least, &most, width);
        let content: f32 = widths.iter().sum();
        let outer = self.enter(x, width, content);
        for (index, row) in cells.into_iter().enumerate() {
            let top = self.y;
            let shape = self.laid.shapes.len();
            let fill = match index {
                0 => Some(palette.subtle),
                _ if index % 2 == 0 => Some(palette.stripe),
                _ => None,
            };
            if let Some(fill) = fill {
                self.shape(rect(x, top, content, 0.), ShapeKind::Fill(fill));
            }
            let (mut left, mut bottom) = (x, top);
            let first = self.laid.leaves.len();
            for (column, (cell, look)) in row.into_iter().enumerate() {
                self.y = top + CELL.1;
                if column > 0 {
                    self.gap = "\t";
                } else if index > 0 {
                    self.gap = "\n";
                }
                let side = match aligns[column] {
                    ColumnAlign::Left => Side::Left,
                    ColumnAlign::Center => Side::Center,
                    ColumnAlign::Right => Side::Right,
                };
                let inside = widths[column] - 2. * CELL.0;
                self.composed(cell, look, LINE, side, left + CELL.0, inside);
                bottom = bottom.max(self.y + CELL.1);
                left += widths[column];
            }
            // Cells stand in the middle of their row.
            for leaf in &mut self.laid.leaves[first..] {
                leaf.rect.y = top + (bottom - top - leaf.rect.height) / 2.;
            }
            if fill.is_some() {
                self.laid.shapes[shape].rect.height = bottom - top;
            }
            self.y = bottom;
        }
        self.leave(outer);
    }
}

/// Column widths between `least` and `most` that fill `width` if they can.
fn share(least: &[f32], most: &[f32], width: f32) -> Vec<f32> {
    let (low, high): (f32, f32) = (least.iter().sum(), most.iter().sum());
    if high <= width {
        return most
            .iter()
            .map(|most| most * width / high.max(1.))
            .collect();
    }
    if low >= width {
        return least.to_vec();
    }
    let part = (width - low) / (high - low);
    let pairs = least.iter().zip(most);
    pairs
        .map(|(least, most)| least + (most - least) * part)
        .collect()
}

pub(super) fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}
