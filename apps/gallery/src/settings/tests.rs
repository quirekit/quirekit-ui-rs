use crate::{
    TitleStyle,
    tests::{with_gallery, with_viewport},
};
use gpui_kit::{TestAppContext, TextAlign, px, test::TestWindowExt};

#[gpui_kit::test]
fn formatting_draft_cancels_or_commits_as_one_change(cx: &mut TestAppContext) {
    with_gallery(cx, |window, cx, view| {
        let old = view.read(cx).title.read(cx).value();
        for apply in [false, true] {
            window.click("settings", cx);
            assert_eq!(window.find("apply").disabled(), Some(true));
            window.click("draft-title", cx);
            window.press("secondary-a", cx);
            window.input("雨后的平江路", cx);
            window.click("align-center", cx);
            window.click("spacing-loose", cx);
            window.click("folio-number", cx);
            window.click("live", cx);
            assert_eq!(window.find("live").checked(), Some(false));
            assert_eq!(view.read(cx).title.read(cx).value(), old);
            assert_eq!(view.read(cx).style, TitleStyle::default());
            window.click(if apply { "apply" } else { "cancel" }, cx);
            assert_eq!(window.find("settings").focused(), Some(true));
            let doc = view.read(cx);
            if apply {
                assert_eq!(doc.title.read(cx).value().as_ref(), "雨后的平江路");
                assert_eq!(doc.style.align, TextAlign::Center);
                window.click("settings", cx);
                assert_eq!(window.find("folio-number").checked(), Some(false));
                assert_eq!(window.find("spacing-loose").checked(), Some(true));
            } else {
                assert_eq!(doc.title.read(cx).value(), old);
                assert_eq!(doc.style, TitleStyle::default());
            }
        }
    });
}

#[gpui_kit::test]
fn empty_draft_is_invalid_and_preview_can_be_paused(cx: &mut TestAppContext) {
    with_gallery(cx, |window, cx, view| {
        let original = view.read(cx).title.read(cx).value();
        window.click("settings", cx);
        assert_eq!(window.find("draft-title").bounds().size.height, px(28.));
        window.click("draft-title", cx);
        window.press("secondary-a", cx);
        window.press("backspace", cx);
        assert_eq!(window.find("apply").disabled(), Some(true));
        assert!(
            window
                .find("draft-title")
                .label()
                .unwrap()
                .contains("请输入文档标题")
        );
        window.input("初夏的苏州", cx);
        assert_eq!(view.read(cx).preview_values(cx).0.as_ref(), "初夏的苏州");
        window.click("live", cx);
        assert_eq!(view.read(cx).preview_values(cx).0, original);
        window.click("live", cx);
        assert_eq!(view.read(cx).preview_values(cx).0.as_ref(), "初夏的苏州");
        assert_eq!(view.read(cx).title.read(cx).value(), original);
        window.click("apply", cx);
        assert_eq!(view.read(cx).title.read(cx).value().as_ref(), "初夏的苏州");
    });
}

#[gpui_kit::test]
fn header_checkboxes_derive_and_resolve_mixed_state(cx: &mut TestAppContext) {
    with_gallery(cx, |window, cx, _| {
        window.click("settings", cx);
        window.click("folio-number", cx);
        assert_eq!(window.find("folio-all").indeterminate(), Some(true));
        for checked in [true, false] {
            window.click("folio-all", cx);
            for id in ["folio-all", "folio-section", "folio-number"] {
                assert_eq!(window.find(id).checked(), Some(checked), "{id}");
            }
            assert_ne!(window.find("folio-all").indeterminate(), Some(true));
        }
    });
}

#[gpui_kit::test]
fn keyboard_navigation_preserves_one_selection_and_escape_returns_focus(cx: &mut TestAppContext) {
    with_gallery(cx, |window, cx, view| {
        window.click("settings", cx);
        window.press("escape", cx);
        assert!(view.read(cx).draft.is_none());
        assert_eq!(window.find("settings").focused(), Some(true));
        window.press("enter", cx);
        window.click("draft-title", cx);
        window.press("tab", cx);
        // The clear button of the field comes first.
        window.press("tab", cx);
        assert_eq!(window.find("align-left").focused(), Some(true));
        window.press("right", cx);
        assert_eq!(window.find("align-center").focused(), Some(true));
        assert_eq!(window.find("align-center").checked(), Some(true));
        window.click("align-center", cx);
        assert_eq!(window.find("align-center").checked(), Some(true));
        window.press("tab", cx);
        assert_eq!(window.find("spacing-normal").focused(), Some(true));
        window.press("left", cx);
        assert_eq!(window.find("spacing-tight").checked(), Some(true));
        window.press("escape", cx);
        assert!(view.read(cx).draft.is_none());
        assert_eq!(window.find("settings").focused(), Some(true));
        assert_eq!(view.read(cx).style, TitleStyle::default());
    });
}

#[gpui_kit::test]
fn settings_touch_targets_fit_between_preview_and_actions(cx: &mut TestAppContext) {
    with_viewport(cx, 390., 844., |window, cx, _| {
        window.click("settings", cx);
        let visible = window.fully_visible_bounds();
        let targets = [
            "draft-title",
            "align-left",
            "align-center",
            "align-right",
            "spacing-tight",
            "spacing-normal",
            "spacing-loose",
            "folio-section",
            "folio-number",
            "folio-all",
            "live",
            "cancel",
            "apply",
        ];
        let bounds = targets.map(|id| window.find(id).bounds());
        for (index, rect) in bounds.iter().enumerate() {
            let id = targets[index];
            assert!(
                rect.size.width >= px(44.) && rect.size.height >= px(44.),
                "{id}: {rect:?}"
            );
            assert_eq!(rect.intersect(&visible), *rect, "{id}");
            assert!(
                bounds[..index].iter().all(|other| !rect.intersects(other)),
                "{id}"
            );
        }
    });
}

#[gpui_kit::test]
fn escape_works_when_focus_moves_to_the_header(cx: &mut TestAppContext) {
    with_gallery(cx, |window, cx, view| {
        window.click("settings", cx);
        window.click("align-right", cx);
        window.click("draft-title", cx);
        window.press("shift-tab", cx);
        assert_eq!(window.find("appearance").focused(), Some(true));
        window.press("enter", cx);
        window.press("escape", cx);
        assert!(view.read(cx).draft.is_none());
        assert_eq!(view.read(cx).style, TitleStyle::default());
        assert_eq!(window.find("settings").focused(), Some(true));
    });
}

#[gpui_kit::test]
fn applying_a_draft_waits_for_the_input_method_to_commit(cx: &mut TestAppContext) {
    use gpui_kit::EntityInputHandler;
    with_gallery(cx, |window, cx, view| {
        window.click("settings", cx);
        window.click("align-right", cx);
        window.click("draft-title", cx);
        window.press("secondary-a", cx);
        let title = view.read(cx).draft.as_ref().unwrap().title.clone();
        title.update(cx, |state, cx| {
            state.replace_and_mark_text_in_range(None, "ping", Some(4..4), window, cx);
        });
        window.render_frame(cx);
        assert!(title.read(cx).is_composing());
        assert_eq!(window.find("apply").disabled(), Some(true));
        window.press("escape", cx);
        assert!(view.read(cx).draft.is_some());
        assert!(!title.read(cx).is_composing());
        window.press("secondary-a", cx);
        title.update(cx, |state, cx| {
            state.replace_and_mark_text_in_range(None, "pingjiang", Some(9..9), window, cx);
            state.replace_text_in_range(None, "平江", window, cx);
        });
        window.render_frame(cx);
        window.click("apply", cx);
        assert_eq!(view.read(cx).title.read(cx).value().as_ref(), "平江");
    });
}
