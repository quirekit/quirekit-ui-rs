use super::*;

#[gpui_kit::test]
fn every_entry_has_examples_api_and_interaction_help(cx: &mut TestAppContext) {
    with_viewport(cx, 1100., 1240., |w, cx, _| {
        w.click("docs", cx);
        for name in [
            "Input",
            "Field",
            "Checkbox",
            "Switch",
            "RadioGroup",
            "Segmented",
            "Select",
            "Tabs",
            "Tooltip",
            "Popover",
            "Menu",
            "Dialog",
            "Button",
            "ToolButton",
            "ToggleButton",
            "Stepper",
            "IconChoices",
            "Swatches",
            "Icon",
            "FileIcon",
            "Spinner",
            "Logo",
        ] {
            open_page(w, name, cx);
            for slot in [1usize, 2] {
                w.click(("code", slot), cx);
                w.click(("copy", slot), cx);
                let snippet = cx.read_from_clipboard().unwrap().text().unwrap();
                assert!(snippet.len() > 40, "{name} {slot}");
                w.click(("code", slot), cx);
                w.click(("reset", slot), cx);
            }
            w.click("tab-api", cx);
            assert!(w.try_find("signature").is_some(), "{name}");
            w.click("tab-interaction", cx);
            assert!(w.try_find("pointer-guide").is_some(), "{name}");
            w.click("tab-examples", cx);
            assert!(w.try_find("demo-code").is_some(), "{name}");
        }
    });
}

#[gpui_kit::test]
fn reading_below_the_fold_keeps_the_desktop_navigation_in_reach(cx: &mut TestAppContext) {
    with_viewport(cx, 900., 566., |w, cx, _| {
        w.click("docs", cx);
        let tabs = w.find("tab-api").bounds();
        let first = w.find("demo-input").bounds();
        w.scroll(
            "guide-page",
            gpui_kit::ScrollDelta::Pixels(gpui_kit::point(px(0.), px(-520.))),
            cx,
        );
        assert!(w.find("demo-input").bounds().top() < first.top());
        assert_eq!(w.find("tab-api").bounds(), tabs);
        w.click("tab-api", cx);
        assert!(w.find("signature").bounds().top() >= tabs.bottom());
        w.click("tab-interaction", cx);
        assert_eq!(w.find("demo-input").bounds().size.height, px(28.));
        w.click("preview-touch", cx);
        assert_eq!(w.find("demo-input").bounds().size.height, px(44.));
        w.click("tab-examples", cx);
        assert_eq!(w.find("demo-input").bounds(), first);
    });
}

#[gpui_kit::test]
fn resets_and_code_buttons_are_local_to_each_story(cx: &mut TestAppContext) {
    with_viewport(cx, 1100., 1120., |w, cx, _| {
        w.click("docs", cx);
        open_page(w, "Button", cx);
        w.click("save-copy", cx);
        w.click("submit-job", cx);
        assert_eq!(w.find("save-copy").disabled(), Some(true));
        assert_ne!(w.find("finish-job").disabled(), Some(true));
        w.click(("reset", 1usize), cx);
        assert_ne!(w.find("save-copy").disabled(), Some(true));
        assert_ne!(w.find("finish-job").disabled(), Some(true));
        w.click(("reset", 2usize), cx);
        assert_eq!(w.find("finish-job").disabled(), Some(true));
        w.click("demo-code", cx);
        w.click(("code", 1usize), cx);
        assert!(w.try_find("copy-code").is_some());
        w.click(("copy", 1usize), cx);
        assert!(
            cx.read_from_clipboard()
                .unwrap()
                .text()
                .unwrap()
                .contains(".w_full()")
        );
        w.click("demo-code", cx);
        assert!(w.try_find("copy-code").is_none());
        assert!(w.try_find(("copy", 1usize)).is_some());
    });
}

#[gpui_kit::test]
fn secondary_examples_update_values_and_respect_disabled_items(cx: &mut TestAppContext) {
    with_viewport(cx, 1060., 1100., |w, cx, _| {
        w.click("docs", cx);
        open_page(w, "Switch", cx);
        w.click("sync-touch", cx);
        assert_eq!(w.find("sync-desktop").checked(), Some(true));
        w.click("sync-desktop", cx);
        assert_eq!(w.find("sync-touch").checked(), Some(false));
        assert_eq!(w.find("archive-copy").disabled(), Some(true));
        w.click("protect", cx);
        w.click("archive-copy", cx);
        w.click("protect", cx);
        assert_eq!(w.find("archive-copy").checked(), Some(true));
        assert_eq!(w.find("archive-copy").disabled(), Some(true));

        open_page(w, "Segmented", cx);
        w.click("monthly", cx);
        w.click("reading", cx);
        w.press("right", cx);
        assert_eq!(w.find("editing").checked(), Some(true));
        assert_eq!(w.find("review").disabled(), Some(true));
        assert_eq!(w.find("monthly").checked(), Some(true));
        w.click(("reset", 2usize), cx);
        assert_eq!(w.find("reading").checked(), Some(true));
        assert_eq!(w.find("monthly").checked(), Some(true));
    });
}

#[gpui_kit::test]
fn input_examples_support_clear_and_switching_to_read_only(cx: &mut TestAppContext) {
    with_viewport(cx, 1060., 1100., |w, cx, _| {
        w.click("docs", cx);
        w.click("fill-search", cx);
        assert_eq!(w.find("search-title").value(), Some("石桥"));
        w.within("search-title").click("clear", cx);
        assert_eq!(w.find("search-title").focused(), Some(true));
        assert_eq!(w.find("search-title").value(), Some(""));
        w.click("edit-name", cx);
        w.press("secondary-a", cx);
        w.input("文集", cx);
        w.click("readonly", cx);
        w.click("edit-name", cx);
        w.press("secondary-a", cx);
        w.input("改名", cx);
        assert_eq!(w.find("edit-name").value(), Some("文集"));
        w.click(("reset", 2usize), cx);
        assert_eq!(w.find("edit-name").value(), Some("苏州游记"));
    });
}
