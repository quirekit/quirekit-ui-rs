use super::*;
use gpui_kit::WindowHandle;

type Handle = WindowHandle<Root>;

/// Runs each step in its own window update, so that the events of one step are
/// handled before the next.
fn step<T>(cx: &mut TestAppContext, at: Handle, run: impl FnOnce(&mut Window, &mut App) -> T) -> T {
    let out = cx
        .update_window(at.into(), |_, w, cx| {
            w.render_frame(cx);
            run(w, cx)
        })
        .unwrap();
    cx.run_until_parked();
    out
}

fn dates(cx: &mut TestAppContext) -> Handle {
    let (at, _) = open_gallery(cx, 1060., 1400.);
    step(cx, at, |w, cx| w.click("docs", cx));
    step(cx, at, |w, cx| open_page(w, "DatePicker", cx));
    at
}

/// The text in one end of a field.
fn text(cx: &mut TestAppContext, at: Handle, field: &'static str, end: usize) -> String {
    step(cx, at, |w, _| {
        let input = w.within(field).find(("end", end));
        input.value().unwrap_or_default().to_owned()
    })
}

fn click(cx: &mut TestAppContext, at: Handle, field: &'static str, id: &'static str) {
    step(cx, at, |w, cx| w.within(field).click(id, cx));
}

fn press(cx: &mut TestAppContext, at: Handle, key: &'static str) {
    step(cx, at, |w, cx| w.press(key, cx));
}

fn is_open(cx: &mut TestAppContext, at: Handle) -> bool {
    step(cx, at, |w, _| w.try_find("panel").is_some())
}

/// Presses the field `x` from its left edge, or from its right edge when negative.
fn press_at(cx: &mut TestAppContext, at: Handle, field: &'static str, x: f32) {
    step(cx, at, |w, cx| {
        let width = w.within(field).find("frame").bounds().size.width;
        let x = if x < 0. { width + px(x) } else { px(x) };
        w.within(field)
            .click_at("frame", gpui_kit::point(x, px(14.)), cx);
    });
}

#[gpui_kit::test]
fn every_part_of_the_field_opens_the_panel(cx: &mut TestAppContext) {
    let at = dates(cx);
    let height = step(cx, at, |w, _| {
        w.within("due").find("frame").bounds().size.height
    });
    assert_eq!(height, px(28.));
    for x in [2., 60., 200., -16.] {
        press_at(cx, at, "due", x);
        assert!(is_open(cx, at), "a press at {x}");
        press_at(cx, at, "due", x);
        assert!(!is_open(cx, at), "a second press at {x}");
    }
    press_at(cx, at, "due", 60.);
    step(cx, at, |w, cx| w.input("2027-01-05", cx));
    click(cx, at, "due", "2026-09-18");
    assert_eq!(text(cx, at, "due", 0), "2026-09-18");
    assert!(!is_open(cx, at));

    // The keyboard opens the panel from the field, where it returns afterwards.
    for key in ["enter", "space", "down"] {
        press(cx, at, key);
        assert!(is_open(cx, at), "{key}");
        press(cx, at, "right");
        press(cx, at, "escape");
        assert!(!is_open(cx, at));
        assert_eq!(text(cx, at, "due", 0), "2026-09-18");
    }
    for key in ["enter", "right", "enter"] {
        press(cx, at, key);
    }
    assert_eq!(text(cx, at, "due", 0), "2026-09-19");

    click(cx, at, "due", "clear");
    assert_eq!(text(cx, at, "due", 0), "");
    assert!(!is_open(cx, at));
    for field in ["fixed", "locked"] {
        press_at(cx, at, field, 60.);
        assert!(!is_open(cx, at), "{field}");
    }
    // A field that only shows its value still takes the focus.
    for (field, takes) in [("fixed", true), ("locked", false)] {
        press_at(cx, at, field, -4.);
        press(cx, at, "enter");
        assert!(!is_open(cx, at), "{field}");
        let focused = step(cx, at, |w, _| w.within(field).find("frame").focused());
        assert_eq!(focused == Some(true), takes, "{field}");
    }
}

#[gpui_kit::test]
fn the_pressed_end_of_a_range_is_chosen_first(cx: &mut TestAppContext) {
    let at = dates(cx);
    // The start stays when the end is pressed, so one choice is enough.
    step(cx, at, |w, cx| w.within("trip").click(("end", 1usize), cx));
    click(cx, at, "trip", "2026-09-20");
    assert!(!is_open(cx, at));
    assert_eq!(text(cx, at, "trip", 0), "2026-09-06");
    assert_eq!(text(cx, at, "trip", 1), "2026-09-20");
    // Pressing the other end turns the open panel to it.
    step(cx, at, |w, cx| w.within("trip").click(("end", 0usize), cx));
    step(cx, at, |w, cx| w.within("trip").click(("end", 1usize), cx));
    assert!(is_open(cx, at));
    click(cx, at, "trip", "2026-09-22");
    assert_eq!(text(cx, at, "trip", 1), "2026-09-22");
    // A choice that was begun is dropped with the panel.
    step(cx, at, |w, cx| w.within("trip").click(("end", 0usize), cx));
    click(cx, at, "trip", "2026-09-10");
    assert!(is_open(cx, at));
    // The field shows the new start alone, without keeping it.
    assert_eq!(text(cx, at, "trip", 0), "2026-09-10");
    assert_eq!(text(cx, at, "trip", 1), "");
    press(cx, at, "escape");
    assert_eq!(text(cx, at, "trip", 0), "2026-09-06");
    let end = |at: usize| move |w: &mut Window| w.within("trip").find(("end", at)).focused();
    assert_eq!(
        step(cx, at, |w, _| end(0)(w)),
        Some(true),
        "the end it opened from"
    );
    // Each end takes the focus, and the panel opens for the one that has it.
    for key in ["tab", "enter", "right", "enter"] {
        press(cx, at, key);
    }
    assert_eq!(text(cx, at, "trip", 0), "2026-09-06");
    assert_eq!(text(cx, at, "trip", 1), "2026-09-07");
}

#[gpui_kit::test]
fn a_range_takes_its_ends_in_any_order(cx: &mut TestAppContext) {
    let at = dates(cx);
    press_at(cx, at, "trip", 2.);
    click(cx, at, "trip", "2026-10-03");
    assert!(step(cx, at, |w, _| w.try_find("panel").is_some()));
    click(cx, at, "trip", "2026-09-28");
    assert_eq!(text(cx, at, "trip", 0), "2026-09-28");
    assert_eq!(text(cx, at, "trip", 1), "2026-10-03");
}

#[gpui_kit::test]
fn a_time_waits_for_the_confirm_button(cx: &mut TestAppContext) {
    let at = dates(cx);
    press_at(cx, at, "publish", 2.);
    click(cx, at, "publish", "2026-09-20");
    step(cx, at, |w, cx| {
        w.within(("unit", 0usize)).click(11usize, cx);
    });
    assert_eq!(text(cx, at, "publish", 0), "2026-09-06 09:30");
    click(cx, at, "publish", "confirm");
    assert_eq!(text(cx, at, "publish", 0), "2026-09-20 11:30");

    // The end cannot come before the start.
    press_at(cx, at, "window", 2.);
    step(cx, at, |w, cx| {
        w.within("window").click(("end", 1usize), cx)
    });
    assert!(step(cx, at, |w, _| w.try_find("panel").is_some()));
    click(cx, at, "window", "2026-09-01");
    let blocked = step(cx, at, |w, _| w.find("confirm").disabled());
    assert_eq!(blocked, Some(true));
    // The field shows the draft until the panel closes without taking it.
    assert_eq!(text(cx, at, "window", 1), "2026-09-01 17:00:00");
    step(cx, at, |w, cx| w.press("escape", cx));
    assert_eq!(text(cx, at, "window", 1), "2026-09-10 17:00:00");
    step(cx, at, |w, cx| {
        w.within("window").click(("end", 1usize), cx)
    });
    click(cx, at, "window", "2026-09-12");
    click(cx, at, "window", "confirm");
    assert_eq!(text(cx, at, "window", 1), "2026-09-12 17:00:00");
}

#[gpui_kit::test]
fn refused_days_cannot_be_chosen(cx: &mut TestAppContext) {
    let at = dates(cx);
    press_at(cx, at, "workday", 2.);
    click(cx, at, "workday", "2026-09-12");
    assert!(step(cx, at, |w, _| w.try_find("panel").is_some()));
    click(cx, at, "workday", "2026-09-11");
    assert_eq!(text(cx, at, "workday", 0), "2026-09-11");
}

#[gpui_kit::test]
fn a_complete_start_hands_over_to_the_end(cx: &mut TestAppContext) {
    let at = dates(cx);
    click(cx, at, "window", "clear");
    press_at(cx, at, "window", 2.);
    // Today, then one unit after another.
    step(cx, at, |w, cx| w.press("enter", cx));
    for unit in 0..3usize {
        assert_eq!(text(cx, at, "window", 0), "");
        step(cx, at, |w, cx| w.within(("unit", unit)).click(1usize, cx));
    }
    assert!(text(cx, at, "window", 0).ends_with("01:01:01"));
    // The same steps fill in the end, and nothing is kept before the button.
    step(cx, at, |w, cx| w.press("enter", cx));
    for unit in 0..3usize {
        step(cx, at, |w, cx| w.within(("unit", unit)).click(2usize, cx));
    }
    assert!(text(cx, at, "window", 1).ends_with("02:02:02"));
    step(cx, at, |w, cx| w.press("escape", cx));
    assert_eq!(text(cx, at, "window", 0), "");
    assert_eq!(text(cx, at, "window", 1), "");
}

#[gpui_kit::test]
fn two_editors_fill_a_range_side_by_side(cx: &mut TestAppContext) {
    let at = dates(cx);
    press_at(cx, at, "booking", 2.);
    for (end, day, hour) in [(1usize, "2026-09-12", 18usize), (0, "2026-09-11", 8)] {
        step(cx, at, |w, cx| w.within(("editor", end)).click(day, cx));
        step(cx, at, |w, cx| {
            let mut editor = w.within(("editor", end));
            editor.within(("unit", 0usize)).click(hour, cx);
        });
    }
    click(cx, at, "booking", "confirm");
    assert_eq!(text(cx, at, "booking", 0), "2026-09-11 08:30");
    assert_eq!(text(cx, at, "booking", 1), "2026-09-12 18:00");
}

#[gpui_kit::test]
fn an_end_pressed_in_an_empty_range_waits_for_a_start(cx: &mut TestAppContext) {
    let at = dates(cx);
    click(cx, at, "trip", "clear");
    step(cx, at, |w, cx| w.within("trip").click(("end", 1usize), cx));
    // Today, then the day after it.
    press(cx, at, "enter");
    assert_ne!(text(cx, at, "trip", 0), "");
    assert_eq!(text(cx, at, "trip", 1), "");
    press(cx, at, "right");
    press(cx, at, "enter");
    assert!(!is_open(cx, at));
    assert!(text(cx, at, "trip", 1) > text(cx, at, "trip", 0));
    let focused = step(cx, at, |w, _| {
        w.within("trip").find(("end", 1usize)).focused()
    });
    assert_eq!(focused, Some(true));
}
