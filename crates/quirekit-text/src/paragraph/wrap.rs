//! Breaking lines around regions they keep out of, such as floating
//! objects: each row of text fills the room left on both sides of them,
//! one line in each, or moves below them when that room is too narrow.

use parley::{BreakReason, Layout, YieldData};

use super::{
    runs::Paint,
    types::{Exclusion, WrapSide},
};

/// Narrower room than this beside an exclusion takes no text.
const MIN_ROOM: f32 = 24.;

/// Tries at one line before its height is taken as found.
const TRIES: usize = 3;

/// Where a first line starts, from the paragraph's left edge.
#[derive(Clone, Copy, Default)]
pub(super) struct FirstLine {
    /// Its text.
    pub(super) text: f32,
    /// What is left of the paragraph's edge, its marker or a hanging first
    /// line; 0 when nothing is.
    pub(super) hang: f32,
}

/// Breaks `layout`, whose first line starts at `first`, into lines `width`
/// wide, kept out of `exclusions`.
pub(super) fn break_lines(
    layout: &mut Layout<Paint>,
    width: f32,
    first: FirstLine,
    exclusions: &[Exclusion],
) {
    if exclusions.is_empty() {
        layout.break_all_lines(Some(width));
        return;
    }
    let rtl = layout.is_rtl();
    let mut lines = layout.break_lines();
    lines.state_mut().set_layout_max_advance(width);
    let mut height = 0_f32;
    let mut start = first.hang;
    'rows: loop {
        // Where the row goes, and what is free there.
        let mut free = Vec::new();
        for _ in 0..TRIES {
            let y = lines.state().line_y() as f32;
            free = match room(y, height, (start, width), exclusions) {
                Room::Below(bottom) => {
                    lines.state_mut().set_line_y(f64::from(bottom));
                    continue;
                }
                Room::Beside(free) => free,
            };
            lines.state_mut().set_line_x(free[0].0 - start);
            lines
                .state_mut()
                .set_line_max_advance(free[0].1 - free[0].0 + start);
            let found = match lines.break_next() {
                None => break 'rows,
                Some(YieldData::LineBreak(line)) => (line.line_y_end - line.line_y_start) as f32,
                Some(_) => height,
            };
            lines.revert();
            let now = room(y, found.max(height), (start, width), exclusions);
            if found <= height || now == Room::Beside(free.clone()) {
                break;
            }
            height = found;
        }
        if rtl {
            free.reverse();
        }
        let top = lines.state().line_y();
        let (mut bottom, mut filled) = (top, false);
        let last = free.len().saturating_sub(1);
        for (index, (left, right)) in free.into_iter().enumerate() {
            let room = right - left + start;
            let state = lines.state_mut();
            state.set_line_y(top);
            state.set_line_x(left - start);
            state.set_line_max_advance(room);
            let Some(YieldData::LineBreak(line)) = lines.break_next() else {
                break 'rows;
            };
            let text = line.metrics.advance - line.metrics.hanging_advance;
            let overflows = text > room + 0.5 || line.reason == BreakReason::Emergency;
            // A word too long for the room goes on to the next, if there is
            // one to take it.
            if overflows && (filled || index < last) {
                lines.revert();
                continue;
            }
            bottom = line.line_y_end.max(bottom);
            (filled, start) = (true, 0.);
            if line.reason == BreakReason::Explicit {
                break;
            }
        }
        height = (bottom - top) as f32;
        lines.state_mut().set_line_y(bottom);
    }
    lines.finish();
}

/// Where a row of text at some y may go.
#[derive(Clone, Debug, PartialEq)]
enum Room {
    /// Into these stretches, each with its left and right, from left to
    /// right.
    Beside(Vec<(f32, f32)>),
    /// Nowhere above this y.
    Below(f32),
}

/// The room of a row at `y`, `height` tall, whose text goes from `start`,
/// which is left of the paragraph's edge when it hangs, to `width`.
fn room(y: f32, height: f32, (start, width): (f32, f32), exclusions: &[Exclusion]) -> Room {
    let mut free = vec![(start, width)];
    let mut below = None::<f32>;
    let near = exclusions
        .iter()
        .filter(|e| e.top < y + height.max(1.) && e.bottom > y);
    for exclusion in near {
        let wider_before = exclusion.left - start >= width - exclusion.right;
        let cut = match exclusion.side {
            None => (f32::MIN, f32::MAX),
            Some(WrapSide::Both) => (exclusion.left, exclusion.right),
            Some(WrapSide::Left) => (exclusion.left, f32::MAX),
            Some(WrapSide::Right) => (f32::MIN, exclusion.right),
            Some(WrapSide::Largest) if wider_before => (exclusion.left, f32::MAX),
            Some(WrapSide::Largest) => (f32::MIN, exclusion.right),
        };
        free = free
            .into_iter()
            .flat_map(|(left, right)| match cut.0 < right && cut.1 > left {
                true => [(left, cut.0), (cut.1, right)],
                false => [(left, right), (0., 0.)],
            })
            .filter(|(left, right)| right - left >= MIN_ROOM)
            .collect();
        below = Some(below.map_or(exclusion.bottom, |b: f32| b.min(exclusion.bottom)));
    }
    match below {
        Some(bottom) if free.is_empty() => Room::Below(bottom),
        // Nothing is near, or the paragraph itself is as narrow.
        _ if free.is_empty() => Room::Beside(vec![(start, width.max(start))]),
        _ => Room::Beside(free),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(left: f32, right: f32) -> Exclusion {
        Exclusion {
            top: 10.,
            bottom: 50.,
            left,
            right,
            side: Some(WrapSide::Both),
        }
    }

    #[test]
    fn rows_fill_the_room_beside_or_move_below() {
        let beside = |free: &[(f32, f32)]| Room::Beside(free.to_vec());
        let whole = beside(&[(0., 400.)]);
        let middle = [square(100., 300.)];
        assert_eq!(room(0., 10., (0., 400.), &middle), whole);
        assert_eq!(room(60., 20., (0., 400.), &middle), whole);
        assert_eq!(
            room(0., 20., (0., 400.), &middle),
            beside(&[(0., 100.), (300., 400.)])
        );
        // What hangs goes beside the region too.
        let side = [square(-40., 100.)];
        assert_eq!(room(20., 20., (-30., 400.), &side), beside(&[(100., 400.)]));
        let wide = [square(10., 390.)];
        assert_eq!(room(20., 20., (0., 400.), &wide), Room::Below(50.));
        let one = |side, left, right| {
            let exclusion = Exclusion {
                side,
                ..square(left, right)
            };
            room(20., 20., (0., 400.), &[exclusion])
        };
        assert_eq!(one(None, 0., 10.), Room::Below(50.));
        assert_eq!(one(Some(WrapSide::Left), 100., 200.), beside(&[(0., 100.)]));
        assert_eq!(
            one(Some(WrapSide::Right), 100., 200.),
            beside(&[(200., 400.)])
        );
        assert_eq!(
            one(Some(WrapSide::Largest), 100., 200.),
            beside(&[(200., 400.)])
        );
        assert_eq!(
            one(Some(WrapSide::Largest), 100., 300.),
            beside(&[(0., 100.)])
        );
    }
}
