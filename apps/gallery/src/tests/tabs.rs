use super::*;

#[gpui_kit::test]
fn tabs_move_focus_before_they_switch(cx: &mut TestAppContext) {
    with_viewport(cx, 1060., 1000., |w, cx, _| {
        w.click("docs", cx);
        open_page(w, "Tabs", cx);
        w.click("demo-comments", cx);
        assert_eq!(w.find("demo-comments").selected(), Some(true));
        w.press("right", cx);
        assert_eq!(w.find("demo-history").focused(), Some(true));
        assert_eq!(w.find("demo-comments").selected(), Some(true));
        w.press("enter", cx);
        assert_eq!(w.find("demo-history").selected(), Some(true));
        w.click("set-general", cx);
        w.press("down", cx);
        w.press("space", cx);
        assert_eq!(w.find("set-editing").selected(), Some(true));
        w.click("scope-team", cx);
        assert_eq!(w.find("scope-recent").selected(), Some(true));
        assert_eq!(w.find("scope-team").disabled(), Some(true));
    });
}
