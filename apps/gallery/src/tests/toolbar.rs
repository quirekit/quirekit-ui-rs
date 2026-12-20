use super::*;

#[gpui_kit::test]
fn toolbar_fits_the_smallest_desktop_layout(cx: &mut TestAppContext) {
    with_viewport(cx, 720., 520., |w, _, _| {
        let view = w.fully_visible_bounds();
        let mut right = px(0.);
        for id in [
            "file",
            "undo",
            "redo",
            "preset",
            "font",
            "size",
            "bold",
            "underline",
            "strike",
            "ink-open",
            "line-spacing",
        ] {
            let bounds = w.find(id).bounds();
            assert_eq!(bounds.intersect(&view), bounds, "{id}");
            assert_eq!(bounds.size.height, px(28.), "{id}");
            assert!(bounds.left() >= right, "{id} overlaps its neighbour");
            right = bounds.right();
        }
    });
}

#[gpui_kit::test]
fn undo_covers_lists_toggles_and_the_file_menu(cx: &mut TestAppContext) {
    with_gallery(cx, |w, cx, view| {
        assert_eq!(w.find("undo").disabled(), Some(true));
        assert_eq!(w.find("preset").value(), Some("标题"));
        w.click("preset", cx);
        w.click("副标题", cx);
        w.click("font", cx);
        w.click("宋体", cx);
        w.click("bold", cx);
        let style = view.read(cx).style;
        assert_eq!(
            (style.points, style.bold, style.font),
            (20, false, "Songti SC")
        );
        // 20 points without bold is no longer a preset.
        assert_eq!(w.find("preset").value(), Some(""));

        for _ in 0..3 {
            w.click("undo", cx);
        }
        assert_eq!(view.read(cx).style, TitleStyle::default());
        assert_eq!(w.find("undo").disabled(), Some(true));
        for _ in 0..3 {
            w.click("redo", cx);
        }
        assert_eq!(view.read(cx).style, style);
        w.click("undo", cx);
        w.click("strike", cx);
        assert_eq!(
            w.find("redo").disabled(),
            Some(true),
            "a new edit ends the redo chain"
        );
    });
}

#[gpui_kit::test]
fn file_menu_resets_and_switches_the_theme(cx: &mut TestAppContext) {
    let (handle, view) = open_gallery(cx, 900., 566.);
    let at = |cx: &mut TestAppContext, check: &dyn Fn(&mut Window, &mut App)| {
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            check(w, cx);
        })
        .unwrap();
    };
    let row = |index: usize| gpui_kit::ElementId::from(("item", index));
    at(cx, &|w, cx| {
        w.click("underline", cx);
        w.click("line-spacing", cx);
        w.click(row(2), cx);
    });
    at(cx, &|w, cx| {
        assert_eq!(view.read(cx).style.spacing, settings::Spacing::Loose);
        w.click("file", cx);
        w.click(row(4), cx);
    });
    at(cx, &|w, cx| {
        assert_eq!(view.read(cx).style, TitleStyle::default());
        w.click("undo", cx);
        assert!(view.read(cx).style.underline);
        w.click("file", cx);
        w.hover(row(2), cx);
        w.render_frame(cx);
        let dark = cx.theme().is_dark();
        w.within(("menu", 1usize))
            .click(row(usize::from(!dark)), cx);
    });
    at(cx, &|w, cx| {
        assert!(w.try_find(("menu", 0usize)).is_none());
        let label = if cx.theme().is_dark() {
            "切换到浅色"
        } else {
            "切换到深色"
        };
        assert_eq!(w.find("appearance").label(), Some(label));
    });
}
