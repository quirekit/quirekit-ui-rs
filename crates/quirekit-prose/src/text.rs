//! Setting and painting text. Paragraphs are laid out by `quirekit-text`, as
//! the editor's are, and painted glyph by glyph.

use std::{collections::HashMap, rc::Rc, sync::Arc};

use gpui_kit::{
    App, BorrowAppContext as _, Bounds, FillOptions, FillRule, Font, FontId, FontStyle, FontWeight,
    GlyphId, Hsla, PathBuilder, PathStyle, Pixels, Point, Rgba, SharedString, TextRun, Window,
    font, point, px, rgba, size,
};
use quirekit_text::{
    outline::{PathStep, glyph_outline},
    paragraph::{
        Align, CjkSpacing, Direction, Effects, GlyphRun, Ink, InlineObject, LineHeight, Paragraph,
        ParagraphStyle, Rect, ScriptFamilies, Span, SpanStyle, Strike, TextEngine, Underline,
    },
};
use unicode_segmentation::UnicodeSegmentation;

use super::code::Colors;
use super::formula::Figure;

// Symbols such as arrows have no script to find a font by, so fonts that have
// them are named.
const SANS: &str = "system-ui, \"PingFang SC\", \"Microsoft YaHei\", \"Noto Sans CJK SC\", \
                    \"Apple Symbols\", \"Segoe UI Symbol\", \"Noto Sans Symbols 2\", \
                    \"Zapf Dingbats\", \"STIX Two Math\", sans-serif";
const MONO: &str = "\"JetBrains Mono\", \"SF Mono\", Menlo, Consolas, \"DejaVu Sans Mono\", \
                    \"PingFang SC\", \"Microsoft YaHei\", \"Noto Sans CJK SC\", \
                    \"Apple Symbols\", \"Segoe UI Symbol\", \"Apple Color Emoji\", \
                    \"Segoe UI Emoji\", monospace";
const EMOJI: &str = "\"Apple Color Emoji\", \"Segoe UI Emoji\", \"Noto Color Emoji\", sans-serif";
/// Wide enough that nothing wraps.
pub(super) const UNLIMITED: f32 = 1e6;
/// How much wider than its outline the platform draws a glyph's strokes.
pub(super) const DILATION: f32 = 0.3;
/// How far underlines are moved below where the engine sets them.
const UNDERLINE_OFFSET: f32 = 1.5;

/// A length that can be compared and hashed.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub(super) struct Length(u32);

impl From<f32> for Length {
    fn from(value: f32) -> Self {
        Self(value.to_bits())
    }
}

impl Length {
    pub fn get(self) -> f32 {
        f32::from_bits(self.0)
    }
}

/// How a span of text looks.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) struct Look {
    pub mono: bool,
    pub size: Length,
    pub bold: bool,
    pub italic: bool,
    pub ink: u32,
    /// Raised above the baseline.
    pub shift: Length,
    pub strike: bool,
    pub underline: bool,
    pub background: Option<u32>,
    /// Added after each character.
    pub spacing: Length,
    /// In place of the span's one character: identifier, width, height and
    /// depth below the baseline.
    pub object: Option<(u64, [Length; 3])>,
}

impl Look {
    pub fn new(size: f32, ink: Rgba) -> Look {
        Look {
            mono: false,
            size: size.into(),
            bold: false,
            italic: false,
            ink: ink.into(),
            shift: 0f32.into(),
            strike: false,
            underline: false,
            background: None,
            spacing: 0f32.into(),
            object: None,
        }
    }

    fn style(self) -> SpanStyle {
        SpanStyle {
            family: Arc::from(if self.mono { MONO } else { SANS }),
            line_scale: Default::default(),
            face_weight: None,
            scripts: ScriptFamilies::default(),
            size: self.size.get(),
            weight: if self.bold { 600. } else { 400. },
            italic: self.italic,
            ink: Ink(self.ink),
            effects: Effects {
                underline: self.underline.then(Underline::default),
                strike: match self.strike {
                    true => Strike::Single,
                    false => Strike::None,
                },
                background: self.background.map(Ink),
                shift: self.shift.get(),
                letter_spacing: self.spacing.get(),
                object: self
                    .object
                    .map(|(id, [width, height, depth])| InlineObject {
                        id,
                        width: width.get(),
                        height: height.get(),
                        depth: depth.get(),
                    }),
                ..Effects::default()
            },
        }
    }
}

/// All that decides how a paragraph is set.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub(super) struct TextSpec {
    pub spans: Vec<(String, Look)>,
    /// Of text outside of spans, and of an empty paragraph.
    pub base: Look,
    pub line: Length,
    pub width: Length,
    pub align: Side,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub(super) enum Side {
    #[default]
    Left,
    Center,
    Right,
}

/// Paragraphs already set, by what they were set from.
pub(super) type Memo = HashMap<TextSpec, Rc<Paragraph>>;

/// The fonts and formulas shared by all formatted text of the application.
pub(super) struct TextSystem {
    engine: TextEngine,
    faces: HashMap<(Arc<str>, u16, bool), FontId>,
    /// Formulas by the identifier of their object.
    pub figures: HashMap<u64, Option<Rc<Figure>>>,
    pub colors: Vec<Colors>,
}

impl gpui_kit::Global for TextSystem {}

impl TextSystem {
    pub fn new() -> Self {
        Self {
            engine: TextEngine::new(),
            faces: HashMap::new(),
            figures: HashMap::new(),
            colors: Vec::new(),
        }
    }

    pub fn add_fonts(&mut self, files: Vec<Vec<u8>>) {
        self.engine.add_fonts(files);
    }

    /// Runs `f` with the application's text system.
    pub fn with<R>(cx: &mut App, f: impl FnOnce(&mut Self, &mut App) -> R) -> R {
        if !cx.has_global::<Self>() {
            cx.set_global(Self::new());
        }
        cx.update_global(f)
    }

    pub fn set(&mut self, spec: &TextSpec) -> Rc<Paragraph> {
        let spans: Vec<_> = spec
            .spans
            .iter()
            .flat_map(|(text, look)| {
                let wide = Look {
                    spacing: (look.spacing.get() + emoji_excess(look.size.get())).into(),
                    ..*look
                };
                parts(text).map(move |(text, emoji)| {
                    let mut style = if emoji { wide } else { *look }.style();
                    if emoji {
                        // Some of them are symbols in text fonts as well.
                        style.family = Arc::from(EMOJI);
                    }
                    Span { text, style }
                })
            })
            .collect();
        let style = ParagraphStyle {
            base: spec.base.style(),
            line_height: LineHeight::Exact(spec.line.get()),
            end: None,
            line_grid: None,
            width: spec.width.get(),
            align: match spec.align {
                Side::Left => Align::Start,
                Side::Center => Align::Center,
                Side::Right => Align::End,
            },
            first_line: 0.,
            marker: None,
            tabs: None,
            cjk_spacing: CjkSpacing::default(),
            exclusions: Vec::new(),
            direction: Direction::Auto,
            upright: false,
        };
        Rc::new(self.engine.paragraph(&spans, &style))
    }

    /// The font to paint `run` with. Color faces are not found by name, only
    /// by shaping an emoji.
    fn font(&mut self, run: &GlyphRun, window: &Window) -> FontId {
        let face = &run.face;
        let key = (Arc::from(&*face.postscript), face.weight, face.italic);
        *self.faces.entry(key).or_insert_with(|| {
            let wanted = Font {
                weight: FontWeight(face.gpui_weight()),
                style: match face.italic {
                    true => FontStyle::Italic,
                    false => FontStyle::Normal,
                },
                ..font(match &*face.family {
                    "System Font" => ".SystemUIFont".to_owned(),
                    family => family.to_owned(),
                })
            };
            let system = window.text_system();
            if !run.color_glyphs {
                return system.resolve_font(&wanted);
            }
            let emoji = "😀";
            let text = TextRun {
                len: emoji.len(),
                font: wanted.clone(),
                color: Hsla::default(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let shaped = system.shape_line(SharedString::from(emoji), px(16.), &[text], None);
            let found = shaped.runs.first().map(|run| run.font_id);
            found.unwrap_or_else(|| system.resolve_font(&wanted))
        })
    }

    /// Paints the glyphs, lines and fills of `paragraph` at `origin`.
    pub fn paint(&mut self, paragraph: &Paragraph, origin: Point<Pixels>, window: &mut Window) {
        let mask = window.content_mask().bounds;
        let scale = window.scale_factor();
        let snap = |y: Pixels| px((f32::from(y) * scale).round() / scale);
        let shown = |rect: &Rect| {
            let bounds = place(*rect, origin);
            bounds.bottom() + px(20.) > mask.top() && bounds.top() - px(20.) < mask.bottom()
        };
        for run in paragraph.runs().iter().filter(|run| shown(&run.rect)) {
            if let Some((rect, ink)) = &run.background {
                window.paint_quad(gpui_kit::fill(place(*rect, origin), rgba(ink.0)));
            }
        }
        for run in paragraph.runs().iter().filter(|run| shown(&run.rect)) {
            let font = self.font(run, window);
            let ink: Hsla = rgba(run.ink.0).into();
            let at = |x: f32, y: f32| point(origin.x + px(x), snap(origin.y + px(y)));
            let outlined = run.embolden || run.slant != 0. || !run.face.loads_by_name;
            if run.color_glyphs {
                for &(id, x, y) in &run.glyphs {
                    let _ = window.paint_emoji(at(x, y), font, GlyphId(id), px(run.size));
                }
            } else if outlined {
                paint_outlines(run, at, ink, window);
            } else {
                for &(id, x, y) in &run.glyphs {
                    // A glyph the platform cannot draw is left out.
                    let _ = window.paint_glyph(at(x, y), font, GlyphId(id), px(run.size), ink);
                }
            }
            for strike in &run.strikes {
                let line = Bounds::new(
                    at(strike.x, strike.y - strike.thickness / 2.),
                    size(px(strike.width), px(strike.thickness.max(1.))),
                );
                window.paint_quad(gpui_kit::fill(line, ink));
            }
        }
        for underline in paragraph.underlines() {
            for line in &underline.lines {
                let top = origin.y + px(line.y - line.thickness / 2. + UNDERLINE_OFFSET);
                let bounds = Bounds::new(
                    point(origin.x + px(line.x), snap(top)),
                    size(px(line.width), px(line.thickness)),
                );
                window.paint_quad(gpui_kit::fill(bounds, rgba(underline.ink.0)));
            }
        }
    }
}

/// How much wider than its advance the system draws an emoji: macOS enlarges
/// them in small text.
fn emoji_excess(size: f32) -> f32 {
    if cfg!(target_vendor = "apple") {
        (size * 0.3125).min((28. - size) * 5. / 12.).max(0.)
    } else {
        0.
    }
}

/// The emoji of a text, each on its own, and what is between them.
fn parts(text: &str) -> impl Iterator<Item = (&str, bool)> {
    let mut rest = text;
    std::iter::from_fn(move || {
        let mut emoji = rest
            .grapheme_indices(true)
            .filter(|(_, cluster)| is_emoji(cluster));
        let end = match (!rest.is_empty()).then(|| emoji.next())? {
            Some((0, cluster)) => cluster.len(),
            Some((before, _)) => before,
            None => rest.len(),
        };
        let (part, after) = rest.split_at(end);
        rest = after;
        Some((part, is_emoji(part)))
    })
}

/// Whether a cluster is drawn as a picture.
fn is_emoji(cluster: &str) -> bool {
    let mut characters = cluster.chars();
    let pictured = characters.next().is_some_and(|first| {
        matches!(first, '\u{1f000}'..='\u{1faff}' | '⌚' | '⌛' | '⏩'..='⏬' | '⏰' | '⏳'
            | '☔' | '☕' | '♈'..='♓' | '⚓' | '⚡' | '⚽' | '⚾' | '⛄' | '⛅' | '⛔' | '⛪'
            | '⛽' | '✅' | '✊' | '✋' | '✨' | '❌' | '❎' | '❓'..='❕' | '❗'
            | '➕'..='➗' | '⬛' | '⬜' | '⭐' | '⭕')
    });
    pictured || characters.any(|character| character == '\u{fe0f}')
}

/// Where a rectangle of something painted at `origin` is in the window.
pub(super) fn place(rect: Rect, origin: Point<Pixels>) -> Bounds<Pixels> {
    Bounds::new(
        origin + point(px(rect.x), px(rect.y)),
        size(px(rect.width), px(rect.height)),
    )
}

/// The width of the widest line.
pub(super) fn natural_width(paragraph: &Paragraph) -> f32 {
    let rects = paragraph.selection_rects(0..paragraph.len());
    let text = rects.iter().map(|rect| rect.x + rect.width);
    let objects = paragraph
        .objects()
        .iter()
        .map(|object| object.rect.x + object.rect.width);
    text.chain(objects).fold(0., f32::max)
}

/// Draws glyphs whose weight, slant or face the platform does not have.
fn paint_outlines(
    run: &GlyphRun,
    at: impl Fn(f32, f32) -> Point<Pixels>,
    ink: Hsla,
    window: &mut Window,
) {
    // Browsers thicken faces that have no bold by about this much.
    let thickening = if run.embolden { run.size / 28. } else { 0. };
    let fill = PathStyle::Fill(FillOptions {
        fill_rule: FillRule::NonZero,
    });
    for builder in [
        PathBuilder::fill().with_style(fill),
        PathBuilder::stroke(px(DILATION + thickening)),
    ] {
        let mut path = builder;
        for &(id, x, y) in &run.glyphs {
            let pen = at(x, y);
            let to = |dx: f32, dy: f32| pen + point(px(dx - dy * run.slant), px(dy));
            for step in glyph_outline(&run.font, id, run.size).iter() {
                match *step {
                    PathStep::Move(x, y) => path.move_to(to(x, y)),
                    PathStep::Line(x, y) => path.line_to(to(x, y)),
                    PathStep::Quad(cx, cy, x, y) => path.curve_to(to(x, y), to(cx, cy)),
                    PathStep::Cubic(ax, ay, bx, by, x, y) => {
                        path.cubic_bezier_to(to(x, y), to(ax, ay), to(bx, by));
                    }
                    PathStep::Close => path.close(),
                }
            }
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, ink);
        }
    }
}
