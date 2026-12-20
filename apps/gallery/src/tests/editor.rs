//! Components an editor is made of.
use super::{kit::visit, *};
use gpui_kit::{
    LongPressEvent, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    Point, TouchPhase, point,
};
use std::time::Duration;

fn send(w: &mut Window, event: impl gpui_kit::InputEvent, cx: &mut App) {
    w.dispatch_event(event.to_platform_input(), cx);
}

pub(super) fn press_at(w: &mut Window, position: Point<Pixels>, cx: &mut App) {
    let down = MouseDownEvent {
        button: MouseButton::Left,
        position,
        click_count: 1,
        ..Default::default()
    };
    send(w, down, cx);
}

pub(super) fn move_to(w: &mut Window, position: Point<Pixels>, cx: &mut App) {
    let moved = MouseMoveEvent {
        position,
        pressed_button: Some(MouseButton::Left),
        modifiers: Modifiers::default(),
    };
    send(w, moved, cx);
}

pub(super) fn release_at(w: &mut Window, position: Point<Pixels>, cx: &mut App) {
    let up = MouseUpEvent {
        button: MouseButton::Left,
        position,
        click_count: 1,
        ..Default::default()
    };
    send(w, up, cx);
}

fn note(w: &mut Window) -> String {
    let note = w.find("selecting-note");
    note.label().unwrap_or_default().to_owned()
}

/// The middle of the gap before the character at `column` of the first line.
fn text_at(w: &mut Window, column: f32) -> Point<Pixels> {
    w.find("selecting-text").bounds().origin + point(px(column * 28.), px(20.))
}

#[gpui_kit::test]
fn a_toolbar_is_one_stop_with_arrows_inside(cx: &mut TestAppContext) {
    let focused =
        |w: &mut Window, id: &'static str| w.within("demo-bar").find(id).focused() == Some(true);
    visit(
        cx,
        "Toolbar",
        &[
            &|w, cx| {
                w.click("tab-examples", cx);
                for _ in 0..20 {
                    if focused(w, "bar-bold") {
                        break;
                    }
                    w.press("tab", cx);
                    w.render_frame(cx);
                }
            },
            &|w, cx| {
                assert!(focused(w, "bar-bold"));
                w.press("right", cx);
            },
            &|w, cx| {
                assert!(focused(w, "bar-italic"));
                w.press("end", cx);
            },
            &|w, cx| {
                assert!(focused(w, "bar-add-image"));
                w.press("right", cx);
            },
            &|w, cx| {
                assert!(focused(w, "bar-bold"), "it goes on at the other end");
                w.press("right", cx);
            },
            &|w, cx| w.press("tab", cx),
            &|w, _| {
                for id in ["bar-bold", "bar-italic", "bar-underline", "bar-add-image"] {
                    assert!(!focused(w, id), "Tab leaves the bar: {id}");
                }
            },
        ],
    );
}

#[gpui_kit::test]
fn a_toolbar_puts_what_does_not_fit_behind_a_button(cx: &mut TestAppContext) {
    visit(
        cx,
        "Toolbar",
        &[
            &|_, _| {},
            &|w, cx| {
                let bar = w.within("demo-bar-more");
                assert!(bar.try_find("bar-bold").is_some());
                assert!(
                    w.within("demo-bar-more")
                        .try_find("bar-add-image")
                        .is_none()
                );
                w.within("demo-bar-more").click("more-tools", cx);
            },
            &|w, cx| {
                w.within("popover-panel").find("bar-add-image");
                w.press("escape", cx);
            },
            &|w, _| assert!(w.try_find("popover-panel").is_none()),
        ],
    );
}

#[gpui_kit::test]
fn an_inspector_says_the_most_pressing_thing_once(cx: &mut TestAppContext) {
    let shown = |w: &mut Window| {
        ["error", "busy", "disabled", "mixed"]
            .into_iter()
            .filter(|state| {
                w.try_find(format!("inspector-{state}").as_str().to_owned())
                    .is_some()
            })
            .collect::<Vec<_>>()
    };
    visit(
        cx,
        "Inspector",
        &[
            &|w, cx| {
                assert!(shown(w).is_empty());
                w.click(("state", 4usize), cx);
            },
            &|w, cx| {
                assert_eq!(shown(w), ["error"]);
                w.click(("state", 1usize), cx);
            },
            &|w, cx| {
                assert_eq!(shown(w), ["mixed"]);
                w.click(("state", 3usize), cx);
            },
            &|w, _| assert_eq!(shown(w), ["disabled"]),
        ],
    );
}

#[gpui_kit::test]
fn an_edit_bar_swaps_the_keyboard_for_a_panel(cx: &mut TestAppContext) {
    let panel =
        |w: &mut Window, name: &str| w.try_find(format!("edit-panel-edit-{name}")).is_some();
    let height = std::cell::Cell::new(px(0.));
    visit(
        cx,
        "EditBar",
        &[
            &|w, cx| w.within("demo-edit-bar").click("edit-text", cx),
            &|w, cx| {
                assert!(panel(w, "text"));
                height.set(w.find("demo-edit-bar").bounds().size.height);
                w.within("demo-edit-bar").click("edit-insert", cx);
            },
            &|w, cx| {
                assert!(panel(w, "insert") && !panel(w, "text"));
                let now = w.find("demo-edit-bar").bounds().size.height;
                assert_eq!(now, height.get(), "every panel is as high");
                // The same entry goes back to typing.
                w.within("demo-edit-bar").click("edit-insert", cx);
            },
            &|w, cx| {
                assert!(!panel(w, "insert"));
                w.within("demo-edit-bar").click("edit-text", cx);
            },
            &|w, cx| w.within("demo-edit-bar").click("edit-keyboard", cx),
            &|w, _| assert!(!panel(w, "text")),
        ],
    );
}

#[gpui_kit::test]
fn a_preset_counts_once_it_is_confirmed(cx: &mut TestAppContext) {
    let trigger = || (gpui_kit::ElementId::from("demo-cover"), "trigger");
    let name = move |w: &mut Window| {
        let trigger = w.find(trigger());
        trigger.label().unwrap_or_default().to_owned()
    };
    let open = |w: &mut Window| w.try_find("task-status").is_some();
    visit(
        cx,
        "PresetPicker",
        &[
            &|w, cx| w.click(trigger(), cx),
            &|w, cx| w.click(("cover", 2usize), cx),
            &|w, cx| {
                assert_eq!(name(w), "简洁", "choosing is not confirming");
                w.click("task-cancel", cx);
            },
            &|w, cx| {
                assert!(!open(w));
                assert_eq!(name(w), "简洁");
                w.click("demo-cover-fails", cx);
            },
            &|w, cx| w.click(trigger(), cx),
            &|w, cx| w.click(("cover", 2usize), cx),
            &|w, cx| w.click("task-confirm", cx),
            &|w, cx| {
                let status = w.find("task-status");
                assert_eq!(status.label(), Some("没有编辑权限，样式未改变"));
                w.press("escape", cx);
            },
            &|w, cx| w.click("demo-cover-fails", cx),
            &|w, cx| w.click(trigger(), cx),
            &|w, cx| w.click(("cover", 2usize), cx),
            &|w, cx| w.click("task-confirm", cx),
            &|_, _| {},
            &|w, _| {
                assert!(!open(w));
                assert_eq!(name(w), "宽松");
            },
        ],
    );
}

#[gpui_kit::test]
fn a_handle_moves_its_own_end_past_the_other(cx: &mut TestAppContext) {
    let middle = |w: &mut Window| w.find(("end-handle", 2usize)).bounds().center();
    visit(
        cx,
        "SelectionHandles",
        &[
            &|_, _| {},
            &|w, cx| {
                let grip = middle(w);
                press_at(w, grip, cx);
                move_to(w, grip - point(px(28. * 4.), px(0.)), cx);
                release_at(w, grip - point(px(28. * 4.), px(0.)), cx);
            },
            &|w, cx| {
                assert_eq!(note(w), "已选择“晨的”");
                // The focus is first now, and keeps its handle.
                let grip = w.find(("start-handle", 2usize)).bounds().center();
                press_at(w, grip, cx);
                move_to(w, grip + point(px(28. * 6.), px(0.)), cx);
                w.press("escape", cx);
            },
            &|w, _| assert_eq!(note(w), "已取消，保留当前选区"),
        ],
    );
}

#[gpui_kit::test]
fn a_held_mouse_selects_and_a_click_does_not(cx: &mut TestAppContext) {
    let handle = visit(
        cx,
        "SelectionGesture",
        &[&|_, _| {}, &|w, cx| {
            let at = text_at(w, 2.);
            press_at(w, at, cx);
            release_at(w, at, cx);
        }],
    );
    cx.executor().advance_clock(Duration::from_millis(600));
    cx.run_until_parked();
    let step = |cx: &mut TestAppContext, run: &dyn Fn(&mut Window, &mut App)| {
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            run(w, cx);
        })
        .unwrap();
        cx.run_until_parked();
    };
    step(cx, &|w, cx| {
        assert_eq!(note(w), "按住文字开始选择");
        let at = text_at(w, 2.);
        press_at(w, at, cx);
    });
    cx.executor().advance_clock(Duration::from_millis(500));
    cx.run_until_parked();
    step(cx, &|w, cx| {
        assert_eq!(note(w), "按住了文字，拖动即可扩大");
        let at = text_at(w, 5.);
        move_to(w, at, cx);
        release_at(w, at, cx);
    });
    step(cx, &|w, _| assert_eq!(note(w), "已选择“的河道”"));
}

#[gpui_kit::test]
fn a_held_finger_selects(cx: &mut TestAppContext) {
    let finger = |w: &mut Window, phase, from: f32, to: f32, cx: &mut App| {
        let event = LongPressEvent {
            phase,
            start_position: text_at(w, from),
            position: text_at(w, to),
        };
        send(w, event, cx);
    };
    visit(
        cx,
        "SelectionGesture",
        &[
            &|_, _| {},
            &|w, cx| finger(w, TouchPhase::Started, 1., 1., cx),
            &|w, cx| finger(w, TouchPhase::Moved, 1., 4., cx),
            &|w, cx| finger(w, TouchPhase::Ended, 1., 4., cx),
            &|w, cx| {
                assert_eq!(note(w), "已选择“晨的河”");
                // Away from the handles, which take the finger themselves.
                finger(w, TouchPhase::Started, 7., 7., cx);
            },
            &|w, cx| finger(w, TouchPhase::Ended, 7., 7., cx),
            &|w, _| assert_eq!(note(w), "长按了文字，可以在这里显示菜单"),
        ],
    );
}
