//! Engines for tests.

use parley::fontique::CollectionOptions;

use crate::paragraph::{Fonts, TextEngine};

const FONTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/gallery-web/fonts/");

/// An engine over the fonts that come with the repository alone, the same on
/// every machine: Noto Sans SC in three weights and DejaVu Sans Mono in one,
/// cut down to the characters the gallery uses.
pub(crate) fn bundled() -> TextEngine {
    let fonts = Fonts::new(CollectionOptions {
        shared: false,
        system_fonts: false,
    });
    let mut engine = TextEngine::with_fonts(fonts);
    let files = [
        "NotoSansSC-Regular",
        "NotoSansSC-Medium",
        "NotoSansSC-SemiBold",
        "DejaVuSansMono",
    ];
    engine.add_fonts(files.map(|name| std::fs::read(format!("{FONTS}{name}.ttf")).unwrap()));
    engine
}

/// An engine over the system's fonts if it has all of `families`. Tests of
/// how particular installed fonts are used run only where they are.
pub(crate) fn system(families: &[&str]) -> Option<TextEngine> {
    let engine = TextEngine::new();
    let mut fonts = engine.fonts();
    let missing: Vec<_> = families
        .iter()
        .filter(|name| fonts.family_id(name).is_none())
        .collect();
    if missing.is_empty() {
        return Some(engine);
    }
    eprintln!("skipped: the system has no {missing:?}");
    None
}
