//! Tells a tap, a hold and a drag apart.
use gpui_kit::{Pixels, Point};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Idle,
    /// Down, and not yet long enough for a hold.
    Pending,
    /// Held without moving.
    Held,
    /// Moved after a hold.
    Selecting,
    /// Moved before a hold, or pressed where nothing waits for one.
    Moving,
}

/// What a move of the pointer means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    /// Too small to count.
    Within,
    /// The first move too large for a hold that had not begun.
    Early,
    /// The first move after a hold.
    Begun,
    /// Another move of a drag.
    On,
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Press {
    phase: Phase,
    origin: Point<Pixels>,
    tolerance: Pixels,
}

impl Press {
    /// A press that becomes a hold unless it moves more than `tolerance`.
    pub(crate) fn waiting(origin: Point<Pixels>, tolerance: Pixels) -> Self {
        Self {
            phase: Phase::Pending,
            origin,
            tolerance,
        }
    }

    /// A press that drags from the first move.
    pub(crate) fn moving(origin: Point<Pixels>) -> Self {
        Self {
            phase: Phase::Moving,
            origin,
            tolerance: Pixels::ZERO,
        }
    }

    pub(crate) fn active(&self) -> bool {
        self.phase != Phase::Idle
    }

    /// The time for a hold has passed. Whether this press is one.
    pub(crate) fn hold(&mut self) -> bool {
        let held = self.phase == Phase::Pending;
        if held {
            self.phase = Phase::Held;
        }
        held
    }

    /// Whether it has been held and did not move since.
    pub(crate) fn held(&self) -> bool {
        self.phase == Phase::Held
    }

    /// Whether it has been held, moved or not.
    pub(crate) fn selecting(&self) -> bool {
        matches!(self.phase, Phase::Held | Phase::Selecting)
    }

    pub(crate) fn step(&mut self, to: Point<Pixels>) -> Step {
        let next = match self.phase {
            Phase::Pending => (Phase::Moving, Step::Early),
            Phase::Held => (Phase::Selecting, Step::Begun),
            _ => return Step::On,
        };
        if (to - self.origin).magnitude() <= f64::from(f32::from(self.tolerance)) {
            return Step::Within;
        }
        self.phase = next.0;
        next.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{point, px};

    fn at(x: f32, y: f32) -> Point<Pixels> {
        point(px(x), px(y))
    }

    #[test]
    fn a_hold_allows_a_little_movement() {
        let mut press = Press::waiting(at(20., 30.), px(8.));
        assert_eq!(press.step(at(23., 30.)), Step::Within);
        assert!(press.hold() && press.held());
        assert_eq!(press.step(at(20., 38.)), Step::Within);
        assert_eq!(press.step(at(40., 50.)), Step::Begun);
        assert!(press.selecting() && !press.held());
        assert_eq!(press.step(at(20., 30.)), Step::On);
    }

    #[test]
    fn moving_first_is_not_a_hold() {
        let mut press = Press::waiting(at(20., 30.), px(8.));
        assert_eq!(press.step(at(20., 42.)), Step::Early);
        assert!(!press.hold() && !press.selecting());
        assert_eq!(press.step(at(20., 31.)), Step::On);
    }

    #[test]
    fn nothing_holds_without_a_press() {
        let mut press = Press::default();
        assert!(!press.active() && !press.hold());
        assert!(!Press::moving(at(0., 0.)).hold());
    }
}
