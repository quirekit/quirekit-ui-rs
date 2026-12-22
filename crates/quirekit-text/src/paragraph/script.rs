//! Which script family a character is set in.

/// A group of scripts that can have a font of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Script {
    /// Han, kana, Hangul, Yi and full-width forms.
    EastAsian,
    /// Right-to-left and South and Southeast Asian scripts.
    Complex,
    /// Everything else: Latin, Greek, Cyrillic, digits, symbols.
    Other,
}

/// East Asian blocks, including CJK punctuation and full-width forms.
const EAST_ASIAN: [(u32, u32); 11] = [
    (0x1100, 0x11ff),
    (0x2e80, 0x4dbf),
    (0x4e00, 0x9fff),
    (0xa000, 0xa4cf),
    (0xac00, 0xd7af),
    (0xf900, 0xfaff),
    (0xfe30, 0xfe6f),
    (0xff00, 0xffef),
    (0x1aff0, 0x1b2ff),
    (0x1f200, 0x1f2ff),
    (0x20000, 0x323af),
];

/// Blocks of the complex scripts: Hebrew, Arabic, Syriac, Thaana, N'Ko,
/// Samaritan, Mandaic, the Indic scripts, Sinhala, Thai, Lao, Tibetan,
/// Myanmar and Khmer.
const COMPLEX: [(u32, u32); 13] = [
    (0x0590, 0x08ff),
    (0x0900, 0x0dff),
    (0x0e00, 0x0fff),
    (0x1000, 0x109f),
    (0x1780, 0x17ff),
    (0x19e0, 0x19ff),
    (0xa8e0, 0xa8ff),
    (0xa9e0, 0xa9ff),
    (0xaa60, 0xaa7f),
    (0xfb1d, 0xfdff),
    (0xfe70, 0xfeff),
    (0x10e60, 0x10e7f),
    (0x1ee00, 0x1eeff),
];

/// Punctuation inside the Arabic block that every script uses.
const SHARED_ARABIC: [char; 5] = ['\u{060c}', '\u{061b}', '\u{061f}', '\u{0640}', '\u{06dd}'];

impl Script {
    /// The script group of `character`.
    pub fn of(character: char) -> Self {
        let code = character as u32;
        let within =
            |ranges: &[(u32, u32)]| ranges.iter().any(|&(from, to)| (from..=to).contains(&code));
        if within(&COMPLEX) && !SHARED_ARABIC.contains(&character) {
            Self::Complex
        } else if within(&EAST_ASIAN) {
            Self::EastAsian
        } else {
            Self::Other
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Script;

    #[test]
    fn characters_fall_in_their_script_group() {
        for (character, script) in [
            ('中', Script::EastAsian),
            ('，', Script::EastAsian),
            ('か', Script::EastAsian),
            ('한', Script::EastAsian),
            ('ب', Script::Complex),
            ('א', Script::Complex),
            ('ก', Script::Complex),
            ('،', Script::Other),
            ('A', Script::Other),
            ('—', Script::Other),
        ] {
            assert_eq!(Script::of(character), script, "{character}");
        }
    }
}
