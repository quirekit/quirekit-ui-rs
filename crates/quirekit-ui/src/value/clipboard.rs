use gpui_kit::{App, Window};

/// Copies a text, and calls `copied` once the clipboard has it. A browser may
/// refuse: then a message says so and `copied` is not called. It runs after the
/// current event, so it may update the view that asked.
pub fn copy_text(
    text: impl Into<String>,
    window: &mut Window,
    cx: &mut App,
    copied: impl FnOnce(&mut Window, &mut App) + 'static,
) {
    let text = text.into();
    #[cfg(not(target_family = "wasm"))]
    {
        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(text));
        window.defer(cx, copied);
    }
    #[cfg(target_family = "wasm")]
    {
        // Asked at once, because a browser only allows it during a press.
        let written = write(&text);
        window
            .spawn(cx, async move |cx| {
                let done = match written {
                    Some(written) => wasm_bindgen_futures::JsFuture::from(written).await.is_ok(),
                    None => false,
                };
                let _ = cx.update(|window, cx| {
                    if done {
                        copied(window, cx);
                    } else {
                        crate::Toast::new(crate::locale().value.copy_refused)
                            .tone(crate::Tone::Danger)
                            .show(window, cx);
                    }
                });
            })
            .detach();
    }
}

/// `App::write_to_clipboard` does not tell whether the browser allowed it.
#[cfg(target_family = "wasm")]
fn write(text: &str) -> Option<js_sys::Promise> {
    let navigator = web_sys::window()?.navigator();
    // Pages without a secure connection have no clipboard.
    let found = js_sys::Reflect::get(&navigator, &"clipboard".into()).ok()?;
    (!found.is_undefined()).then(|| navigator.clipboard().write_text(text))
}
