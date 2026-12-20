//! Keys that make a whole toolbar one stop for the Tab key.
use gpui_kit::{App, FocusHandle, Global, KeyBinding, Window, actions};

pub(super) const CONTEXT: &str = "QuireToolbar";

actions!(quire_toolbar, [LeaveForward, LeaveBack]);

struct Bound;

impl Global for Bound {}

/// Binds the keys once per app.
pub(crate) fn bind(cx: &mut App) {
    if cx.has_global::<Bound>() {
        return;
    }
    cx.set_global(Bound);
    cx.bind_keys([
        KeyBinding::new("tab", LeaveForward, Some(CONTEXT)),
        KeyBinding::new("shift-tab", LeaveBack, Some(CONTEXT)),
    ]);
}

/// Whether the keyboard is in something a tool opened, or in a text field:
/// those use the arrow keys themselves.
pub(super) fn inside_a_tool(window: &Window) -> bool {
    let stack = window.context_stack();
    let within = stack.iter().rposition(|context| context.contains(CONTEXT));
    within.is_some_and(|at| {
        stack[at + 1..].iter().any(|context| {
            ["PopoverContent", "Input", "Dialog", "Tree"]
                .iter()
                .any(|name| context.contains(name))
        })
    })
}

/// Moves the keyboard to the last tool, or the first.
pub(super) fn go_to_end(bar: &FocusHandle, last: bool, window: &mut Window, cx: &mut App) {
    let Some(start) = window.focused(cx) else {
        return;
    };
    let mut at = start.clone();
    loop {
        if last {
            window.focus_next(cx);
        } else {
            window.focus_prev(cx);
        }
        let Some(next) = window.focused(cx) else {
            break;
        };
        if next == start || next == at || !bar.contains_focused(window, cx) {
            break;
        }
        at = next;
    }
    window.focus(&at, cx);
}

/// Goes on from the bar as the Tab key does elsewhere. Starting from the tool
/// at the end skips the ones between.
pub(super) fn leave(bar: &FocusHandle, forward: bool, window: &mut Window, cx: &mut App) {
    if !inside_a_tool(window) {
        go_to_end(bar, forward, window, cx);
    }
    // The window's own action, which also keeps the keyboard inside a dialog.
    let name = if forward {
        "root::Tab"
    } else {
        "root::TabPrev"
    };
    match cx.build_action(name, None) {
        Ok(action) => window.dispatch_action(action, cx),
        Err(_) if forward => window.focus_next(cx),
        Err(_) => window.focus_prev(cx),
    }
}
