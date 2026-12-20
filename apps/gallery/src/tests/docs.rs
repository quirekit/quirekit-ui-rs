use super::*;

#[gpui_kit::test]
fn guide_examples_leave_the_edited_title_and_formatting_alone(cx: &mut TestAppContext) {
    with_gallery(cx, |window, cx, view| {
        window.click("title", cx);
        window.press("secondary-a", cx);
        window.input("排版示例里的标题", cx);
        window.click("underline", cx);
        let style = view.read(cx).style;
        window.click("docs", cx);
        window.click("demo-input", cx);
        window.press("secondary-a", cx);
        window.input("试用输入框", cx);
        open_page(window, "Checkbox", cx);
        window.click("demo-check", cx);
        window.click("back-gallery", cx);
        assert_eq!(
            view.read(cx).title.read(cx).value().as_ref(),
            "排版示例里的标题"
        );
        assert_eq!(view.read(cx).style, style);
        assert_eq!(window.find("docs").focused(), Some(true));
    });
}

#[gpui_kit::test]
fn guide_search_opens_a_component_by_chinese_or_english_name(cx: &mut TestAppContext) {
    let (window, _) = open_gallery(cx, 760., 520.);
    cx.update_window(window.into(), |_, w, cx| {
        w.render_frame(cx);
        w.click("docs", cx);
    })
    .unwrap();
    // Deliver the input events across real window updates so the window-bound
    // search subscription can move focus when the user presses Enter.
    for (term, id) in [("分段", "demo-segment-0"), ("rAdIo", "demo-radio-0")] {
        cx.simulate_keystrokes(window.into(), "secondary-k");
        cx.simulate_input(window.into(), term);
        cx.simulate_keystrokes(window.into(), "enter");
        cx.update_window(window.into(), |_, w, cx| {
            w.render_frame(cx);
            w.click(id, cx);
            assert_eq!(w.find(id).checked(), Some(true));
        })
        .unwrap();
    }
}

#[gpui_kit::test]
fn each_page_has_its_own_live_example_and_copyable_rust(cx: &mut TestAppContext) {
    with_viewport(cx, 1060., 1120., |window, cx, _| {
        window.click("docs", cx);
        let pages = [
            ("Button", "demo-button", "ui.button("),
            ("ToolButton", "zoom-in", "tool_button("),
            ("ToggleButton", "demo-bold", "toggle_button("),
            ("Input", "demo-input", "ui.input("),
            ("Field", "demo-field", ".field("),
            ("Checkbox", "demo-check", "ui.checkbox("),
            ("Switch", "demo-switch", "ui.switch("),
            ("RadioGroup", "demo-radio-0", "ui.radio_group("),
            ("Segmented", "demo-segment-0", "ui.segmented("),
            ("Select", "demo-font", "ui.select("),
            ("Tabs", "demo-comments", "ui.tabs("),
            ("Tooltip", "demo-tip", "Tooltip::new("),
            ("Popover", "demo-page", "ui.popover("),
            ("Menu", "demo-menu-button", "ui.menu("),
            ("Dialog", "demo-dialog-open", "ui.dialog("),
            ("Stepper", "more", "stepper("),
            ("IconChoices", "demo-alignment", "icon_choices("),
            ("Swatches", "demo-ink", "swatches("),
            ("Icon", "icon-query", "Icon::new("),
            ("FileIcon", "demo-file", "FileIcon::named("),
            ("Spinner", "demo-refresh", "Spinner::new("),
            ("Logo", "demo-logo", "Logo::mark("),
        ];
        for (name, control, rust) in pages {
            open_page(window, name, cx);
            assert_eq!(window.find(name).checked(), Some(true), "{name}");
            let bounds = match name {
                "IconChoices" | "Swatches" => window.within(control).find(0usize).bounds(),
                "Logo" => window.find(("logo", 40usize)).bounds(),
                "Stepper" => window.within("demo-stepper").find(control).bounds(),
                _ => window.find(control).bounds(),
            };
            assert_eq!(
                bounds.intersect(&window.fully_visible_bounds()),
                bounds,
                "{name}"
            );
            assert!(window.try_find("copy-code").is_none());
            window.click("demo-code", cx);
            window.click("copy-code", cx);
            let copied = cx
                .read_from_clipboard()
                .and_then(|item| item.text())
                .unwrap();
            assert!(copied.contains(rust), "{name}");
            window.click("demo-reset", cx);
        }
    });
}

#[gpui_kit::test]
fn changing_an_example_preserves_other_pages_and_reset_only_affects_the_current_one(
    cx: &mut TestAppContext,
) {
    with_viewport(cx, 1060., 740., |window, cx, _| {
        window.click("docs", cx);
        open_page(window, "Checkbox", cx);
        assert_eq!(window.find("demo-check").indeterminate(), Some(true));
        window.click("demo-check", cx);
        assert_eq!(window.find("demo-footer").checked(), Some(true));
        open_page(window, "Switch", cx);
        window.click("demo-switch", cx);
        assert_eq!(window.find("demo-remind").disabled(), Some(true));
        window.click("demo-reset", cx);
        assert_eq!(window.find("demo-switch").checked(), Some(true));
        open_page(window, "Checkbox", cx);
        assert_eq!(window.find("demo-check").checked(), Some(true));
        window.click("demo-reset", cx);
        assert_eq!(window.find("demo-check").indeterminate(), Some(true));
        open_page(window, "Field", cx);
        window.click("demo-field", cx);
        window.press("secondary-a", cx);
        window.press("backspace", cx);
        assert!(
            window
                .find("demo-field")
                .label()
                .unwrap()
                .contains("请输入文档标题")
        );
        window.click("demo-reset", cx);
        assert!(
            window
                .find("demo-field")
                .label()
                .unwrap()
                .contains("显示在正文上方")
        );
    });
}

#[gpui_kit::test]
fn narrow_guide_keeps_the_directory_and_return_actions_accessible(cx: &mut TestAppContext) {
    with_viewport(cx, 320., 568., |window, cx, _| {
        let visible = window.fully_visible_bounds();
        let entry = window.find("docs").bounds();
        assert_eq!(visible.intersect(&entry), entry);
        window.click("docs", cx);
        for id in [
            "directory",
            "demo-input",
            "demo-reset",
            "demo-code",
            "back-gallery",
        ] {
            let bounds = window.find(id).bounds();
            assert_eq!(visible.intersect(&bounds), bounds, "{id}");
            assert!(
                bounds.size.height >= px(44.) && bounds.size.width >= px(44.),
                "{id}"
            );
        }
        window.click("directory", cx);
        open_page(window, "Button", cx);
        assert!(window.try_find("docs-search").is_none());
        window.click("demo-button", cx);
        window.click("back-gallery", cx);
        assert!(window.try_find("title").is_some());
    });
}

#[gpui_kit::test]
fn the_last_component_is_reachable_in_the_default_mac_window(cx: &mut TestAppContext) {
    with_viewport(cx, 900., 566., |window, cx, _| {
        window.click("docs", cx);
        window.scroll(
            "guide-list",
            gpui_kit::ScrollDelta::Pixels(gpui_kit::point(px(0.), px(-9000.))),
            cx,
        );
        let last = window.find("Logo").bounds();
        assert!(
            last.bottom() <= window.fully_visible_bounds().bottom(),
            "{last:?}"
        );
        open_page(window, "Swatches", cx);
        window.within("demo-ink").click(3usize, cx);
        assert_eq!(window.within("demo-ink").find(3usize).checked(), Some(true));
    });
}

#[gpui_kit::test]
fn segmented_sizes_to_labels_in_both_docs_and_settings(cx: &mut TestAppContext) {
    with_viewport(cx, 1060., 740., |window, cx, _| {
        window.click("docs", cx);
        open_page(window, "Segmented", cx);
        let segments = ["demo-segment-0", "demo-segment-1", "demo-segment-2"]
            .map(|id| window.find(id).bounds());
        let face = segments[0].size;
        assert!(segments.iter().all(|s| s.size == face), "{segments:?}");
        assert_eq!(face.height, px(24.));
        assert!(
            face.width <= px(64.) && face.width >= px(36.),
            "{segments:?}"
        );
        window.click("demo-segment-2", cx);
        assert_eq!(window.find("demo-segment-2").bounds(), segments[2]);
        window.click("back-gallery", cx);
        window.click("settings", cx);
        for id in ["align-left", "align-center", "align-right"] {
            assert_eq!(window.find(id).bounds().size, face, "{id}");
        }
    });
}

#[gpui_kit::test]
fn the_search_shortcut_follows_the_system(cx: &mut TestAppContext) {
    use gpui_kit::{OperatingSystem, PlatformInfo};

    for (os, key, other) in [
        (OperatingSystem::Mac, "cmd-k", "ctrl-k"),
        (OperatingSystem::Windows, "ctrl-k", "super-k"),
        (OperatingSystem::Linux, "ctrl-k", "super-k"),
    ] {
        let info = cx.read(|cx| cx.platform_info());
        cx.set_platform_info(PlatformInfo { os, ..info });
        let (window, _) = open_gallery(cx, 1060., 700.);
        cx.update_window(window.into(), |_, w, cx| {
            w.render_frame(cx);
            w.click("docs", cx);
            w.press(other, cx);
            assert_ne!(w.find("docs-search").focused(), Some(true), "{other}");
            w.press(key, cx);
            assert_eq!(w.find("docs-search").focused(), Some(true), "{key}");
            w.remove_window();
        })
        .unwrap();
    }
}
