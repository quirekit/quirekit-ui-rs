//! Examples inside another document, and pages that an address opens.
use super::*;
use crate::{Embed, use_dark};
use gpui_kit::{Global, Pixels, ScrollDelta, component::ActiveTheme, point};

#[derive(Default)]
struct Passed(Pixels);

impl Global for Passed {}

fn embed(cx: &mut TestAppContext, component: &str) -> gpui_kit::AnyWindowHandle {
    let (window, gallery) = open_gallery(cx, 800., 420.);
    cx.update(|cx| cx.set_global(Passed::default()));
    cx.update_window(window.into(), |_, w, cx| {
        gallery.update(cx, |gallery, cx| {
            gallery.embedded = true;
            gallery.open_guide(w, cx);
            let scroll = |by, cx: &mut App| cx.global_mut::<Passed>().0 += by;
            let guide = gallery.guide.clone().unwrap();
            guide.update(cx, |guide, cx| {
                guide.begin(Some(component), Some(Embed { scroll }), cx);
            });
        });
        w.render_frame(cx);
    })
    .unwrap();
    window.into()
}

#[gpui_kit::test]
fn an_address_opens_a_component_without_the_rest(cx: &mut TestAppContext) {
    let window = embed(cx, "toolbutton");
    cx.update_window(window, |_, w, _| {
        assert!(w.try_find("demo-reset").is_some());
        for id in ["language", "guide-list", "tab-api", "demo-code"] {
            assert!(w.try_find(id).is_none(), "{id}");
        }
    })
    .unwrap();
}

#[gpui_kit::test]
fn every_page_opens_inside_a_document(cx: &mut TestAppContext) {
    for page in cx.update(|cx| crate::docs::pages(cx)) {
        let window = embed(cx, page);
        cx.update_window(window, |_, w, _| {
            assert!(w.try_find("demo-reset").is_some(), "{page}");
            w.remove_window();
        })
        .unwrap();
    }
}

#[gpui_kit::test]
fn the_directory_shows_the_component_of_an_address(cx: &mut TestAppContext) {
    let (window, gallery) = open_gallery(cx, 1060., 700.);
    cx.update_window(window.into(), |_, w, cx| {
        gallery.update(cx, |gallery, cx| gallery.open_guide(w, cx));
        let guide = gallery.read(cx).guide.clone().unwrap();
        guide.update(cx, |guide, cx| guide.begin(Some("Logo"), None, cx));
        w.render_frame(cx);
        let (list, entry) = (w.find("guide-list").bounds(), w.find("Logo").bounds());
        assert!(list.top() <= entry.top() && entry.bottom() <= list.bottom());
    })
    .unwrap();
}

#[gpui_kit::test]
fn a_wheel_past_the_end_scrolls_the_document_around(cx: &mut TestAppContext) {
    let window = embed(cx, "Button");
    cx.update_window(window, |_, w, cx| {
        let mut turn = |by: f32, cx: &mut App| {
            cx.global_mut::<Passed>().0 = px(0.);
            w.scroll("guide-page", ScrollDelta::Pixels(point(px(0.), px(by))), cx);
            cx.global::<Passed>().0
        };
        assert_eq!(turn(-30., cx), px(0.), "room below");
        assert_eq!(turn(50., cx), px(-20.), "past the top");
        assert!(turn(-9000., cx) > px(0.), "past the end");
        assert_eq!(turn(-40., cx), px(40.), "at the end");
        assert_eq!(turn(30., cx), px(0.), "and back");
    })
    .unwrap();
}

#[gpui_kit::test]
fn the_document_around_sets_the_theme(cx: &mut TestAppContext) {
    embed(cx, "Button");
    for dark in [true, false] {
        cx.update(|cx| use_dark(dark, cx));
        assert_eq!(cx.update(|cx| cx.theme().is_dark()), dark);
    }
}
