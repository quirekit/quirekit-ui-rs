use super::kit::visit;
use super::*;
use gpui_kit::point;

#[gpui_kit::test]
fn a_diff_closes_hunks_and_shows_its_source(cx: &mut TestAppContext) {
    let hunk = |w: &mut Window| w.within("demo-diff").find(("hunk", 2usize)).expanded();
    visit(
        cx,
        "DiffViewer",
        &[
            &|w, cx| {
                assert_eq!(hunk(w), Some(true));
                w.within("demo-diff").click(("hunk", 2usize), cx);
            },
            &|w, cx| {
                assert_eq!(hunk(w), Some(false));
                w.within("demo-diff").click("source", cx);
            },
            &|w, cx| {
                let diff = w.within("demo-diff");
                assert!(diff.try_find(("hunk", 2usize)).is_none());
                w.within("demo-diff").click("copy", cx);
            },
            &|w, cx| {
                let copied = cx.read_from_clipboard().unwrap().text().unwrap();
                assert!(copied.starts_with("--- a/"));
                let label = w
                    .within("demo-diff")
                    .find("copy")
                    .label()
                    .map(str::to_owned);
                assert_eq!(label.as_deref(), Some("已复制"));
            },
        ],
    );
}

#[gpui_kit::test]
fn a_long_change_shows_the_rest_on_request(cx: &mut TestAppContext) {
    visit(
        cx,
        "DiffViewer",
        &[
            &|w, cx| {
                let diff = w.within("diff-long");
                let label = diff.find(("before", 0usize)).label().map(str::to_owned);
                assert_eq!(label.as_deref(), Some("展开前面 12 行"));
                assert!(diff.try_find(("after", 0usize)).is_some());
                w.within("diff-long").click(("before", 0usize), cx);
            },
            &|w, _| {
                let diff = w.within("diff-long");
                assert!(diff.try_find(("before", 0usize)).is_none());
                assert!(diff.try_find(("after", 0usize)).is_none());
            },
        ],
    );
}

#[gpui_kit::test]
fn a_preview_turns_pages_by_key_and_closes(cx: &mut TestAppContext) {
    let current =
        |w: &mut Window| (0..3usize).find(|&at| w.find(("thumbnail", at)).selected() == Some(true));
    visit(
        cx,
        "ImagePreview",
        &[
            &|w, cx| w.click(("demo-image", 1usize), cx),
            &|w, cx| {
                assert_eq!(current(w), Some(1));
                w.press("right", cx);
            },
            &|w, cx| {
                assert_eq!(current(w), Some(2));
                w.press("right", cx);
            },
            &|w, cx| {
                assert_eq!(current(w), Some(2), "it ends there");
                w.click("previous", cx);
            },
            &|w, cx| {
                assert_eq!(current(w), Some(1));
                w.press("escape", cx);
            },
            &|w, _| assert!(w.try_find("demo-preview").is_none()),
        ],
    );
}

#[gpui_kit::test]
fn a_preview_says_what_it_cannot_show_and_goes_on_by_key(cx: &mut TestAppContext) {
    let name = |w: &mut Window, id: &'static str| w.find(id).label().map(str::to_owned);
    visit(
        cx,
        "ImagePreview",
        &[
            &|w, cx| w.click("demo-states", cx),
            &|w, cx| {
                assert!(w.try_find("turn-left").is_some() && w.try_find("download").is_some());
                assert!(w.try_find("failed").is_none());
                // The button that leads on cannot lead further, and keeps the keyboard.
                w.click("next", cx);
            },
            &|w, cx| {
                assert_eq!(name(w, "failed").as_deref(), Some("图片加载失败"));
                w.click("again", cx);
            },
            &|w, cx| {
                assert!(
                    w.try_find("failed").is_some(),
                    "it is still missing, and still open"
                );
                w.press("left", cx);
            },
            &|w, cx| {
                assert!(w.try_find("failed").is_none());
                w.click(("thumbnail", 0usize), cx);
                w.press("end", cx);
            },
            &|w, cx| {
                assert!(
                    w.try_find("failed").is_some(),
                    "the row led to the last one"
                );
                w.press("escape", cx);
            },
            &|w, _| assert!(w.try_find("demo-states-preview").is_none()),
        ],
    );
}

#[gpui_kit::test]
fn a_floating_panel_moves_and_stays_inside(cx: &mut TestAppContext) {
    let handle = visit(cx, "FloatingPanel", &[&|_, _| ()]);
    let place = |cx: &mut TestAppContext| {
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            w.find("demo-float").bounds()
        })
        .unwrap()
    };
    let start = place(cx);
    let grip = start.origin + point(px(40.), px(16.));
    let drag = |by: gpui_kit::Point<gpui_kit::Pixels>, cx: &mut TestAppContext| {
        cx.update_window(handle.into(), |_, w, cx| {
            w.drag(grip, grip + by, cx);
        })
        .unwrap();
        place(cx)
    };
    let moved = drag(point(px(-100.), px(40.)), cx);
    assert_eq!(moved.origin, start.origin + point(px(-100.), px(40.)));
    cx.update_window(handle.into(), |_, w, cx| w.click("floating-close", cx))
        .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        assert!(w.try_find("demo-float").is_none());
    })
    .unwrap();
}

#[gpui_kit::test]
fn results_are_drawn_in_view_and_follow_the_current_one(cx: &mut TestAppContext) {
    visit(
        cx,
        "ResultList",
        &[
            &|w, cx| {
                let list = w.within("demo-results");
                assert_eq!(list.find(("result", 2usize)).selected(), Some(true));
                assert!(list.try_find(("result", 400usize)).is_none(), "not in view");
                w.within("demo-results").click(("result", 1usize), cx);
            },
            &|w, cx| {
                let list = w.within("demo-results");
                assert_eq!(list.find(("result", 1usize)).selected(), Some(true));
                w.click("results-previous", cx);
            },
            &|w, cx| w.click("results-previous", cx),
            &|w, _| {
                let list = w.within("demo-results");
                let last = list.find(("result", 9_999usize));
                assert_eq!(last.selected(), Some(true), "the list scrolled to it");
                assert_eq!(last.bounds().size.height, px(28.));
            },
        ],
    );
}
