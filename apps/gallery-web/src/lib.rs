//! The component gallery in a browser, drawn on one canvas, with the pages of the chat components.
#![cfg(target_family = "wasm")]

use gpui_kit::{
    App, Application, AsyncApp, KeyBinding, NoAction,
    component::input::{
        Copy, Cut, Enter, MoveEnd, MoveHome, MoveToEnd, MoveToNextWord, MoveToPreviousWord,
        MoveToStart, Paste, Redo, SelectAll, SelectToEnd, SelectToEndOfLine, SelectToNextWordEnd,
        SelectToPreviousWordStart, SelectToStart, SelectToStartOfLine, Undo,
    },
    web::{CanvasFontFallback, WebBackendPreference, WebPlatform},
};
use quirekit_chat_gallery::EXTENSION;
use quirekit_gallery::{Embed, Start, launch, use_dark};
use std::{borrow::Cow, cell::RefCell, rc::Rc};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// The page passes the distance on to the document around it.
    #[wasm_bindgen(js_namespace = globalThis, js_name = scrollOuterPage)]
    fn scroll_outer_page(by: f32);
}

thread_local! {
    static OPEN: RefCell<Option<AsyncApp>> = const { RefCell::new(None) };
}

/// Opens the gallery. `fonts` are whole font files: the browser's own fonts only
/// stand in for Chinese characters and emoji that these lack. `component` names
/// the page to open, and `embed` leaves only its examples.
#[wasm_bindgen]
pub fn start(
    fonts: Vec<js_sys::Uint8Array>,
    docs: bool,
    english: bool,
    dark: Option<bool>,
    component: Option<String>,
    embed: bool,
) {
    gpui_kit::platform::web_init();
    // Threads need a nightly compiler and response headers for isolation.
    let platform = WebPlatform::new_with_backend_and_font_fallback(
        false,
        WebBackendPreference::Auto,
        CanvasFontFallback::EmojiAndCjk,
    );
    let application = Application::with_platform(Rc::new(platform));
    let files: Vec<Vec<u8>> = fonts.iter().map(|font| font.to_vec()).collect();
    let fonts = files.iter().cloned().map(Cow::Owned).collect();
    let start = Start {
        docs,
        english,
        dark,
        component,
        embed: embed.then_some(Embed {
            scroll: |by, _| scroll_outer_page(by.as_f32()),
        }),
    };
    launch(application, start, Some(&EXTENSION), move |cx| {
        OPEN.set(Some(cx.to_async()));
        cx.text_system()
            .add_fonts(fonts)
            .expect("the fonts of the page can be read");
        quirekit_prose::add_fonts(files, cx);
        if cx.platform_info().is_mac() {
            bind_mac_keys(cx);
        }
    });
}

/// Changes the theme of the open gallery.
#[wasm_bindgen]
pub fn appearance(dark: bool) {
    OPEN.with_borrow(|open| {
        if let Some(cx) = open {
            cx.update(|cx| use_dark(dark, cx));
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
        KeyBinding::new(
            "cmd-enter",
            Enter {
                secondary: true,
                shift: false,
            },
            field,
        ),
        // Sends on other systems only.
        KeyBinding::new("ctrl-enter", NoAction, field),
        KeyBinding::new("cmd-a", SelectAll, Some("TextView")),
        KeyBinding::new("cmd-c", Copy, Some("TextView")),
    ]);
}
