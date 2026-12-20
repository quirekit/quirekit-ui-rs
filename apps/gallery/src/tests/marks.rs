use super::*;

#[gpui_kit::test]
fn the_icon_catalog_searches_every_group_and_copies_the_rust_name(cx: &mut TestAppContext) {
    let (window, _) = open_gallery(cx, 1060., 900.);
    cx.update_window(window.into(), |_, w, cx| {
        w.render_frame(cx);
        w.click("docs", cx);
        open_page(w, "Icon", cx);
        w.click("icon-query", cx);
    })
    .unwrap();
    // The catalog opens on another group, so this also proves search ignores the group.
    cx.simulate_input(window.into(), "lineSpacing");
    cx.update_window(window.into(), |_, w, cx| {
        w.render_frame(cx);
        w.click(("icon", 0usize), cx);
        let copied = cx.read_from_clipboard().unwrap().text().unwrap();
        assert_eq!(copied, "IconName::LineSpacing");
        assert!(w.try_find(("icon", 1usize)).is_none());
        w.click("demo-reset", cx);
        assert!(w.try_find(("icon", 1usize)).is_some());
    })
    .unwrap();
}
