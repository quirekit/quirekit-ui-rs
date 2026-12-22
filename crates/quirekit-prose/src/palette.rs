//! The colors of formatted text, as the web prose has them.

use gpui_kit::{Rgba, rgb, rgba};

use quirekit_ui::Colors;

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub dark: bool,
    pub text: Rgba,
    /// Quotes, language names and source shown as written.
    pub secondary: Rgba,
    pub link: Rgba,
    pub highlight: Rgba,
    /// Inline code, table headers and neutral callouts.
    pub subtle: Rgba,
    /// Every second table row.
    pub stripe: Rgba,
    pub line: Rgba,
    pub bar: Rgba,
    pub code: Rgba,
    pub frame: Rgba,
    pub checked: Rgba,
    pub check: Rgba,
    pub unchecked: Rgba,
    pub selection: Rgba,
}

impl Palette {
    pub fn new(colors: Colors) -> Palette {
        let pair = |light, dark| rgb(if colors.dark { dark } else { light });
        let faded = |color: Rgba, a| Rgba { a, ..color };
        // Looks like `surface-subtle` on a page, and still shows on a tinted one,
        // such as a message bubble.
        let subtle = rgba(if colors.dark { 0x97bfec0f } else { 0x234b9b0d });
        let line = pair(0xeaeef5, 0x202a39);
        Palette {
            dark: colors.dark,
            text: colors.text,
            secondary: pair(0x2b3545, 0xb5c0ce),
            link: pair(0x425be1, 0x7694ff),
            highlight: rgba(if colors.dark { 0xffd60052 } else { 0xfff67acc }),
            subtle,
            stripe: faded(subtle, subtle.a * 0.6),
            line,
            bar: pair(0xdde2ea, 0x283344),
            code: faded(colors.text, 0.025),
            frame: line,
            checked: rgb(0x425be1),
            check: rgb(0xffffff),
            unchecked: colors.outline,
            selection: faded(colors.accent, if colors.dark { 0.32 } else { 0.2 }),
        }
    }

    /// The surface and edge of a callout.
    pub fn callout(self, kind: &str) -> (Rgba, Rgba) {
        let pair = |light: (u32, u32), dark: (u32, u32)| {
            let (surface, edge) = if self.dark { dark } else { light };
            (rgb(surface), rgb(edge))
        };
        match kind {
            "info" | "note" | "important" | "decision" => {
                pair((0xf1f7ff, 0xbed8ff), (0x182331, 0x173561))
            }
            "tip" | "success" => pair((0xedfaf0, 0xb6e3c2), (0x19241c, 0x173d25)),
            "warning" | "caution" => pair((0xfff6eb, 0xffe6c7), (0x2e2418, 0x5d4017)),
            "danger" => pair((0xfff4f4, 0xffc9cc), (0x341e20, 0x60212a)),
            _ => (self.subtle, self.line),
        }
    }
}
