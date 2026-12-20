//! A color as it is stored, and as it is adjusted.

use gpui_kit::{Hsla, Rgba, rgb, rgba};

/// An sRGB color and how opaque it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColorValue {
    /// `0xRRGGBB`.
    pub rgb: u32,
    /// From clear at 0 to solid at 255.
    pub alpha: u8,
}

impl From<u32> for ColorValue {
    fn from(rgb: u32) -> Self {
        Self { rgb, alpha: 255 }
    }
}

impl From<ColorValue> for Hsla {
    fn from(color: ColorValue) -> Self {
        rgba(color.rgb << 8 | u32::from(color.alpha)).into()
    }
}

impl ColorValue {
    /// `#RRGGBB`, with the opacity after it when the color is not solid.
    pub fn code(self) -> String {
        match self.alpha {
            255 => format!("#{:06X}", self.rgb),
            alpha => format!("#{:06X}{alpha:02X}", self.rgb),
        }
    }

    /// Reads six digits, or eight with the opacity last.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let digits = text.strip_prefix('#').unwrap_or(text);
        if !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
            return None;
        }
        let number = u32::from_str_radix(digits, 16).ok()?;
        match digits.len() {
            6 => Some(number.into()),
            8 => Some(Self {
                rgb: number >> 8,
                alpha: (number & 0xff) as u8,
            }),
            _ => None,
        }
    }
}

/// How the typed channels describe a color.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Format {
    #[default]
    Hex,
    Rgb,
    Hsl,
    Hsb,
}

impl Format {
    pub(crate) const ALL: [Self; 4] = [Self::Hex, Self::Rgb, Self::Hsl, Self::Hsb];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Hex => "HEX",
            Self::Rgb => "RGB",
            Self::Hsl => "HSL",
            Self::Hsb => "HSB",
        }
    }

    /// The name and the largest value of each channel.
    pub(crate) fn channels(self) -> [(&'static str, f32); 3] {
        match self {
            Self::Hex | Self::Rgb => [("R", 255.), ("G", 255.), ("B", 255.)],
            Self::Hsl => [("H", 360.), ("S", 100.), ("L", 100.)],
            Self::Hsb => [("H", 360.), ("S", 100.), ("B", 100.)],
        }
    }
}

/// A color being adjusted: hue in degrees, the rest from 0 to 1. It keeps the
/// hue of a gray and the saturation of black, which the stored color loses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hsb {
    pub hue: f32,
    pub saturation: f32,
    pub brightness: f32,
    pub alpha: f32,
}

impl From<ColorValue> for Hsb {
    fn from(color: ColorValue) -> Self {
        let Rgba { r, g, b, .. } = rgb(color.rgb);
        let (most, least) = (r.max(g).max(b), r.min(g).min(b));
        let spread = most - least;
        let hue = if spread == 0. {
            0.
        } else if most == r {
            ((g - b) / spread).rem_euclid(6.)
        } else if most == g {
            (b - r) / spread + 2.
        } else {
            (r - g) / spread + 4.
        };
        Self {
            hue: hue * 60.,
            saturation: if most == 0. { 0. } else { spread / most },
            brightness: most,
            alpha: f32::from(color.alpha) / 255.,
        }
    }
}

impl Hsb {
    pub(crate) fn value(self) -> ColorValue {
        let channel = |offset: f32| {
            let at = (offset + self.hue / 60.).rem_euclid(6.);
            let drop = at.min(4. - at).clamp(0., 1.);
            let part = self.brightness * (1. - self.saturation * drop);
            (part.clamp(0., 1.) * 255.).round() as u32
        };
        ColorValue {
            rgb: channel(5.) << 16 | channel(3.) << 8 | channel(1.),
            alpha: (self.alpha.clamp(0., 1.) * 255.).round() as u8,
        }
    }

    /// The pure color of its hue.
    pub(crate) fn pure(self) -> Rgba {
        let pure = Self {
            saturation: 1.,
            brightness: 1.,
            ..self
        };
        rgb(pure.value().rgb)
    }

    /// The same look as `color`. What `color` cannot tell stays.
    pub(crate) fn follow(self, color: ColorValue) -> Self {
        let next = Self::from(color);
        let gray = next.saturation == 0.;
        Self {
            hue: if gray { self.hue } else { next.hue },
            saturation: if next.brightness == 0. {
                self.saturation
            } else {
                next.saturation
            },
            ..next
        }
    }

    /// Its channels in `format`, rounded as they are shown.
    pub(crate) fn channels(self, format: Format) -> [f32; 3] {
        match format {
            Format::Hex | Format::Rgb => {
                let rgb = self.value().rgb;
                [16, 8, 0].map(|shift| (rgb >> shift & 0xff) as f32)
            }
            Format::Hsb => [
                self.hue.round(),
                (self.saturation * 100.).round(),
                (self.brightness * 100.).round(),
            ],
            Format::Hsl => {
                let light = self.brightness * (1. - self.saturation / 2.);
                let room = light.min(1. - light);
                let saturation = if room <= 0. {
                    // Black and white hold any saturation.
                    self.saturation
                } else {
                    (self.brightness - light) / room
                };
                [
                    self.hue.round(),
                    (saturation * 100.).round(),
                    (light * 100.).round(),
                ]
            }
        }
    }

    /// The color after typing one channel; the others count as shown.
    pub(crate) fn with_channel(self, format: Format, index: usize, value: f32) -> Self {
        let mut channels = self.channels(format);
        channels[index] = value.clamp(0., format.channels()[index].1);
        let [a, b, c] = channels;
        match format {
            Format::Hex | Format::Rgb => {
                let rgb = (a as u32) << 16 | (b as u32) << 8 | c as u32;
                Self {
                    alpha: self.alpha,
                    ..self.follow(rgb.into())
                }
            }
            Format::Hsb => Self {
                hue: a,
                saturation: b / 100.,
                brightness: c / 100.,
                ..self
            },
            Format::Hsl => {
                let (saturation, light) = (b / 100., c / 100.);
                let brightness = light + saturation * light.min(1. - light);
                Self {
                    hue: a,
                    saturation: if brightness == 0. {
                        saturation
                    } else {
                        2. * (1. - light / brightness)
                    },
                    brightness,
                    ..self
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_read_whole_or_not_at_all() {
        for rgb in [0x000000, 0xffffff, 0xc00000, 0x1f4e79, 0x12a594] {
            let color = ColorValue::from(rgb);
            assert_eq!(ColorValue::parse(&color.code()), Some(color));
            assert_eq!(Hsb::from(color).value(), color);
        }
        let clear = ColorValue {
            rgb: 0x3e63dd,
            alpha: 0x80,
        };
        assert_eq!(clear.code(), "#3E63DD80");
        assert_eq!(ColorValue::parse("3e63dd80"), Some(clear));
        for text in ["12345", "12345G", "1234567", "+12345", ""] {
            assert_eq!(ColorValue::parse(text), None, "{text}");
        }
    }

    #[test]
    fn every_channel_round_trips() {
        for rgb in (0..0x1000000).step_by(4099) {
            let color = Hsb::from(ColorValue::from(rgb));
            let same = color.with_channel(Format::Rgb, 0, color.channels(Format::Rgb)[0]);
            assert_eq!(same.value().rgb, rgb);
        }
        let blue = Hsb::from(ColorValue::from(0x3e63dd));
        assert_eq!(blue.channels(Format::Hsb), [226., 72., 87.]);
        assert_eq!(blue.channels(Format::Hsl), [226., 70., 55.]);
    }

    #[test]
    fn grays_and_black_keep_the_hue() {
        let blue = Hsb::from(ColorValue::from(0x3e63dd));
        let gray = blue.with_channel(Format::Hsb, 1, 0.);
        let back = gray.follow(gray.value()).with_channel(Format::Hsb, 1, 72.);
        assert_eq!(back.channels(Format::Hsb), [226., 72., 87.]);
        let black = blue.with_channel(Format::Hsb, 2, 0.);
        assert_eq!(black.value().rgb, 0);
        let back = black
            .follow(black.value())
            .with_channel(Format::Hsb, 2, 87.);
        assert_eq!(back.channels(Format::Hsb), [226., 72., 87.]);
        let dark = blue.with_channel(Format::Hsl, 2, 0.);
        assert_eq!(dark.with_channel(Format::Hsl, 2, 55.).hue, 226.);
    }
}
