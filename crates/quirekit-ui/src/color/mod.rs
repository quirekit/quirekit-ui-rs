//! Choosing a color: a palette for the everyday ones and an editor for any
//! other, opened from a button, a settings row or a menu.

mod editor;
mod eyedropper;
mod palette;
mod picker;
pub(crate) mod swatch;
mod track;
mod value;

pub use picker::ColorPicker;
pub use value::ColorValue;

use std::sync::atomic::{AtomicU64, Ordering};

/// One change a color picker reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColorEdit {
    /// `None` clears the color.
    pub color: Option<ColorValue>,
    /// The same for every change of one drag, one held key or one visit to a
    /// text field. Undoing takes them back together.
    pub gesture: u64,
    /// Whether the gesture ends here, which is when a color counts as used.
    pub done: bool,
    /// Whether the panel closes with this change and gives up the keyboard.
    pub closes: bool,
}

impl ColorEdit {
    /// The color as `0xRRGGBB`, for hosts that store no opacity.
    pub fn rgb(&self) -> Option<u32> {
        self.color.map(|color| color.rgb)
    }

    /// A choice complete in itself.
    pub fn choice(color: Option<ColorValue>) -> Self {
        Self {
            color,
            gesture: next_gesture(),
            done: true,
            closes: true,
        }
    }
}

/// A number no earlier gesture had.
pub fn next_gesture() -> u64 {
    static LAST: AtomicU64 = AtomicU64::new(0);
    LAST.fetch_add(1, Ordering::Relaxed) + 1
}

/// What a picker offers beside its palette.
#[derive(Clone, Copy)]
struct Extras {
    /// Colors outside the palette.
    more: bool,
    /// Opacity in the editor.
    alpha: bool,
    /// Picking a color from the screen.
    eyedropper: bool,
    /// Where the editor starts without a current color.
    start: u32,
}
