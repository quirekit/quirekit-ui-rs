use super::Colors;
use gpui_kit::{Rgba, rgb};

/// The meaning a color carries. Neutral is the default for every surface without a status.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    /// No status.
    #[default]
    Neutral,
    /// The main action or the current choice.
    Primary,
    /// Something to know.
    Info,
    /// Something went well.
    Success,
    /// Something needs attention.
    Warning,
    /// Something failed or will be lost.
    Danger,
}

impl Tone {
    /// Every tone.
    pub const ALL: [Self; 6] = [
        Self::Neutral,
        Self::Primary,
        Self::Info,
        Self::Success,
        Self::Warning,
        Self::Danger,
    ];
}

/// How strongly a tone is painted behind its label.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fill {
    /// A light face.
    #[default]
    Soft,
    /// A line around a plain face.
    Outline,
    /// The full color.
    Solid,
}

/// One tone resolved for the current theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToneColors {
    /// Text and symbols on a neutral or soft surface.
    pub text: Rgba,
    /// A light face.
    pub soft: Rgba,
    /// The light face under the pointer.
    pub soft_hover: Rgba,
    /// The light face while held down.
    pub soft_pressed: Rgba,
    /// A line around it.
    pub edge: Rgba,
    /// The full color.
    pub solid: Rgba,
    /// The full color under the pointer.
    pub solid_hover: Rgba,
    /// The full color while held down.
    pub solid_pressed: Rgba,
    /// Text and symbols on the solid surface.
    pub on_solid: Rgba,
}

impl Colors {
    /// The nine colors of a tone, taken from the web tokens for the same scheme. Dark soft
    /// faces sit one step higher than on the web, where they vanish into a panel or a menu.
    pub fn tone(self, tone: Tone) -> ToneColors {
        let set = |c: [u32; 9]| {
            let [
                text,
                soft,
                soft_hover,
                soft_pressed,
                edge,
                solid,
                solid_hover,
                solid_pressed,
                on_solid,
            ] = c.map(rgb);
            ToneColors {
                text,
                soft,
                soft_hover,
                soft_pressed,
                edge,
                solid,
                solid_hover,
                solid_pressed,
                on_solid,
            }
        };
        match (tone, self.dark) {
            (Tone::Neutral, false) => set([
                0x2b3545, 0xf0f3f9, 0xeaeef5, 0xdde2ea, 0xbdc3cc, 0x121c2c, 0x2b3545, 0x121c2c,
                0xfbfcfe,
            ]),
            (Tone::Neutral, true) => set([
                0xb5c0ce, 0x202a39, 0x283344, 0x333f52, 0x435167, 0xe8edf4, 0xb5c0ce, 0x99a7b9,
                0x0d1117,
            ]),
            (Tone::Primary, false) => set([
                0x3043bb, 0xf2f6ff, 0xdfe7ff, 0xc3d3ff, 0x425be1, 0x425be1, 0x3a51d6, 0x3043bb,
                0xffffff,
            ]),
            (Tone::Primary, true) => set([
                0x7694ff, 0x1f2846, 0x202d5e, 0x2a3b86, 0x425be1, 0x425be1, 0x364bb2, 0x2a3b86,
                0xffffff,
            ]),
            (Tone::Info, false) => set([
                0x0055ba, 0xf1f7ff, 0xdceaff, 0xbed8ff, 0x0064d8, 0x0e6ee6, 0x0064d8, 0x0055ba,
                0xffffff,
            ]),
            (Tone::Info, true) => set([
                0x62a1ff, 0x1b2d49, 0x173561, 0x16468a, 0x1b76ef, 0x0e6ee6, 0x155ab7, 0x16468a,
                0xffffff,
            ]),
            (Tone::Success, false) => set([
                0x006b36, 0xedfaf0, 0xd6f1dc, 0xb6e3c2, 0x007d41, 0x008847, 0x007d41, 0x006b36,
                0xffffff,
            ]),
            (Tone::Success, true) => set([
                0x5eb57b, 0x1c3122, 0x173d25, 0x16542f, 0x17904f, 0x008847, 0x116d3b, 0x16542f,
                0xffffff,
            ]),
            (Tone::Warning, false) => set([
                0xaa4200, 0xfff6eb, 0xffefd9, 0xffe6c7, 0xe99312, 0xf3a21a, 0xe99312, 0xd87c07,
                0x2b1a04,
            ]),
            (Tone::Warning, true) => set([
                0xffc170, 0x45331c, 0x5d4017, 0x704c17, 0xf8a623, 0xf3a21a, 0xf8a623, 0xfbb24a,
                0x2b1a04,
            ]),
            (Tone::Danger, false) => set([
                0xb6033c, 0xfff4f4, 0xffe3e4, 0xffc9cc, 0xd11348, 0xde2852, 0xd11348, 0xb6033c,
                0xffffff,
            ]),
            (Tone::Danger, true) => set([
                0xff7484, 0x4a2327, 0x60212a, 0x7a2533, 0xe73359, 0xde2852, 0xb22844, 0x872536,
                0xffffff,
            ]),
        }
    }
}

impl ToneColors {
    /// Background, label and optional edge for a static mark such as a tag or a notice.
    pub(crate) fn mark(self, fill: Fill) -> (Option<Rgba>, Rgba, Option<Rgba>) {
        match fill {
            Fill::Soft => (Some(self.soft), self.text, None),
            Fill::Outline => (None, self.text, Some(self.edge)),
            Fill::Solid => (Some(self.solid), self.on_solid, None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(color: Rgba) -> f32 {
        let linear = |v: f32| {
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
    }

    fn contrast(a: Rgba, b: Rgba) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn labels_stay_readable_on_every_fill_in_both_schemes() {
        for dark in [false, true] {
            let colors = Colors::scheme(dark);
            for tone in Tone::ALL {
                let set = colors.tone(tone);
                for (ink, face) in [
                    (set.text, set.soft),
                    (set.text, set.soft_hover),
                    (set.text, colors.surface),
                    (set.on_solid, set.solid),
                ] {
                    let ratio = contrast(ink, face);
                    assert!(ratio >= 4.4, "{tone:?} dark={dark} {ratio:.2}");
                }
            }
        }
    }
}
