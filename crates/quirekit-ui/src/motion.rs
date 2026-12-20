//! Shared timing for state changes, the same scale as the web package's semantic motion.
//!
//! Endless motion, such as spinners and unknown progress, is handed to the window with
//! `with_timed_transformation` instead, so it never renders the page again.
use gpui_kit::base::motion::{Easing, Transition};
use std::time::Duration;

/// A mark answers a press: checks, carets, menus and tooltips appearing.
pub const FEEDBACK: Duration = Duration::from_millis(120);
/// A control moves to its new state: switches, tab indicators, disclosure arrows.
pub const CONTROL: Duration = Duration::from_millis(180);
/// A dialog or a drawer enters over the page.
pub const OVERLAY: Duration = Duration::from_millis(240);

/// Quick to leave, gentle to settle, for anything that moves between two states.
pub fn standard() -> Easing {
    Easing::CubicBezier {
        x1: 0.2,
        y1: 0.,
        x2: 0.,
        y2: 1.,
    }
}

/// Arrives at speed and slows down, for surfaces that enter.
pub fn enter() -> Easing {
    Easing::CubicBezier {
        x1: 0.,
        y1: 0.,
        x2: 0.2,
        y2: 1.,
    }
}

/// A value transition with the standard curve. GPUI finishes it at once under reduced motion.
pub fn transition(duration: Duration) -> Transition {
    Transition::new(duration).easing(standard())
}
