//! The fonts installed on this computer, for lists to choose from.

use std::sync::OnceLock;

use encoding_rs::{BIG5, Encoding, GBK};
use parley::fontique::{Collection, CollectionOptions, SourceCache};
use read_fonts::{
    FontRef, TableProvider,
    tables::cmap::{Cmap, PlatformId},
    types::NameId,
};

/// Fonts of signs that claim to have letters.
const SIGNS: [&str; 3] = ["Bodoni Ornaments", "Symbol", "Zapf Dingbats"];

/// A font family installed on this computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstalledFont {
    /// The name documents keep.
    pub family: String,
    /// Its Chinese name, when it has one that differs.
    pub chinese: Option<String>,
    /// Whether it has Chinese characters.
    pub han: bool,
    /// Whether it draws signs in place of letters, so that its own name
    /// cannot be read in it.
    pub symbols: bool,
}

/// The installed families by name, those the system keeps for itself left
/// out.
///
/// The first call reads every font's names, which takes a moment; make it
/// off the main thread.
pub fn installed_fonts() -> &'static [InstalledFont] {
    static FONTS: OnceLock<Vec<InstalledFont>> = OnceLock::new();
    FONTS.get_or_init(read)
}

fn read() -> Vec<InstalledFont> {
    let mut collection = Collection::new(CollectionOptions::default());
    let mut sources = SourceCache::default();
    let ids: Vec<_> = collection.family_ids().collect();
    let mut fonts: Vec<_> = ids
        .into_iter()
        .filter_map(|id| {
            let family = collection.family(id)?;
            let name = family.name().to_owned();
            if name.starts_with('.') {
                return None;
            }
            let face = family.default_font()?;
            let data = face.load(Some(&mut sources))?;
            let font = FontRef::from_index(data.as_ref(), face.index()).ok()?;
            let cmap = font.cmap().ok();
            let has = |one: char| {
                cmap.as_ref()
                    .is_some_and(|cmap| cmap.map_codepoint(one).is_some())
            };
            let symbol = |cmap: &Cmap| {
                let mut records = cmap.encoding_records().iter();
                records.any(|record| {
                    record.platform_id() == PlatformId::Windows && record.encoding_id() == 0
                })
            };
            Some(InstalledFont {
                chinese: chinese_name(&font).filter(|chinese| *chinese != name),
                han: has('中'),
                symbols: !has('a')
                    || SIGNS.contains(&name.as_str())
                    || cmap.as_ref().is_some_and(symbol),
                family: name,
            })
        })
        .collect();
    fonts.sort_by_cached_key(|font| font.family.to_lowercase());
    fonts.dedup_by(|a, b| a.family == b.family);
    fonts
}

/// The family's Chinese name, Simplified before Traditional.
fn chinese_name(font: &FontRef) -> Option<String> {
    let table = font.name().ok()?;
    let storage = table.string_data();
    let find = |id: NameId, platform: u16, language: u16| {
        let mut records = table.name_record().iter();
        records.find(|record| {
            record.name_id() == id
                && (record.platform_id(), record.language_id()) == (platform, language)
        })
    };
    let unicode = |id, language| {
        let record = find(id, 3, language)?;
        Some(record.string(storage).ok()?.chars().collect::<String>())
    };
    // Old fonts name themselves only in the Mac's own encodings.
    let mac = |id, language, encoding: &'static Encoding| {
        let record = find(id, 1, language)?;
        let start = record.string_offset().to_u32() as usize;
        let bytes = storage
            .as_bytes()
            .get(start..start + usize::from(record.length()))?;
        encoding
            .decode_without_bom_handling_and_without_replacement(bytes)
            .map(|name| name.into_owned())
    };
    [NameId::TYPOGRAPHIC_FAMILY_NAME, NameId::FAMILY_NAME]
        .into_iter()
        .find_map(|id| {
            let mut names = [0x804, 0x1004, 0xc04, 0x404]
                .into_iter()
                .filter_map(|language| unicode(id, language));
            names
                .next()
                .or_else(|| mac(id, 33, GBK))
                .or_else(|| mac(id, 19, BIG5))
                .filter(|name| !name.trim().is_empty())
        })
}

#[cfg(test)]
mod tests {
    use super::installed_fonts;

    #[test]
    fn lists_each_family_once_by_name() {
        let fonts = installed_fonts();
        assert!(!fonts.is_empty());
        let names: Vec<_> = fonts
            .iter()
            .map(|font| font.family.to_lowercase())
            .collect();
        assert!(names.is_sorted());
        assert!(names.iter().all(|name| !name.starts_with('.')));
        let mut once = names.clone();
        once.dedup();
        assert_eq!(once, names);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn tells_fonts_of_signs() {
        let fonts = installed_fonts();
        let symbols = |name: &str| fonts.iter().any(|font| font.family == name && font.symbols);
        assert!(symbols("Webdings") && symbols("Zapf Dingbats"));
        assert!(!symbols("Arial") && !symbols("Songti SC"));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn knows_chinese_names_and_fonts_with_chinese() {
        let font = |name: &str| {
            let mut fonts = installed_fonts().iter();
            fonts.find(|font| font.family == name || font.chinese.as_deref() == Some(name))
        };
        let songti = font("Songti SC").expect("macOS has it");
        assert_eq!(songti.chinese.as_deref(), Some("宋体-简"));
        assert!(songti.han);
        assert_eq!(font("宋体-简"), Some(songti));
        let arial = font("Arial").expect("macOS has it");
        assert_eq!((arial.chinese.as_deref(), arial.han), (None, false));
        // Its Chinese name is only in the Mac's own encoding. Not every Mac
        // has it installed.
        match font("STHeiti") {
            Some(heiti) => assert_eq!(heiti.chinese.as_deref(), Some("华文黑体")),
            None => eprintln!("skipped STHeiti: not installed"),
        }
    }
}
