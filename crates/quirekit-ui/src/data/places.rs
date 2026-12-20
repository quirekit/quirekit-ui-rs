//! Where the rows of a long list are, so only those in view need to be drawn.
use std::ops::Range;

/// Space around the rows, and between two of them.
const PADDING: f32 = 4.;
const GAP: f32 = 1.;
/// How much is drawn beyond either end of the view.
const BEYOND: f32 = 60.;

/// One row and the title above it, measured from the top of the list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Place {
    /// Where the title starts, or the row when it has none.
    pub top: f32,
    pub row: f32,
    pub height: f32,
}

impl Place {
    fn bottom(self) -> f32 {
        self.row + self.height
    }
}

pub(super) struct Places(Vec<Place>);

impl Places {
    /// Takes the heights of each title, zero for none, and of the row below it.
    pub(crate) fn new(rows: impl Iterator<Item = (f32, f32)>) -> Self {
        let mut end = PADDING;
        let place = |(title, height)| {
            let row = end + title;
            let place = Place {
                top: end,
                row,
                height,
            };
            end = row + height + GAP;
            place
        };
        Self(rows.map(place).collect())
    }

    pub(crate) fn at(&self, row: usize) -> Place {
        self.0[row]
    }

    pub(crate) fn height(&self) -> f32 {
        self.0.last().map_or(0., |last| last.bottom() + PADDING)
    }

    /// The rows to draw when the list is scrolled down by `offset`.
    pub(crate) fn shown(&self, offset: f32, view: f32) -> Range<usize> {
        // Fewer rows than before may leave the offset past the end.
        let offset = offset.min(self.height() - view).max(0.);
        let (from, to) = (offset - BEYOND, offset + view + BEYOND);
        let start = self.0.partition_point(|place| place.bottom() < from);
        let end = self.0.partition_point(|place| place.top < to);
        start..end.max(start)
    }

    /// How far to scroll for `row` to be in view, moving no more than needed.
    pub(crate) fn reveal(&self, row: usize, offset: f32, view: f32) -> f32 {
        let Some(place) = self.0.get(row) else {
            return 0.;
        };
        let least = place.bottom() + PADDING - view;
        let most = (place.top - PADDING).max(least.min(place.row - PADDING));
        offset.max(least).min(most).max(0.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hundred rows of 28, the first and the eleventh below a title of 30.
    fn places() -> Places {
        let title = |at| if at == 0 || at == 10 { 30. } else { 0. };
        Places::new((0..100).map(|at| (title(at), 28.)))
    }

    #[test]
    fn rows_follow_one_another_below_their_titles() {
        let places = places();
        assert_eq!((places.at(0).top, places.at(0).row), (4., 34.));
        assert_eq!(places.at(1).top, 63.);
        assert_eq!(places.at(10).row - places.at(10).top, 30.);
        assert_eq!(places.height(), 4. + 60. + 100. * 29. - 1. + 4.);
        assert_eq!(Places::new(std::iter::empty()).height(), 0.);
    }

    #[test]
    fn only_rows_about_the_view_are_shown() {
        let places = places();
        assert_eq!(places.shown(0., 240.).start, 0);
        for offset in [0., 700., places.height() - 240.] {
            let shown = places.shown(offset, 240.);
            assert!(shown.len() < 15, "{shown:?}");
            for at in 0..100 {
                let place = places.at(at);
                let seen = place.bottom() > offset && place.top < offset + 240.;
                assert!(!seen || shown.contains(&at));
            }
        }
    }

    #[test]
    fn a_row_comes_into_view_with_its_title() {
        let places = places();
        assert_eq!(places.reveal(3, 0., 240.), 0.);
        let down = places.reveal(50, 0., 240.);
        assert_eq!(down, places.at(50).bottom() + 4. - 240.);
        assert_eq!(places.reveal(49, down, 240.), down);
        assert_eq!(places.reveal(10, down, 240.), places.at(10).top - 4.);
        assert_eq!(places.reveal(0, down, 240.), 0.);
        assert_eq!(places.reveal(99, 0., 240.), places.height() - 240.);
    }
}
