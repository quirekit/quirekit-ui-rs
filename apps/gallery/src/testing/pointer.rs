//! The pointer over the parts of a page, as the frame resolves it.
use super::visit;
use gpui_kit::{
    ElementId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput,
    Point, Role, SharedString, TestAppContext, WindowHandle,
    base::Root,
    prelude::*,
    px,
    test::{ElementSnapshot, TestQueryExt as _, TestWindowExt as _},
};

pub const ARROW: &str = "Arrow";
pub const HAND: &str = "PointingHand";
pub const TEXT: &str = "IBeam";
pub const NO: &str = "OperationNotAllowed";
pub const GRAB: &str = "OpenHand";
pub const HELD: &str = "ClosedHand";
pub const CROSS: &str = "Crosshair";

/// A page, what is pressed first, one after another with `>`, and the cursor over each part. A part is the
/// label or the id of an element.
pub type Parts = (
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
);

type Gallery = WindowHandle<Root>;

fn send(cx: &mut TestAppContext, window: Gallery, event: PlatformInput) {
    cx.update_window(window.into(), |_, w, cx| {
        w.dispatch_event(event, cx);
        w.render_frame(cx);
    })
    .unwrap();
}

pub fn moved(cx: &mut TestAppContext, window: Gallery, at: Point<Pixels>, held: bool) -> String {
    let event = MouseMoveEvent {
        position: at,
        pressed_button: held.then_some(MouseButton::Left),
        modifiers: Default::default(),
    };
    send(cx, window, PlatformInput::MouseMove(event));
    cx.run_until_parked();
    cx.update(|app| {
        let state = app.debug_state();
        let last = state["windows"].as_array().and_then(|all| all.last());
        last.and_then(|window| window["cursor_style"].as_str())
            .unwrap_or(ARROW)
            .to_owned()
    })
}

pub fn press(cx: &mut TestAppContext, window: Gallery, at: Point<Pixels>) {
    moved(cx, window, at, false);
    let event = MouseDownEvent {
        position: at,
        button: MouseButton::Left,
        click_count: 1,
        modifiers: Default::default(),
        first_mouse: false,
    };
    send(cx, window, PlatformInput::MouseDown(event));
}

pub fn release(cx: &mut TestAppContext, window: Gallery, at: Point<Pixels>) {
    let event = MouseUpEvent {
        position: at,
        button: MouseButton::Left,
        click_count: 1,
        modifiers: Default::default(),
    };
    send(cx, window, PlatformInput::MouseUp(event));
}

pub fn elements(cx: &mut TestAppContext, window: Gallery) -> Vec<ElementSnapshot> {
    cx.run_until_parked();
    cx.update_window(window.into(), |_, w, cx| {
        w.render_frame(cx);
        w.elements()
    })
    .unwrap()
}

/// Where the part is: one that came with the opened layer before one under it.
pub fn part(
    all: &[ElementSnapshot],
    under: &[ElementSnapshot],
    name: &str,
) -> Option<Point<Pixels>> {
    let id = ElementId::from(SharedString::from(name.to_owned()));
    let mut found = all
        .iter()
        .filter(|it| it.label() == Some(name) || it.path().last() == Some(&id))
        .map(|it| (under.iter().any(|old| old.path() == it.path()), it))
        // The navigation beside the page repeats some labels.
        .filter(|(_, it)| it.path().contains(&ElementId::from("guide-page")))
        .filter(|(_, it)| it.bounds().size.width > px(2.))
        .collect::<Vec<_>>();
    found.sort_by_key(|(old, _)| *old);
    found.first().map(|(_, it)| it.bounds().center())
}

/// Opens the page and presses each part of `path`, if any. Returns what was
/// there before the last press.
pub fn open(
    cx: &mut TestAppContext,
    page: &'static str,
    path: &str,
) -> (Gallery, Vec<ElementSnapshot>) {
    let window = visit(cx, page, &[]);
    let mut under = Vec::new();
    for opener in path.split('>').filter(|opener| !opener.is_empty()) {
        let all = elements(cx, window);
        let at = part(&all, &under, opener).unwrap_or_else(|| panic!("{page}: no {opener}"));
        press(cx, window, at);
        release(cx, window, at);
        under = all;
    }
    (window, under)
}

/// Checks the cursor over each of these parts.
pub fn has_cursors(cx: &mut TestAppContext, parts: &[Parts]) {
    let mut wrong = Vec::new();
    for &(page, opener, inside) in parts {
        let (window, under) = open(cx, page, opener);
        for &(name, expected) in inside {
            let Some(at) = part(&elements(cx, window), &under, name) else {
                wrong.push(format!("{page} {opener}: no {name}"));
                continue;
            };
            let found = moved(cx, window, at, false);
            if found != expected {
                wrong.push(format!(
                    "{page} {opener}: {name} is {found}, not {expected}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A page with something to press, if `of` picks it, is among these parts.
pub fn declares_cursors(cx: &mut TestAppContext, parts: &[Parts], of: impl Fn(&str) -> bool) {
    let mut missing = Vec::new();
    for page in cx.update(|cx| crate::docs::kit_pages(cx)) {
        if !of(page) || parts.iter().any(|(name, ..)| *name == page) {
            continue;
        }
        let window = visit(cx, page, &[]);
        let presses = elements(cx, window).iter().any(|it| {
            let chrome = matches!(it.label(), Some("重置示例" | "查看代码"));
            !chrome
                && it.bounds().left() > px(230.)
                && it.bounds().top() > px(250.)
                && matches!(
                    it.role(),
                    Some(
                        Role::Button
                            | Role::CheckBox
                            | Role::ComboBox
                            | Role::Link
                            | Role::ListBoxOption
                            | Role::RadioButton
                            | Role::Slider
                            | Role::Switch
                            | Role::Tab
                            | Role::TextInput
                    )
                )
        });
        if presses {
            missing.push(page);
        }
    }
    assert!(missing.is_empty(), "undeclared: {missing:?}");
}
