//! Names that identify a font face outside parley.
//!
//! Parley shapes with the font file itself; GPUI draws glyphs by its own
//! font ids, resolved from a family, weight and style. A glyph id means the
//! same glyph on both sides only when both resolve to the same face, so the
//! names come from the face's own `name` and `OS/2` tables.

use parley::FontData;
use read_fonts::{FontRef, TableProvider, tables::cmap::PlatformId, types::NameId};

/// A face's names and style, as read from the font file.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FaceNames {
    /// Typographic family name, else the legacy family name.
    pub family: String,
    /// PostScript name, unique to one face.
    pub postscript: String,
    /// `OS/2` weight class, 100–900.
    pub weight: u16,
    /// Whether the face is italic or oblique.
    pub italic: bool,
    /// Whether the face has a `trak` table, size-dependent tracking that
    /// CoreText applies and shaping alone does not.
    pub has_tracking: bool,
    /// Whether GPUI can load the face by its family name: it skips faces
    /// without a Latin `m` glyph (Geeza Pro, Apple Color Emoji), drawing
    /// another font's glyphs in their place, so such faces are drawn from
    /// their outlines.
    pub loads_by_name: bool,
}

impl FaceNames {
    /// The weight to ask GPUI for to get this face.
    ///
    /// Apple's fonts report some weights to GPUI by another scale, medium as 530
    /// and extra bold as 780. GPUI takes the regular face when asked for a medium
    /// one it does not find at 500, and the black one for extra bold.
    pub fn gpui_weight(&self) -> f32 {
        match self.weight {
            500 if APPLE => 530.,
            800 if APPLE => 780.,
            weight => f32::from(weight),
        }
    }
}

const APPLE: bool = cfg!(any(target_os = "macos", target_os = "ios"));

/// Reads the names of `font`, preferring English records.
///
/// # Arguments
/// * `font` - the face parley picked for a run.
///
/// # Returns
/// The names, or `None` when the file cannot be read or has no family name.
pub fn face_names(font: &FontData) -> Option<FaceNames> {
    let face = FontRef::from_index(font.data.data(), font.index).ok()?;
    let name = face.name().ok()?;
    let read = |id: NameId| {
        let records = name.name_record();
        // Windows English first, then Mac Roman, then whatever the face has.
        let rank = |platform: u16, language: u16| match (platform, language) {
            (3, 0x409) => 0,
            (1, 0) => 1,
            _ => 2,
        };
        records
            .iter()
            .filter(|record| record.name_id() == id)
            .min_by_key(|record| rank(record.platform_id(), record.language_id()))
            .and_then(|record| record.string(name.string_data()).ok())
            .map(|text| text.chars().collect::<String>())
    };
    let family = read(NameId::TYPOGRAPHIC_FAMILY_NAME).or_else(|| read(NameId::FAMILY_NAME))?;
    let postscript = read(NameId::POSTSCRIPT_NAME).unwrap_or_default();
    let (weight, italic) = face.os2().map_or((400, false), |os2| {
        // fsSelection bit 0 is ITALIC, bit 9 is OBLIQUE.
        let italic = os2.fs_selection().bits() & 0x0201 != 0;
        (os2.us_weight_class(), italic)
    });
    let has_tracking = face
        .table_data(read_fonts::types::Tag::new(b"trak"))
        .is_some();
    let loads_by_name = face.cmap().ok().is_some_and(|cmap| {
        // A Mac Roman table gives signs the codes of letters: in Zapf
        // Dingbats `m` is a circle.
        cmap.encoding_records().iter().any(|record| {
            record.platform_id() != PlatformId::Macintosh
                && record
                    .subtable(cmap.offset_data())
                    .ok()
                    .and_then(|table| table.map_codepoint('m'))
                    .is_some_and(|glyph| glyph.to_u32() != 0)
        })
    });
    Some(FaceNames {
        family,
        postscript,
        weight,
        italic,
        has_tracking,
        loads_by_name,
    })
}

#[cfg(test)]
mod tests {
    use parley::{FontContext, FontFamily, LayoutContext, PositionedLayoutItem, StyleProperty};

    use super::face_names;
    use crate::testing::system;

    /// Names of every face parley picks for `text` set in `family`.
    fn faces(family: &str, text: &str) -> Vec<super::FaceNames> {
        let mut fonts = FontContext::new();
        let mut layouts = LayoutContext::<()>::new();
        let mut builder = layouts.ranged_builder(&mut fonts, text, 1., true);
        builder.push_default(StyleProperty::FontFamily(FontFamily::from(family)));
        let mut layout = builder.build(text);
        layout.break_all_lines(None);
        layout
            .lines()
            .flat_map(|line| line.items().collect::<Vec<_>>())
            .filter_map(|item| match item {
                PositionedLayoutItem::GlyphRun(run) => face_names(run.run().font()),
                PositionedLayoutItem::InlineBox(_) => None,
            })
            .collect()
    }

    #[test]
    fn reads_family_weight_and_style() {
        if system(&["Helvetica Neue"]).is_none() {
            return;
        }
        let names = faces("Helvetica Neue", "Kerning");
        assert_eq!(names.len(), 1);
        assert_eq!(names[0].family, "Helvetica Neue");
        assert_eq!(names[0].weight, 400);
        assert!(!names[0].italic);
    }

    #[test]
    fn names_the_fallback_face() {
        if system(&["Menlo"]).is_none() {
            return;
        }
        let names = faces("Menlo", "let 中文");
        assert!(names.iter().any(|face| face.family == "Menlo"));
        assert!(names.iter().any(|face| face.family != "Menlo"));
    }

    /// Arabic in a Chinese paragraph falls back to a face that has the
    /// letters but no Latin `m`: the glyph ids are that face's own, the
    /// face says it cannot be loaded by name, and the text runs right to
    /// left.
    #[test]
    fn arabic_falls_back_to_a_face_drawn_from_outlines() {
        // The Arabic face macOS falls back to is one GPUI cannot load by name.
        if system(&["PingFang SC", "Geeza Pro"]).is_none() {
            return;
        }
        use std::sync::Arc;

        use read_fonts::TableProvider;
        use skrifa::{FontRef, MetadataProvider};

        use crate::paragraph::{
            Align, Caret, CjkSpacing, Ink, LineHeight, ParagraphStyle, Span, SpanStyle, TextEngine,
        };

        let base = SpanStyle {
            family: Arc::from("PingFang SC"),
            line_scale: Default::default(),
            face_weight: None,
            scripts: Default::default(),
            size: 16.,
            weight: 400.,
            italic: false,
            ink: Ink(0x1f2329ff),
            effects: Default::default(),
        };
        let style = ParagraphStyle {
            base: base.clone(),
            line_height: LineHeight::FontSize(1.6),
            end: None,
            line_grid: None,
            width: 400.,
            align: Align::Start,
            first_line: 0.,
            marker: None,
            tabs: None,
            cjk_spacing: CjkSpacing::default(),
            exclusions: Vec::new(),
            direction: Default::default(),
            upright: false,
        };
        let text = "الكمية";
        let mut engine = TextEngine::new();
        let paragraph = engine.paragraph(&[Span { text, style: base }], &style);
        let [run] = paragraph.runs() else {
            panic!("one run: {:?}", paragraph.runs().len());
        };
        let face = FontRef::from_index(run.font.data.as_ref(), run.font.index).unwrap();
        let charmap = face.charmap();
        assert!(
            text.chars().all(|c| charmap.map(c).is_some()),
            "{:?}",
            run.face
        );
        let count = face
            .maxp()
            .map(|maxp| u32::from(maxp.num_glyphs()))
            .unwrap();
        assert!(run.glyphs.iter().all(|&(id, _, _)| id != 0 && id < count));
        assert!(!run.face.loads_by_name, "{:?}", run.face);
        let x = |offset| paragraph.caret_rect(Caret::new(offset), 1.).x;
        assert!(x(0) > x(text.chars().count()), "right to left");
    }

    /// GPUI finds no `m` in fonts of signs, whose letters are only in a
    /// table of old Mac codes.
    #[test]
    fn fonts_of_signs_are_drawn_from_outlines() {
        if system(&["Zapf Dingbats", "Symbol"]).is_none() {
            return;
        }
        for (family, text) in [("Zapf Dingbats", "✔"), ("Symbol", "∑")] {
            let faces = faces(family, text);
            assert_eq!(faces[0].family, family);
            assert!(!faces[0].loads_by_name);
        }
    }

    #[test]
    fn latin_and_chinese_faces_load_by_name() {
        for (family, text) in [("Helvetica Neue", "Kerning"), ("PingFang SC", "中文")] {
            assert!(faces(family, text).iter().all(|face| face.loads_by_name));
        }
    }
}
