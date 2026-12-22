// Copyright 2026 the QuireKit Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Line heights that go by the steps of a grid.

/// How line heights go by a grid of evenly spaced lines.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct LineGrid {
    /// The height of one step.
    pub pitch: f32,
    /// What a line takes besides holding its content.
    pub spacing: GridSpacing,
}

/// The line spacing on top of a [`LineGrid`].
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum GridSpacing {
    /// This many steps, or the fewest whole ones a taller content needs.
    Multiple(f32),
    /// The fewest whole steps that hold the content, but at least this height; what that adds
    /// goes above the text.
    AtLeast(f32),
}

impl LineGrid {
    /// The room a line with `content` height of its own gets above and below it.
    pub(crate) fn around(self, content: f32) -> (f32, f32) {
        // A height that is whole steps but for rounding takes no further step.
        let steps = (content / self.pitch - 1e-3).ceil().max(1.) * self.pitch;
        let (height, raise) = match self.spacing {
            GridSpacing::Multiple(count) if count * self.pitch >= content => {
                (count * self.pitch, 0.)
            }
            GridSpacing::Multiple(_) => (steps, 0.),
            GridSpacing::AtLeast(least) => (steps, (least - steps).max(0.)),
        };
        let half = (height - content) / 2.;
        (half + raise, half)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn height(pitch: f32, spacing: GridSpacing, content: f32) -> (f32, f32) {
        let (above, below) = LineGrid { pitch, spacing }.around(content);
        (content + above + below, above)
    }

    #[test]
    fn content_takes_whole_steps() {
        let single = GridSpacing::Multiple(1.);
        assert_eq!(height(20., single, 16.), (20., 2.));
        assert_eq!(height(20., single, 20.), (20., 0.));
        assert_eq!(height(20., single, 24.), (40., 8.));
    }

    #[test]
    fn a_multiple_scales_the_step_unless_the_content_is_taller() {
        assert_eq!(height(20., GridSpacing::Multiple(1.5), 24.), (30., 3.));
        assert_eq!(height(20., GridSpacing::Multiple(1.5), 32.), (40., 4.));
        assert_eq!(height(20., GridSpacing::Multiple(0.5), 16.), (20., 2.));
    }

    #[test]
    fn a_least_height_goes_above_the_grid_line() {
        assert_eq!(height(20., GridSpacing::AtLeast(26.), 16.), (26., 8.));
        assert_eq!(height(20., GridSpacing::AtLeast(26.), 24.), (40., 8.));
    }
}
