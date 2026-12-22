//! Glyph outlines as path commands, for drawing glyphs the platform text
//! system cannot: stretched, outlined or shadowed text.

use std::{cell::RefCell, collections::HashMap, sync::Arc};

use parley::FontData;
use skrifa::{
    FontRef, GlyphId, MetadataProvider,
    instance::{LocationRef, Size},
    outline::{DrawSettings, OutlinePen},
};

/// One step of a glyph outline, in logical pixels from the pen position,
/// y pointing down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathStep {
    /// Starts a contour at a point.
    Move(f32, f32),
    /// A straight line to a point.
    Line(f32, f32),
    /// A quadratic curve: control point, then end point.
    Quad(f32, f32, f32, f32),
    /// A cubic curve: two control points, then end point.
    Cubic(f32, f32, f32, f32, f32, f32),
    /// Closes the contour.
    Close,
}

/// Outlines read so far, by font blob, face index, glyph and size bits.
type Cache = HashMap<(u64, u32, u32, u32), Arc<[PathStep]>>;

/// Outlines kept per thread before the cache starts over.
const CACHE_LIMIT: usize = 4096;

thread_local! {
    static OUTLINES: RefCell<Cache> = RefCell::new(HashMap::new());
}

/// The outline of glyph `glyph` of `font` at `size` logical pixels, at the
/// font's default variation; empty when the font has none for it (color
/// or bitmap glyphs).
pub fn glyph_outline(font: &FontData, glyph: u32, size: f32) -> Arc<[PathStep]> {
    let key = (font.data.id(), font.index, glyph, size.to_bits());
    if let Some(steps) = OUTLINES.with_borrow(|cache| cache.get(&key).cloned()) {
        return steps;
    }
    let steps: Arc<[PathStep]> = read(font, glyph, size).into();
    OUTLINES.with_borrow_mut(|cache| {
        if cache.len() >= CACHE_LIMIT {
            cache.clear();
        }
        cache.insert(key, steps.clone());
    });
    steps
}

/// Reads the outline from the font file, unhinted.
fn read(font: &FontData, glyph: u32, size: f32) -> Vec<PathStep> {
    let Ok(face) = FontRef::from_index(font.data.as_ref(), font.index) else {
        return Vec::new();
    };
    let Some(outline) = face.outline_glyphs().get(GlyphId::new(glyph)) else {
        return Vec::new();
    };
    let mut pen = Pen(Vec::new());
    let settings = DrawSettings::unhinted(Size::new(size), LocationRef::default());
    match outline.draw(settings, &mut pen) {
        Ok(_) => pen.0,
        Err(_) => Vec::new(),
    }
}

/// Collects outline steps, turning the font's y-up space to y-down.
struct Pen(Vec<PathStep>);

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.push(PathStep::Move(x, -y));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.0.push(PathStep::Line(x, -y));
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.0.push(PathStep::Quad(cx0, -cy0, x, -y));
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.0.push(PathStep::Cubic(cx0, -cy0, cx1, -cy1, x, -y));
    }

    fn close(&mut self) {
        self.0.push(PathStep::Close);
    }
}
