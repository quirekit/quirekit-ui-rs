mod choices;
mod cursors;
mod dates;
mod docs;
mod editor;
mod embed;
mod kit;
mod long;
mod marks;
mod nested;
mod overlays;
mod perf;
mod pointer;
mod reference;
mod scroll;
mod tabs;
mod tasks;
mod toolbar;
mod touch;
mod viewing;

use super::*;
pub(crate) use crate::testing::{open_gallery, open_page, with_gallery, with_viewport};
use gpui_kit::{
    App, Focusable, TestAppContext, base::Root, component::ActiveTheme, size, test::TestWindowExt,
};

#[gpui_kit::test]
fn choices_and_toggles_keep_independent_state(cx: &mut TestAppContext) {
    with_gallery(cx, |window, cx, view| {
        assert_eq!(window.find("reset").disabled(), Some(true));
        window.click("bold", cx);
        window.click("underline", cx);
        window.within("alignment").click(1usize, cx);
        window.click("ink-open", cx);
        window.within("ink").click(2usize, cx);
        assert!(window.try_find("popover-panel").is_none());
        let style = view.read(cx).style;
        assert!(!style.bold && style.underline);
        assert_eq!(style.align, TextAlign::Center);
        assert_eq!(style.ink, INKS[2].rgb);
        assert_eq!(window.find("bold").checked(), Some(false));
        assert_eq!(window.find("underline").checked(), Some(true));
        assert_eq!(
            window.within("alignment").find(0usize).checked(),
            Some(false)
        );
        assert_eq!(
            window.within("alignment").find(1usize).checked(),
            Some(true)
        );
        window.click("ink-open", cx);
        assert_eq!(window.within("ink").find(2usize).checked(), Some(true));
        window.click("ink-open", cx);
        window.click("reset", cx);
        assert_eq!(view.read(cx).style, TitleStyle::default());
        assert_eq!(window.find("reset").disabled(), Some(true));
    });
}

#[gpui_kit::test]
fn stepper_stops_at_both_ends(cx: &mut TestAppContext) {
    with_viewport(cx, 390., 844., |window, cx, view| {
        for (action, bound) in [("more", MAX_SIZE), ("less", MIN_SIZE)] {
            for _ in 0..=MAX_SIZE - MIN_SIZE {
                window.within("size").click(action, cx);
            }
            assert_eq!(view.read(cx).style.points, bound);
            assert_eq!(window.within("size").find(action).disabled(), Some(true));
        }
    });
}

#[gpui_kit::test]
fn replacing_text_survives_style_reset_and_theme_change(cx: &mut TestAppContext) {
    with_gallery(cx, |window, cx, view| {
        window.click("title", cx);
        window.press("secondary-a", cx);
        window.input("初雪 · QuireKit", cx);
        window.click("underline", cx);
        let dark = cx.theme().is_dark();
        window.click("appearance", cx);
        assert_ne!(cx.theme().is_dark(), dark);
        assert!(view.read(cx).style.underline);
        window.click("reset", cx);
        assert_eq!(
            view.read(cx).title.read(cx).value().as_ref(),
            "初雪 · QuireKit"
        );
    });
}

#[gpui_kit::test]
fn keyboard_activation_moves_between_tools(cx: &mut TestAppContext) {
    with_gallery(cx, |window, cx, view| {
        window.focus_next(cx);
        window.render_frame(cx);
        for _ in 0..12 {
            if window.find("bold").focused() == Some(true) {
                break;
            }
            window.press("tab", cx);
        }
        assert_eq!(window.find("bold").focused(), Some(true));
        window.press("space", cx);
        assert!(!view.read(cx).style.bold);
        window.press("tab", cx);
        assert_eq!(window.find("underline").focused(), Some(true));
        window.press("enter", cx);
        assert!(view.read(cx).style.underline);
    });
}

#[gpui_kit::test]
fn input_focus_stays_on_the_edge_in_both_themes(cx: &mut TestAppContext) {
    with_gallery(cx, |window, cx, view| {
        for _ in 0..2 {
            assert!(!cx.theme().focus_ring);
            assert_eq!(
                cx.theme().caret,
                gpui_kit::Hsla::from(Colors::current(cx).accent)
            );
            let bounds = window.find("title").bounds();
            window.click("title", cx);
            assert!(view.read(cx).title.focus_handle(cx).is_focused(window));
            assert_eq!(window.find("title").bounds(), bounds);
            assert_eq!(
                cx.theme().ring,
                gpui_kit::Hsla::from(Colors::current(cx).accent)
            );
            window.click("appearance", cx);
        }
    });
}
