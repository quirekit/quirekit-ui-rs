use super::*;
use gpui_kit::{
    EntityInputHandler, InputEvent as _, Pixels, Point, TouchEvent, TouchId, TouchPhase, point,
};

// Later versions of GPUI give touches more fields.
#[allow(clippy::needless_update)]
fn finger(window: &mut Window, cx: &mut App, phase: TouchPhase, position: Point<Pixels>) {
    window.dispatch_event(
        TouchEvent {
            id: TouchId(1),
            phase,
            position,
            predicted_position: None,
            force: None,
            ..Default::default()
        }
        .to_platform_input(),
        cx,
    );
    window.render_frame(cx);
}

fn tap(window: &mut Window, cx: &mut App, at: Point<Pixels>) {
    finger(window, cx, TouchPhase::Started, at);
    finger(window, cx, TouchPhase::Ended, at);
}

#[gpui_kit::test]
fn small_viewport_keeps_touch_targets_visible(cx: &mut TestAppContext) {
    with_viewport(cx, 320., 320., |window, cx, view| {
        let mut buttons = [
            "bold",
            "underline",
            "strike",
            "reset",
            "appearance",
            "title",
        ]
        .map(|id| window.find(id).bounds())
        .to_vec();
        buttons.extend(["less", "more"].map(|id| window.within("size").find(id).bounds()));
        buttons.extend((0..3usize).map(|i| window.within("alignment").find(i).bounds()));
        buttons.extend((0..INKS.len()).map(|i| window.within("ink").find(i).bounds()));
        let visible = window.fully_visible_bounds();
        for (index, button) in buttons.iter().enumerate() {
            assert!(
                button.size.width >= px(44.) && button.size.height >= px(44.),
                "button {index}: {button:?}"
            );
            assert_eq!(button.intersect(&visible), *button);
            assert!(
                buttons[..index]
                    .iter()
                    .all(|other| !button.intersects(other)),
                "overlap at {button:?}"
            );
        }
        tap(window, cx, buttons[1].center());
        tap(window, cx, buttons[7].center());
        tap(window, cx, buttons[9].center());
        tap(window, cx, buttons.last().unwrap().center());
        let style = view.read(cx).style;
        assert!(style.underline);
        assert_eq!(style.points, TitleStyle::default().points + 1);
        assert_eq!(style.align, TextAlign::Center);
        assert_eq!(style.ink, INKS.last().unwrap().rgb);
    });
}

#[gpui_kit::test]
fn compose_chinese_and_extend_selection_by_touch(cx: &mut TestAppContext) {
    let (handle, view) = open_gallery(cx, 390., 470.);
    let position = cx
        .update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            let field = window.find("title").bounds();
            tap(window, cx, field.center());
            window.press("secondary-a", cx);
            let title = view.read(cx).title.clone();
            title.update(cx, |input, cx| {
                input.replace_and_mark_text_in_range(None, "su", Some(2..2), window, cx);
                input.replace_and_mark_text_in_range(None, "suzhou", Some(6..6), window, cx);
                assert_eq!(input.marked_text_range(window, cx), Some(0..6));
                input.replace_text_in_range(None, "苏州", window, cx);
                assert!(input.marked_text_range(window, cx).is_none());
            });
            window.render_frame(cx);
            assert_eq!(title.read(cx).value().as_ref(), "苏州");
            window.input(" 河边散步", cx);
            let position = title
                .read(cx)
                .range_to_bounds(&(0.."苏".len()))
                .unwrap()
                .center();
            finger(window, cx, TouchPhase::Started, position);
            position
        })
        .unwrap();

    // Let GPUI recognize a held finger, including the switch from keyboard input.
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(600));
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        finger(window, cx, TouchPhase::Ended, position);
        let field = window.find("title").bounds();
        let title = view.read(cx).title.clone();
        let selection = title.read(cx).touch_selection().expect("selection handles");
        assert!(selection.is_menu_open());
        let end = selection.end();
        let knob = point(end.left(), end.bottom() + px(6.));
        let right = point(field.right() - px(16.), knob.y);
        finger(window, cx, TouchPhase::Started, knob);
        finger(window, cx, TouchPhase::Moved, right);
        assert_eq!(title.read(cx).selected_text().to_string(), "苏州 河边散步");
        finger(window, cx, TouchPhase::Ended, right);
        assert!(title.read(cx).touch_selection().unwrap().is_menu_open());
    })
    .unwrap();
}

#[gpui_kit::test]
fn swipe_scrolls_only_the_preview(cx: &mut TestAppContext) {
    with_viewport(cx, 320., 400., |window, cx, view| {
        let control = window.find("bold").bounds();
        let scroll = view.read(cx).paper_scroll.clone();
        assert!(scroll.max_offset().y > px(0.), "long preview must scroll");
        finger(window, cx, TouchPhase::Started, point(px(150.), px(196.)));
        finger(window, cx, TouchPhase::Moved, point(px(150.), px(174.)));
        finger(window, cx, TouchPhase::Moved, point(px(150.), px(98.)));
        assert!(scroll.offset().y < px(0.));
        finger(window, cx, TouchPhase::Ended, point(px(150.), px(98.)));
        assert_eq!(window.find("bold").bounds(), control);
        assert_eq!(view.read(cx).style, TitleStyle::default());
    });
}

#[gpui_kit::test]
fn short_settings_scroll_without_moving_the_preview_or_footer(cx: &mut TestAppContext) {
    with_viewport(cx, 320., 568., |window, cx, _| {
        let trigger = window.find("settings").bounds();
        tap(window, cx, trigger.center());
        let title = window.find("draft-title").bounds();
        let apply = window.find("apply").bounds();
        assert!(
            title.top() >= trigger.bottom() + px(120.),
            "keep a preview above the form"
        );
        let start = point(px(120.), apply.top() - px(56.));
        finger(window, cx, TouchPhase::Started, start);
        finger(
            window,
            cx,
            TouchPhase::Moved,
            point(start.x, start.y - px(40.)),
        );
        let end = point(start.x, title.top());
        finger(window, cx, TouchPhase::Moved, end);
        finger(window, cx, TouchPhase::Ended, end);
        // A tap on the form margin stops fling momentum without activating a control.
        tap(window, cx, point(px(6.), start.y));
        assert_eq!(window.find("apply").bounds(), apply);
        assert!(window.find("draft-title").bounds().top() < title.top());
        let live = window.find("live").bounds();
        assert!(
            live.bottom() <= apply.top(),
            "the footer must not cover the switch"
        );
        tap(window, cx, live.center());
        assert_eq!(window.find("live").checked(), Some(false));
    });
}

#[gpui_kit::test]
fn segment_touch_targets_extend_above_and_below_the_visible_track(cx: &mut TestAppContext) {
    with_viewport(cx, 390., 844., |window, cx, _| {
        window.click("settings", cx);
        let right = window.find("align-right").bounds();
        assert_eq!(right.size.height, px(44.));
        tap(window, cx, point(right.center().x, right.top() + px(1.)));
        assert_eq!(window.find("align-right").checked(), Some(true));
        let left = window.find("align-left").bounds();
        tap(window, cx, point(left.center().x, left.bottom() - px(1.)));
        assert_eq!(window.find("align-left").checked(), Some(true));
    });
}
