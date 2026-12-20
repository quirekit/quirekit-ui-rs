use super::kit::visit;
use super::*;
use gpui_kit::{ElementId, WindowHandle};

fn trigger(field: &'static str) -> ElementId {
    (ElementId::from(field), "trigger").into()
}

fn shows(w: &mut Window, field: &'static str, words: &str) {
    assert_eq!(w.find(trigger(field)).label(), Some(words));
}

/// Press keys one after another, then look at the result.
fn press(
    cx: &mut TestAppContext,
    handle: WindowHandle<Root>,
    keys: &str,
    check: impl FnOnce(&mut Window),
) {
    for key in keys.split_whitespace() {
        cx.simulate_keystrokes(handle.into(), key);
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| w.render_frame(cx))
            .unwrap();
    }
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        check(w);
    })
    .unwrap();
}

#[gpui_kit::test]
fn a_cascader_opens_on_its_value_and_walks_by_key(cx: &mut TestAppContext) {
    let field = "demo-cascader";
    let handle = visit(
        cx,
        "Cascader",
        &[
            &|w, cx| {
                shows(w, field, "地区，江苏 / 苏州 / 姑苏区");
                w.click(trigger(field), cx);
            },
            &|w, _| {
                assert!(w.try_find("gusu").is_some(), "the levels of the value");
                let level = |w: &mut Window, at: usize| w.find(("level", at)).bounds();
                let panel = w.find("list").bounds();
                let levels = [0usize, 1, 2].map(|at| level(w, at));
                assert!(panel.left() <= w.find(trigger(field)).bounds().left());
                assert_eq!(
                    panel.top() - w.find(trigger(field)).bounds().bottom(),
                    px(6.)
                );
                assert_eq!(levels[0].size, size(px(192.), px(260.)));
                assert_eq!(panel.right(), levels[2].right(), "no wider than its levels");
                for pair in levels.windows(2) {
                    assert_eq!(pair[0].right(), pair[1].left());
                    assert_eq!(pair[0].top(), pair[1].top());
                    assert_eq!(pair[0].size, pair[1].size);
                }
            },
        ],
    );
    // From the search box into the last level, up to the first and down another way.
    press(cx, handle, "down left left down right", |w| {
        assert!(w.try_find("hangzhou").is_some());
        assert!(w.try_find("gusu").is_none());
    });
    press(cx, handle, "right down enter", |w| {
        shows(w, field, "地区，浙江 / 杭州 / 余杭区");
        assert!(w.try_find("list").is_none());
        assert_eq!(w.find(trigger(field)).focused(), Some(true));
    });
}

#[gpui_kit::test]
fn a_cascader_without_room_moves_to_the_left_as_one_panel(cx: &mut TestAppContext) {
    let field = "cascader-right";
    visit(
        cx,
        "Cascader",
        &[&|w, cx| w.click(trigger(field), cx), &|w, _| {
            let (panel, opener) = (w.find("list").bounds(), w.find(trigger(field)).bounds());
            assert!(panel.left() < opener.left());
            assert_eq!(panel.right(), w.viewport_size().width - px(8.));
            assert!(panel.top() >= opener.bottom(), "below the field");
            let last = w.find(("level", 2usize)).bounds();
            assert_eq!(last.right(), panel.right());
        }],
    );
}

#[gpui_kit::test]
fn a_cascader_starts_with_one_level_where_nothing_is_chosen(cx: &mut TestAppContext) {
    let field = "demo-cascader";
    visit(
        cx,
        "Cascader",
        &[
            &|w, cx| w.within(field).click("clear", cx),
            &|w, cx| w.click(trigger(field), cx),
            &|w, _| {
                assert_eq!(
                    w.find("list").bounds().size,
                    size(px(192.), w.find("list").bounds().size.height)
                );
                assert!(w.try_find(("level", 1usize)).is_none());
            },
            &|w, cx| w.press("escape", cx),
            &|w, _| {
                assert!(w.try_find("list").is_none());
                assert_eq!(w.find(trigger(field)).focused(), Some(true));
            },
            // The field closes what it opened.
            &|w, cx| w.click(trigger(field), cx),
            &|w, cx| w.click(trigger(field), cx),
            &|w, _| assert!(w.try_find("list").is_none()),
        ],
    );
}

#[gpui_kit::test]
fn a_cascader_on_a_phone_shows_one_level_and_goes_back(cx: &mut TestAppContext) {
    with_viewport(cx, 390., 844., |w, cx, _| {
        w.click("docs", cx);
        w.click("directory", cx);
        open_page(w, "Cascader", cx);
        w.click(trigger("demo-cascader"), cx);
        w.render_frame(cx);
        assert!(w.try_find("gusu").is_some());
        assert!(w.try_find("suzhou").is_none());
        let panel = w.find("list").bounds();
        assert!(panel.left() >= px(8.) && panel.right() <= px(382.));
        assert_eq!(panel.size.width, px(288.));
        assert_eq!(w.find("back").bounds().size.height, px(44.));
        assert_eq!(w.find("back").label(), Some("返回上一级：苏州"));
        w.click("back", cx);
        w.render_frame(cx);
        assert_eq!(w.find("levels").focused(), Some(true));
        assert!(w.try_find("suzhou").is_some() && w.try_find("gusu").is_none());
        w.click("back", cx);
        w.render_frame(cx);
        assert!(w.try_find("back").is_none());
        for step in ["zhejiang", "shaoxing", "yuecheng"] {
            w.click(step, cx);
            w.render_frame(cx);
        }
        shows(w, "demo-cascader", "地区，浙江 / 绍兴 / 越城区");
    });
}

#[gpui_kit::test]
fn a_cascader_takes_presses_in_every_level_and_a_search(cx: &mut TestAppContext) {
    let field = "demo-cascader";
    let handle = visit(
        cx,
        "Cascader",
        &[
            &|w, cx| w.within("demo-cascader").click("clear", cx),
            &|w, cx| {
                shows(w, field, "地区，请选择");
                w.click(trigger(field), cx);
            },
            &|w, cx| w.click("zhejiang", cx),
            &|w, cx| w.click("shaoxing", cx),
            &|w, cx| w.click("yuecheng", cx),
            &|w, cx| {
                shows(w, field, "地区，浙江 / 绍兴 / 越城区");
                w.click(trigger(field), cx);
            },
        ],
    );
    cx.run_until_parked();
    cx.simulate_input(handle.into(), "苏 昆");
    cx.run_until_parked();
    press(cx, handle, "enter", |w| {
        shows(w, field, "地区，江苏 / 苏州 / 昆山市");
    });
}

#[gpui_kit::test]
fn a_tree_select_chooses_one_by_key(cx: &mut TestAppContext) {
    let field = "demo-tree-select";
    let handle = visit(
        cx,
        "TreeSelect",
        &[&|w, cx| w.click(trigger(field), cx), &|w, _| {
            assert_eq!(
                w.find("bridge").selected(),
                Some(true),
                "its branch is open"
            );
        }],
    );
    press(cx, handle, "down up enter", |w| {
        shows(w, field, "位置，平江路的清晨");
        assert!(w.try_find("bridge").is_none());
    });
}

#[gpui_kit::test]
fn a_tree_select_checks_whole_branches(cx: &mut TestAppContext) {
    let field = "demo-tree-checks";
    visit(
        cx,
        "TreeSelect",
        &[
            &|w, cx| {
                shows(w, field, "文档，苏州两日行程、平江路的清晨");
                w.click(trigger(field), cx);
            },
            &|w, cx| w.click("travel", cx),
            &|w, cx| {
                shows(
                    w,
                    field,
                    "文档，苏州两日行程、平江路的清晨、园林预约、雨后的石桥",
                );
                w.click("photos", cx);
            },
            // It stays open for the next choice.
            &|w, cx| w.click("work", cx),
            &|w, cx| {
                shows(w, field, "文档，苏州两日行程、园林预约、会议记录");
                w.press("escape", cx);
            },
            &|w, _| assert!(w.try_find("work").is_none()),
        ],
    );
}

#[gpui_kit::test]
fn an_emoji_is_found_by_name_and_kept_as_recent(cx: &mut TestAppContext) {
    let handle = visit(
        cx,
        "EmojiPicker",
        &[&|w, cx| w.click("demo-emoji-open", cx), &|w, _| {
            assert!(w.try_find(("jump", 7usize)).is_some());
            assert!(w.try_find(("jump", 8usize)).is_none(), "nothing recent");
        }],
    );
    cx.run_until_parked();
    cx.simulate_input(handle.into(), "火箭");
    cx.run_until_parked();
    press(cx, handle, "enter", |w| {
        assert!(w.try_find("demo-signs").is_none());
    });
    cx.update_window(handle.into(), |_, w, cx| w.click("demo-emoji-open", cx))
        .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        assert_eq!(w.find(("jump", 1usize)).label(), Some("最近使用"));
    })
    .unwrap();
}

#[gpui_kit::test]
fn a_long_cascader_opens_with_its_path_in_the_middle(cx: &mut TestAppContext) {
    visit(
        cx,
        "Cascader",
        &[&|w, cx| w.click(trigger("cascader-long"), cx), &|w, _| {
            let list = w.find(("level", 0usize)).bounds();
            assert_eq!(w.find("2018").bounds().center().y, list.center().y);
            // The end of a list comes before the middle.
            let end = w.find("2018-12-month").bounds();
            assert_eq!(end.bottom(), list.bottom() - px(6.));
            let last = w.find("2018-10-buying");
            assert_eq!(last.selected(), Some(true));
            // The panel keeps its last level in sight.
            let list = w.find("list").bounds();
            assert!(last.bounds().right() <= list.right());
        }],
    );
}
