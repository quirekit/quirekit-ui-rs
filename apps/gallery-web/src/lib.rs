//! The component gallery in a browser, drawn on one canvas.
#![cfg(target_family = "wasm")]

use gpui_kit::{
    App, Application, KeyBinding,
    component::input::{
        Copy, Cut, MoveEnd, MoveHome, MoveToEnd, MoveToNextWord, MoveToPreviousWord, MoveToStart,
        Paste, Redo, SelectAll, SelectToEnd, SelectToEndOfLine, SelectToNextWordEnd,
        SelectToPreviousWordStart, SelectToStart, SelectToStartOfLine, Undo,
    },
    web::{CanvasFontFallback, WebBackendPreference, WebPlatform},
};
use quirekit_gallery::{Start, launch};
use std::{borrow::Cow, rc::Rc};
use wasm_bindgen::prelude::*;

/// Opens the gallery. `fonts` are whole font files: the browser's own fonts only
/// stand in for Chinese characters and emoji that these lack.
#[wasm_bindgen]
pub fn start(fonts: Vec<js_sys::Uint8Array>, docs: bool, english: bool) {
    gpui_kit::platform::web_init();
    // Threads need a nightly compiler and response headers for isolation.
    let platform = WebPlatform::new_with_backend_and_font_fallback(
        false,
        WebBackendPreference::Auto,
        CanvasFontFallback::EmojiAndCjk,
    );
    let application = Application::with_platform(Rc::new(platform));
    let fonts = fonts.iter().map(|font| Cow::Owned(font.to_vec())).collect();
    launch(application, Start { docs, english }, None, move |cx| {
        cx.text_system()
            .add_fonts(fonts)
            .expect("the fonts of the page can be read");
        if cx.platform_info().is_mac() {
            bind_mac_keys(cx);
        }
    });
}

/// GPUI Kit picks its keys when it is compiled, and a browser gets those of Windows.
fn bind_mac_keys(cx: &mut App) {
    let field = Some("Input");
    cx.bind_keys([
        KeyBinding::new("cmd-a", SelectAll, field),
        KeyBinding::new("cmd-c", Copy, field),
        KeyBinding::new("cmd-x", Cut, field),
        KeyBinding::new("cmd-v", Paste, field),
        KeyBinding::new("cmd-z", Undo, field),
        KeyBinding::new("cmd-shift-z", Redo, field),
        KeyBinding::new("cmd-left", MoveHome, field),
        KeyBinding::new("cmd-right", MoveEnd, field),
        KeyBinding::new("cmd-up", MoveToStart, field),
        KeyBinding::new("cmd-down", MoveToEnd, field),
        KeyBinding::new("alt-left", MoveToPreviousWord, field),
        KeyBinding::new("alt-right", MoveToNextWord, field),
        KeyBinding::new("cmd-shift-left", SelectToStartOfLine, field),
        KeyBinding::new("cmd-shift-right", SelectToEndOfLine, field),
        KeyBinding::new("cmd-shift-up", SelectToStart, field),
        KeyBinding::new("cmd-shift-down", SelectToEnd, field),
        KeyBinding::new("alt-shift-left", SelectToPreviousWordStart, field),
        KeyBinding::new("alt-shift-right", SelectToNextWordEnd, field),
        KeyBinding::new("cmd-a", SelectAll, Some("TextView")),
        KeyBinding::new("cmd-c", Copy, Some("TextView")),
    ]);
}
