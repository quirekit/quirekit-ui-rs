//! Laying paragraphs out with parley.

use unicode_segmentation::UnicodeSegmentation;

use crate::paragraph::{Direction, script::Script};
use parley::{
    Alignment, AlignmentOptions, FontContext, FontFamily, FontStyle, FontVariations, FontWeight,
    IndentOptions, InlineBox, Layout, LayoutContext, OverflowWrap, PositionedLayoutItem,
    RangedBuilder, StyleProperty,
    fontique::{Blob, FallbackKey, GenericFamily},
    layout::{GridSpacing, LineGrid},
};
use read_fonts::{FontRef, TableProvider};
use std::sync::Arc;

use super::{
    atoms, cjk, emphasis, markup,
    offsets::Offsets,
    runs::{self, FaceCache, Paint},
    tabs::{self, PlacedTab},
    transform::{self, BoxKind, Boxed},
    types::{
        Align, Emphasis, Ink, LineHeight, LineScale, ObjectBox, Paragraph, ParagraphStyle, Rect,
        Span, SpanStyle,
    },
    underline::{self, Underline, UnderlinePattern},
    wrap::FirstLine,
};

/// Families that hold symbols such as checkboxes, arrows and dingbats.
const SYMBOL_FAMILIES: [&str; 7] = [
    "Apple Symbols",
    "Zapf Dingbats",
    "Segoe UI Symbol",
    "Noto Sans Symbols 2",
    "Noto Sans Symbols",
    "DejaVu Sans",
    "STIX Two Math",
];

/// The fonts an engine finds; cheap to clone, and clones share the
/// system's font list.
pub type Fonts = parley::fontique::Collection;

/// The ink of the dots under hidden text that shows.
const HIDDEN_INK: Ink = Ink(0x6253aa94);

/// Parley's font database and scratch space, shared by every paragraph.
pub struct TextEngine {
    fonts: FontContext,
    layouts: LayoutContext<Paint>,
    pub(super) faces: FaceCache,
    /// Whether hidden text is set like any other.
    shows_hidden: bool,
}

impl Default for TextEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl TextEngine {
    /// An engine over the system's fonts.
    pub fn new() -> Self {
        let mut fonts = FontContext::new();
        fall_back_to_symbols(&mut fonts.collection);
        Self {
            fonts,
            layouts: LayoutContext::new(),
            faces: FaceCache::new(),
            shows_hidden: false,
        }
    }

    /// Whether hidden text is set like any other, with dots under it.
    pub fn shows_hidden(&self) -> bool {
        self.shows_hidden
    }

    /// Sets hidden text like any other from now on, or leaves it out again.
    pub fn show_hidden(&mut self, shows: bool) {
        self.shows_hidden = shows;
    }

    /// The fonts this engine found, for engines on other threads: clones
    /// share the system's font list instead of discovering it again.
    pub fn fonts(&self) -> Fonts {
        self.fonts.collection.clone()
    }

    /// An engine over `fonts`, taken from another engine.
    pub fn with_fonts(fonts: Fonts) -> Self {
        Self {
            fonts: FontContext {
                collection: fonts,
                source_cache: Default::default(),
            },
            layouts: LayoutContext::new(),
            faces: FaceCache::new(),
            shows_hidden: false,
        }
    }

    /// Adds fonts from their files, for platforms that list none, such as a
    /// browser. Generic families and the fallback for Chinese that the system
    /// leaves empty are given the added fonts, the monospaced ones last, and
    /// `monospace` only the monospaced ones.
    pub fn add_fonts(&mut self, files: impl IntoIterator<Item = Vec<u8>>) {
        let fonts = &mut self.fonts.collection;
        let (mut sans, mut mono) = (Vec::new(), Vec::new());
        for file in files {
            let post = FontRef::new(&file).ok().and_then(|font| font.post().ok());
            let fixed = post.is_some_and(|post| post.is_fixed_pitch() != 0);
            for (family, _) in fonts.register_fonts(Blob::new(Arc::new(file)), None) {
                let list = if fixed { &mut mono } else { &mut sans };
                if !list.contains(&family) {
                    list.push(family);
                }
            }
        }
        // Symbols missing from the text fonts, such as arrows, may be in the
        // monospace ones.
        let text: Vec<_> = sans.iter().chain(&mono).copied().collect();
        let generics = [
            (GenericFamily::SansSerif, &text),
            (GenericFamily::SystemUi, &text),
            (GenericFamily::Monospace, &mono),
        ];
        for (generic, families) in generics {
            if fonts.generic_families(generic).next().is_none() {
                fonts.set_generic_families(generic, families.iter().copied());
            }
        }
        let han = FallbackKey::new(parley::fontique::Script::from_bytes(*b"Hani"), None);
        if fonts.fallback_families(han).next().is_none() {
            fonts.set_fallbacks(han, text.into_iter());
        }
    }

    /// Lays `spans` out as one paragraph broken at `style.width`.
    pub fn paragraph(&mut self, spans: &[Span<'_>], style: &ParagraphStyle) -> Paragraph {
        let revealed = self.shows_hidden.then(|| revealed(spans)).flatten();
        let spans = revealed.as_deref().unwrap_or(spans);
        let prepared = transform::prepare(spans);
        let prepared_spans: Vec<Span<'_>> = prepared
            .iter()
            .flat_map(|prepared| &prepared.spans)
            .map(|(text, style)| Span {
                text,
                style: style.clone(),
            })
            .collect();
        let (spans, boxes) = match &prepared {
            Some(prepared) => (&prepared_spans[..], &prepared.boxes[..]),
            None => (spans, &[][..]),
        };
        // Work in shaped text order, after casing and substitution but before
        // recording paint effects, so outlines and caret advances use one scale.
        let fitted = self.fit_groups(spans, style);
        let spans = fitted.as_deref().unwrap_or(spans);
        let mut text: String = spans.iter().map(|span| span.text).collect();
        // An empty paragraph still has a line, as tall as its base style's.
        let empty = text.is_empty();
        if empty {
            text.push(' ');
        }
        let offsets = Offsets::new(spans);

        let (effects, numbers) = transform::effects(spans);
        let marker = style
            .marker
            .as_deref()
            .map(|marker| self.marker(marker, style.first_line));
        let text_start = marker.as_ref().map_or(style.first_line, |m| m.text_start);
        let marker_start = marker.as_ref().map_or(0., |m| m.left);
        let first_line = FirstLine {
            text: text_start,
            // A right-to-left line hangs on the right.
            hang: match style.direction {
                Direction::Rtl => 0.,
                _ => text_start.min(marker_start).min(0.),
            },
        };
        let atoms = self.atoms(boxes, style.upright);
        let extents: Vec<BoxExtent> = boxes
            .iter()
            .zip(&atoms)
            .map(|(boxed, atom)| match &boxed.kind {
                BoxKind::Object(object) => BoxExtent {
                    byte: boxed.byte,
                    width: object.width,
                    height: object.height,
                    depth: object.depth,
                },
                _ => BoxExtent {
                    byte: boxed.byte,
                    width: atom.as_ref().map_or(0., |atom| atom.width),
                    height: atom.as_ref().map_or(0., |atom| atom.ascent + atom.descent),
                    depth: atom.as_ref().map_or(0., |atom| atom.descent),
                },
            })
            .collect();
        let set = Setting {
            text: &text,
            spans,
            effects: &numbers,
            boxes,
            extents: &extents,
            style,
            first_line,
        };
        let (mut layout, mut placed) = self.set(&set, style.line_height);
        // A minimum applies to every line alike, as Word's: when even the
        // tallest line is shorter, the paragraph is set again at the minimum.
        if let LineHeight::AtLeast(least) = style.line_height
            && style.line_grid.is_none()
        {
            let natural = layout
                .lines()
                .map(|line| line.metrics().line_height)
                .fold(0., f32::max);
            if natural < least {
                (layout, placed) = self.set(&set, LineHeight::Exact(least));
            }
        }

        let (mut runs, missing) =
            runs::collect_standing(&layout, &mut self.faces, &effects, &text, style.upright);
        self.stand_missing(&mut runs, missing, spans);
        runs.extend(self.leaders(&placed, &style.base));
        let mut underlines = underline::underlines(&layout, &effects, boxes);
        atoms::place(&layout, boxes, atoms, &mut runs, &mut underlines);
        let marker = marker.map(|marker| marker.place_on(&layout, &mut runs, &mut underlines));
        let bars = markup::bars(&layout, &effects, boxes);
        let objects = objects(&layout, boxes, &offsets);
        let mut paragraph = Paragraph {
            layout,
            offsets,
            runs,
            underlines,
            marks: Vec::new(),
            barred: if bars.is_empty() {
                Vec::new()
            } else {
                markup::barred(spans)
            },
            bars,
            objects,
            marker,
            empty,
        };
        if spans
            .iter()
            .any(|span| span.style.effects.emphasis != Emphasis::None)
        {
            paragraph.marks = emphasis::marks(&paragraph, spans);
        }
        paragraph
    }
}

/// The room an inline box takes.
#[derive(Clone, Copy)]
pub(super) struct BoxExtent {
    /// Byte offset of its character.
    byte: usize,
    width: f32,
    height: f32,
    /// How much of the height is below the baseline.
    depth: f32,
}

/// What one paragraph is set from.
struct Setting<'a> {
    text: &'a str,
    spans: &'a [Span<'a>],
    effects: &'a [u32],
    boxes: &'a [Boxed],
    /// Each box's place and starting size.
    extents: &'a [BoxExtent],
    style: &'a ParagraphStyle,
    first_line: FirstLine,
}

impl TextEngine {
    /// Sets `set` with lines `line_height` tall and sizes its tabs.
    fn set(
        &mut self,
        set: &Setting<'_>,
        line_height: LineHeight,
    ) -> (Layout<Paint>, Vec<PlacedTab>) {
        let mut layout = self.layout(
            set.text,
            set.spans,
            set.effects,
            set.extents,
            set.style,
            set.first_line,
            line_height,
        );
        let has_tabs = set
            .boxes
            .iter()
            .any(|boxed| matches!(boxed.kind, BoxKind::Tab(_)));
        let placed = if !has_tabs {
            Vec::new()
        } else {
            let tabs = set.style.tabs.clone().unwrap_or_default();
            tabs::place(
                &mut layout,
                set.text,
                set.boxes,
                &tabs,
                set.style,
                set.first_line,
            )
        };
        (layout, placed)
    }
}

impl TextEngine {
    /// `text`, made of `spans`, set and broken into lines by `style` with
    /// its first line at `first_line` and lines `line_height` tall; `boxes`
    /// are its inline boxes.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn layout(
        &mut self,
        text: &str,
        spans: &[Span<'_>],
        effects: &[u32],
        boxes: &[BoxExtent],
        style: &ParagraphStyle,
        first_line: FirstLine,
        line_height: LineHeight,
    ) -> Layout<Paint> {
        let grid = style.line_grid.and_then(|pitch| {
            let spacing = match line_height {
                LineHeight::Metrics(factor) => GridSpacing::Multiple(factor),
                LineHeight::AtLeast(least) => GridSpacing::AtLeast(least),
                LineHeight::FontSize(_) | LineHeight::Exact(_) => return None,
            };
            Some(LineGrid { pitch, spacing })
        });
        let line_height = match line_height {
            LineHeight::Metrics(_) if grid.is_some() => {
                parley::LineHeight::UnroundedMetricsRelative(1.)
            }
            LineHeight::FontSize(factor) => parley::LineHeight::FontSizeRelative(factor),
            LineHeight::Metrics(factor) => parley::LineHeight::UnroundedMetricsRelative(factor),
            LineHeight::Exact(height) => parley::LineHeight::Absolute(height),
            LineHeight::AtLeast(_) => parley::LineHeight::UnroundedMetricsRelative(1.),
        };
        let mut builder = self.layouts.ranged_builder(&mut self.fonts, text, 1., true);
        builder.set_base_direction(match style.direction {
            Direction::Auto => parley::BaseDirection::Auto,
            Direction::Ltr => parley::BaseDirection::Ltr,
            Direction::Rtl => parley::BaseDirection::Rtl,
        });
        let root = style.end.as_deref().unwrap_or(&style.base);
        push_style(&mut builder, root, 0, line_height, None);
        let mut start = 0;
        for (span, &effect) in spans.iter().zip(effects) {
            let end = start + span.text.len();
            if (span.style != *root || effect != 0) && end > start {
                push_style(
                    &mut builder,
                    &span.style,
                    effect,
                    line_height,
                    Some(start..end),
                );
            }
            start = end;
        }
        // Wrapping after a character is controlled by its style. The last
        // character in each group keeps the ordinary break at the far edge.
        super::fitted::keep_together(&mut builder, spans);
        // Script families go on last, so they override the span families
        // over just their script's characters.
        let mut start = 0;
        for span in spans {
            let scripts = &span.style.scripts;
            if scripts.east_asian.is_some() || scripts.complex.is_some() {
                push_script_families(&mut builder, span.text, start, &span.style, line_height);
            }
            start += span.text.len();
        }
        for (id, extent) in boxes.iter().enumerate() {
            builder.push_inline_box(InlineBox {
                id: id as u64,
                index: extent.byte,
                width: extent.width,
                height: extent.height,
                baseline: Some(extent.height - extent.depth),
                vertical_align: Default::default(),
            });
        }
        let mut layout = builder.build(text);
        if first_line.text != 0. {
            layout.set_text_indent(first_line.text, IndentOptions::default());
        }
        let (alignment, last_line) = match style.align {
            Align::Start => (Alignment::Start, None),
            Align::Center => (Alignment::Center, None),
            Align::End => (Alignment::End, None),
            Align::Justify => (Alignment::Justify, None),
            Align::Distribute => (Alignment::Justify, Some(Alignment::Justify)),
        };
        layout.set_alignment(
            alignment,
            AlignmentOptions {
                last_line_alignment: last_line,
                ..AlignmentOptions::default()
            },
        );
        let justify = matches!(style.align, Align::Justify | Align::Distribute);
        if let Some((before, justifiable)) = cjk::char_gaps(text, spans, style.cjk_spacing, justify)
        {
            layout.set_char_gaps(before, justifiable);
        }
        if spans.iter().any(|span| span.style.effects.scale.is_some()) {
            let scales = spans.iter().flat_map(|span| {
                let scale = span.style.effects.scale.unwrap_or(1.);
                span.text.chars().map(move |_| scale)
            });
            layout.set_char_scales(scales.collect());
        }
        if let Some(extents) = emphasis::extents(spans) {
            layout.set_char_extents(extents);
        }
        // Only CSS sizes every line by the paragraph's own style too.
        layout.set_line_grid(grid);
        // Objects taller than an exact height still get their room.
        let exact = match style.line_height {
            LineHeight::Exact(height) => Some(height),
            _ => None,
        };
        layout.set_exact_line_height(
            exact.filter(|height| boxes.iter().all(|extent| extent.height <= *height)),
        );
        layout.set_end_strut(style.end.is_some() && exact.is_none());
        layout.set_strut(matches!(style.line_height, LineHeight::FontSize(_)));
        super::wrap::break_lines(&mut layout, style.width, first_line, &style.exclusions);
        if style.cjk_spacing.compress_punctuation
            && boxes.is_empty()
            && style.exclusions.is_empty()
            && !style.upright
            && spans
                .iter()
                .all(|span| span.style.effects.scale.is_none() && span.style.effects.fit.is_none())
        {
            super::punctuation::fit(&mut layout, text, style.width);
        }
        layout
    }
}

/// Where `layout` set the object boxes among `boxes`.
fn objects(layout: &Layout<Paint>, boxes: &[Boxed], offsets: &Offsets) -> Vec<ObjectBox> {
    if !boxes.iter().any(|b| matches!(b.kind, BoxKind::Object(_))) {
        return Vec::new();
    }
    let mut objects = Vec::new();
    for line in layout.lines() {
        for item in line.items() {
            let PositionedLayoutItem::InlineBox(inline) = item else {
                continue;
            };
            let Some(boxed) = boxes.get(inline.id as usize) else {
                continue;
            };
            if let BoxKind::Object(object) = boxed.kind {
                objects.push(ObjectBox {
                    id: object.id,
                    offset: offsets.utf16(boxed.byte),
                    rect: Rect {
                        x: inline.x,
                        y: inline.y,
                        width: inline.width,
                        height: inline.height,
                    },
                });
            }
        }
    }
    objects
}

/// Makes `fonts` look for a character no other font has in those of symbols.
///
/// Symbols belong to no script, and the system names its fallback fonts by
/// script, so those need not have them. The fallbacks of Han end every
/// script's.
fn fall_back_to_symbols(fonts: &mut Fonts) {
    let han = || FallbackKey::new(parley::fontique::Script::from_bytes(*b"Hani"), None);
    let mut families: Vec<_> = fonts.fallback_families(han()).collect();
    families.extend((SYMBOL_FAMILIES.iter()).filter_map(|name| fonts.family_id(name)));
    fonts.set_fallbacks(han(), families.into_iter());
}

/// Sets the family of each run of East Asian or complex-script characters
/// in `text`, which starts at byte `offset` of the paragraph, to the family
/// `style` gives that script.
fn push_script_families(
    builder: &mut RangedBuilder<'_, Paint>,
    text: &str,
    offset: usize,
    style: &SpanStyle,
    line_height: parley::LineHeight,
) {
    let scripts = &style.scripts;
    let mut run: Option<(Script, usize)> = None;
    let flush =
        |builder: &mut RangedBuilder<'_, Paint>, run: Option<(Script, usize)>, end: usize| {
            let Some((script, from)) = run else { return };
            let face = match script {
                Script::EastAsian => scripts.east_asian.as_ref(),
                Script::Complex => scripts.complex.as_ref(),
                Script::Other => None,
            };
            if let Some(face) = face {
                let range = offset + from..offset + end;
                builder.push(
                    StyleProperty::FontFamily(FontFamily::from(&*face.family)),
                    range.clone(),
                );
                builder.push(
                    StyleProperty::LineHeight(scaled(line_height, face.line_scale)),
                    range.clone(),
                );
                // The span set the weight that its own font asks for.
                if face.face_weight != style.face_weight {
                    let weight = weight_of(style.weight, face.face_weight);
                    builder.push(StyleProperty::FontWeight(weight), range);
                }
            }
        };
    // A grapheme takes its first character's script, so combining marks
    // and joiners stay with the character they attach to.
    for (at, grapheme) in text.grapheme_indices(true) {
        let script = grapheme.chars().next().map_or(Script::Other, Script::of);
        if run.is_some_and(|(current, _)| current != script) {
            flush(builder, run, at);
            run = None;
        }
        run.get_or_insert((script, at));
    }
    flush(builder, run, text.len());
}

/// The weight to set text of `weight` in, with a font whose name asks for
/// `named`: bold text is never lighter than bold.
fn weight_of(weight: f32, named: Option<f32>) -> FontWeight {
    FontWeight::new(match named {
        Some(named) if weight < 600. => named,
        Some(named) => weight.max(named),
        None => weight,
    })
}

/// `line_height` for a font whose own line is as `scale` says, when it
/// follows the font metrics; other line heights are set by the paragraph
/// alone.
fn scaled(line_height: parley::LineHeight, scale: LineScale) -> parley::LineHeight {
    let parley::LineHeight::UnroundedMetricsRelative(factor) = line_height else {
        return line_height;
    };
    match scale {
        LineScale::Font => line_height,
        LineScale::Face(scale) => parley::LineHeight::FaceRelative(factor * scale),
        LineScale::Size(scale) => parley::LineHeight::FontSizeRelative(factor * scale),
    }
}

/// Sets `style` on `range`, or as the default when `range` is `None`.
fn push_style(
    builder: &mut RangedBuilder<'_, Paint>,
    style: &SpanStyle,
    effect: u32,
    line_height: parley::LineHeight,
    range: Option<std::ops::Range<usize>>,
) {
    // CoreText sets a variable font's optical size to the font size; parley
    // shapes at the font's default unless told, which spaces SF differently.
    let optical = format!("\"opsz\" {}", style.size);
    let properties = [
        StyleProperty::FontFamily(FontFamily::from(&*style.family)),
        StyleProperty::FontSize(style.size),
        StyleProperty::FontWeight(weight_of(style.weight, style.face_weight)),
        StyleProperty::FontStyle(if style.italic {
            FontStyle::Italic
        } else {
            FontStyle::Normal
        }),
        StyleProperty::FontVariations(FontVariations::from(optical.as_str())),
        StyleProperty::Brush(Paint {
            ink: style.shown_ink(),
            effect,
        }),
        StyleProperty::LetterSpacing(style.effects.letter_spacing),
        StyleProperty::LineHeight(scaled(line_height, style.line_scale)),
    ];
    for property in properties {
        match &range {
            Some(range) => builder.push(property, range.clone()),
            None => builder.push_default(property),
        }
    }
    // A word too long for a line by itself breaks between characters, as
    // in Word; words that fit still break only at word boundaries.
    if range.is_none() {
        builder.push_default(StyleProperty::OverflowWrap(OverflowWrap::BreakWord));
    }
}

/// `spans` with the hidden ones shown, or `None` when there are none.
fn revealed<'a>(spans: &[Span<'a>]) -> Option<Vec<Span<'a>>> {
    let hidden = |span: &Span<'_>| span.style.effects.hidden;
    spans.iter().any(hidden).then(|| {
        let show = |span: &Span<'a>| {
            let mut style = span.style.clone();
            if std::mem::take(&mut style.effects.hidden) {
                style.effects.underline = Some(Underline {
                    pattern: UnderlinePattern::Dotted,
                    ink: Some(HIDDEN_INK),
                    ..Underline::default()
                });
            }
            Span {
                text: span.text,
                style,
            }
        };
        spans.iter().map(show).collect()
    })
}
