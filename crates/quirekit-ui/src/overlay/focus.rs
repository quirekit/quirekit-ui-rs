use gpui_kit::{App, ElementId, FocusHandle, WeakFocusHandle, Window};

struct Held {
    open: bool,
    focus: FocusHandle,
    previous: Option<WeakFocusHandle>,
}

/// Move the keyboard into a modal surface when it opens, and back when it closes.
/// Call it on every frame. The handle returned belongs to the surface.
pub(crate) fn hold_focus(
    id: &ElementId,
    open: bool,
    initial: Option<&FocusHandle>,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    let state = window.use_keyed_state((id.clone(), "dialog"), cx, |_, cx| Held {
        open: false,
        focus: cx.focus_handle(),
        previous: None,
    });
    let focus = state.read(cx).focus.clone();
    if state.read(cx).open != open {
        if open {
            let target = initial.cloned().unwrap_or_else(|| focus.clone());
            let held = state.downgrade();
            // A menu that closes in the same frame gives the keyboard back
            // after it, which is also whom to give it back to later.
            window.defer(cx, move |window, cx| {
                window.defer(cx, move |window, cx| {
                    let previous = window.focused(cx).map(|handle| handle.downgrade());
                    let opened = held.update(cx, |held, _| {
                        if held.open {
                            held.previous = previous;
                        }
                        held.open
                    });
                    if opened.unwrap_or_default() {
                        target.focus(window, cx);
                    }
                });
            });
        } else {
            let previous = state
                .update(cx, |state, _| state.previous.take())
                .and_then(|handle| handle.upgrade());
            // A close handler that already moved focus elsewhere keeps its choice.
            if focus.contains_focused(window, cx) {
                window.defer(cx, move |window, cx| match previous {
                    Some(previous) => previous.focus(window, cx),
                    None => window.blur(cx),
                });
            }
        }
        state.update(cx, |state, _| state.open = open);
    }
    focus
}
