use super::*;

#[gpui_kit::test]
fn choice_marks_keep_their_size_when_state_changes(cx: &mut TestAppContext) {
    for (width, switch, thumb) in [(1060., 28., 12.), (390., 32., 14.)] {
        with_viewport(cx, width, 844., |window, cx, _| {
            window.click("settings", cx);
            let mark = |size: f32| gpui_kit::size(px(size), px(size));
            let bounds = |window: &mut Window, control: &'static str, part: &'static str| {
                window.within(control).find(part).bounds().size
            };
            assert_eq!(bounds(window, "spacing-normal", "indicator"), mark(16.));
            assert_eq!(bounds(window, "spacing-normal", "dot"), mark(10.));
            window.click("spacing-loose", cx);
            assert_eq!(bounds(window, "spacing-loose", "dot"), mark(10.));
            window.click("folio-number", cx);
            assert_eq!(bounds(window, "folio-number", "indicator"), mark(16.));
            // The bar grows into place, so it reaches its size after the transition.
            window.render_frame(cx);
            cx.background_executor()
                .advance_clock(std::time::Duration::from_millis(200));
            window.render_frame(cx);
            assert_eq!(bounds(window, "folio-all", "mixed"), size(px(10.), px(2.)));
            for _ in 0..2 {
                assert_eq!(
                    bounds(window, "live", "track"),
                    size(px(switch), px(thumb + 4.))
                );
                assert_eq!(bounds(window, "live", "thumb"), mark(thumb));
                window.click("live", cx);
            }
        });
    }
}

#[gpui_kit::test]
fn checkbox_sizes_follow_the_web_scale(cx: &mut TestAppContext) {
    with_viewport(cx, 1060., 900., |window, cx, _| {
        window.click("docs", cx);
        open_page(window, "Checkbox", cx);
        for (index, (side, row)) in [(12., 24.), (14., 26.), (16., 28.), (18., 32.), (20., 36.)]
            .into_iter()
            .enumerate()
        {
            let id = ("sized", index);
            let mark = window.within(id).find("indicator").bounds();
            assert_eq!(mark.size, size(px(side), px(side)));
            assert_eq!(window.find(id).bounds().size.height, px(row));
            assert_eq!(mark.center().y, window.find(id).bounds().center().y);
            window.click(id, cx);
            assert_eq!(window.find(id).checked(), Some(false));
            assert_eq!(window.within(id).find("indicator").bounds(), mark);
        }
    });
}

#[gpui_kit::test]
fn checkbox_validation_is_independent_of_selection_and_the_group(cx: &mut TestAppContext) {
    with_viewport(cx, 1060., 740., |window, cx, _| {
        window.click("docs", cx);
        open_page(window, "Checkbox", cx);
        let invalid = |window: &Window| {
            window
                .find("demo-agree")
                .label()
                .unwrap()
                .contains("请先同意")
        };
        assert!(invalid(window));
        let indicator = window.within("demo-agree").find("indicator").bounds().size;
        window.click("demo-agree", cx);
        assert!(!invalid(window));
        assert_eq!(window.find("demo-agree").checked(), Some(true));
        assert_eq!(
            window.within("demo-agree").find("indicator").bounds().size,
            indicator
        );
        window.press("space", cx);
        assert!(invalid(window));
        window.click("demo-header", cx);
        assert!(
            window
                .find("export-fields")
                .label()
                .unwrap()
                .contains("至少选择一项")
        );
        assert_eq!(window.find("demo-header").label().unwrap(), "页眉");
        window.click("demo-check", cx);
        assert_eq!(window.find("export-fields").label().unwrap(), "导出内容");
        assert!(invalid(window));
        assert_eq!(window.find("demo-watermark").disabled(), Some(true));
        window.click("demo-reset", cx);
        assert_eq!(window.find("demo-check").indeterminate(), Some(true));
    });
}

#[gpui_kit::test]
fn switch_reversals_preserve_the_disabled_preference(cx: &mut TestAppContext) {
    with_viewport(cx, 1060., 740., |window, cx, _| {
        window.click("docs", cx);
        open_page(window, "Switch", cx);
        window.click("demo-remind", cx);
        assert_eq!(window.find("demo-remind").checked(), Some(true));
        window.click("demo-switch", cx);
        assert_eq!(window.find("demo-remind").disabled(), Some(true));
        for expected in [true, false, true] {
            window.press("space", cx);
            assert_eq!(window.find("demo-switch").checked(), Some(expected));
            assert_eq!(
                window.find("demo-remind").disabled().unwrap_or(false),
                !expected
            );
            assert_eq!(window.find("demo-remind").checked(), Some(true));
        }
        window.click("demo-remind", cx);
        assert_eq!(window.find("demo-remind").checked(), Some(false));
        window.click("demo-remind", cx);
        window.click("demo-reset", cx);
        assert_eq!(window.find("demo-remind").checked(), Some(false));
    });
}
