use gpui_kit::{Rgba, rgb};

/// Precision colors for choice marks. The paper behind a dot is independent
/// of the panel around it, including on dark surfaces.
#[derive(Clone, Copy)]
pub struct ChoiceColors {
    /// Surface of a page or a field.
    pub page: Rgba,
    /// A mark that is on.
    pub action: Rgba,
    /// A mark that is on, under the pointer.
    pub action_hover: Rgba,
    /// The check or dot inside a mark that is on.
    pub inverse: Rgba,
    /// Edge of a mark that is off.
    pub border: Rgba,
    /// A stronger edge or mark, such as that of a field whose panel is open.
    pub strong: Rgba,
    /// Supporting text.
    pub muted: Rgba,
    /// Edge of an unavailable control.
    pub disabled_edge: Rgba,
    /// Surface of an unavailable control.
    pub disabled_surface: Rgba,
    /// Text of an unavailable control.
    pub disabled_text: Rgba,
    /// A quiet area on the page that waits for content, such as files to upload.
    pub recess: Rgba,
    /// Edge of a value that cannot be used.
    pub danger: Rgba,
}

impl ChoiceColors {
    pub(super) fn new(dark: bool) -> Self {
        let pair = |light, night| rgb(if dark { night } else { light });
        Self {
            page: pair(0xffffff, 0x121824),
            action: rgb(0x425be1),
            action_hover: pair(0x3a51d6, 0x364bb2),
            inverse: pair(0xfbfcfe, 0x0d1117),
            border: pair(0xdde2ea, 0x283344),
            strong: pair(0x9198a5, 0x5c6b82),
            muted: pair(0x656e7d, 0x8593a5),
            disabled_edge: pair(0xeaeef5, 0x202a39),
            disabled_surface: pair(0xf4f6fa, 0x121824),
            disabled_text: pair(0x9198a5, 0x5c6b82),
            recess: pair(0xf4f6fa, 0x1a2230),
            danger: pair(0xb6033c, 0xff7484),
        }
    }

    /// Text color to hand to a disabled GPUI input, which paints it at half strength.
    pub(crate) fn disabled_input(self) -> Rgba {
        let double = |text: f32, face: f32| (2. * text - face).clamp(0., 1.);
        let (text, face) = (self.disabled_text, self.disabled_surface);
        Rgba {
            r: double(text.r, face.r),
            g: double(text.g, face.g),
            b: double(text.b, face.b),
            a: 1.,
        }
    }

    pub(crate) fn edge(self) -> Rgba {
        self.border.blend(self.strong.alpha(0.5))
    }

    /// Returns the resting and hovered track. Disabled tracks never respond to hover.
    pub(crate) fn switch_track(
        self,
        checked: bool,
        disabled: bool,
        contrast: bool,
    ) -> (Rgba, Rgba) {
        if disabled {
            let tone = if checked {
                self.page.blend(self.action.alpha(0.4))
            } else {
                self.border
            };
            (tone, tone)
        } else if checked {
            (self.action, self.action_hover)
        } else if contrast {
            (self.muted.blend(self.strong.alpha(0.8)), self.muted)
        } else {
            (self.edge(), self.strong)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_tracks_match_the_web_color_mixes_in_both_schemes() {
        for (dark, off, hover, contrast, contrast_hover) in [
            (false, 0xb7bdc8, 0x9198a5, 0x88909d, 0x656e7d),
            (true, 0x424f63, 0x5c6b82, 0x647389, 0x8593a5),
        ] {
            let colors = ChoiceColors::new(dark);
            for (more, idle, over) in [(false, off, hover), (true, contrast, contrast_hover)] {
                let (normal, hovered) = colors.switch_track(false, false, more);
                let expected = rgb(idle);
                for (a, b) in [
                    (normal.r, expected.r),
                    (normal.g, expected.g),
                    (normal.b, expected.b),
                ] {
                    assert!((a - b).abs() <= 0.501 / 255.);
                }
                assert_eq!(hovered, rgb(over));
                assert_eq!(
                    colors.switch_track(true, false, more),
                    (colors.action, colors.action_hover)
                );
                for checked in [false, true] {
                    let (idle, hover) = colors.switch_track(checked, true, more);
                    assert_eq!(idle, hover);
                }
            }
        }
    }
}
