//! Opens the window and its pages in tests.
pub mod language;
pub mod pointer;

use crate::{Extension, Gallery};
use gpui_kit::{
    App, Entity, TestAppContext, Window, WindowHandle, base::Root, prelude::*, px, size,
    test::TestWindowExt,
};

/// Exercise the same controls, focus chain and host callbacks as the gallery.
pub fn with_gallery(
    cx: &mut TestAppContext,
    check: impl FnOnce(&mut Window, &mut App, &Entity<Gallery>),
) {
    with_viewport(cx, 760., 520., check);
}

pub fn with_viewport(
    cx: &mut TestAppContext,
    width: f32,
    height: f32,
    check: impl FnOnce(&mut Window, &mut App, &Entity<Gallery>),
) {
    let (handle, view) = open_gallery(cx, width, height);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        check(window, cx, &view);
    })
    .unwrap();
}

/// Reach an entry the way a reader does, by scrolling the directory first.
pub fn open_page(w: &mut Window, name: &'static str, cx: &mut App) {
    let shown = w.find("guide-list").bounds();
    let entry = w.find(name).bounds();
    if entry.top() < shown.top() || entry.bottom() > shown.bottom() {
        let by = gpui_kit::point(px(0.), shown.center().y - entry.center().y);
        w.scroll("guide-list", gpui_kit::ScrollDelta::Pixels(by), cx);
    }
    w.click(name, cx);
}

pub fn open_gallery(
    cx: &mut TestAppContext,
    width: f32,
    height: f32,
) -> (gpui_kit::WindowHandle<Root>, Entity<Gallery>) {
    cx.update(gpui_kit::init);
    cx.update(quirekit_ui::apply_theme);
    let mut content = None;
    let handle = cx.open_window(size(px(width), px(height)), |window, cx| {
        let gallery = cx.new(|cx| Gallery::new(window, cx));
        content = Some(gallery.clone());
        Root::new(gallery, window, cx)
    });
    (handle, content.unwrap())
}

pub type Check<'a> = &'a dyn Fn(&mut Window, &mut App);

/// Let deferred focus, selection and overlay work finish between steps.
pub fn visit(cx: &mut TestAppContext, page: &'static str, checks: &[Check]) -> WindowHandle<Root> {
    let (handle, _) = open_gallery(cx, 1060., 1200.);
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        w.click("docs", cx);
        open_page(w, page, cx);
    })
    .unwrap();
    for check in checks {
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            check(w, cx);
        })
        .unwrap();
    }
    handle
}

/// Every page that `of` picks has examples, code, parameters and help, on a desktop and a phone.
pub fn pages_show_all_sections(cx: &mut TestAppContext, of: impl Fn(&str) -> bool) {
    for (width, height) in [(1060., 1200.), (360., 740.)] {
        with_viewport(cx, width, height, |w, cx, _| {
            w.click("docs", cx);
            for name in crate::docs::pages(cx).into_iter().filter(|name| of(name)) {
                if width < 700. {
                    w.click("directory", cx);
                }
                open_page(w, name, cx);
                w.click("demo-code", cx);
                // A tall example leaves the code below the view.
                let (shown, copy) = (w.find("guide-page").bounds(), w.find("copy-code").bounds());
                if copy.bottom() > shown.bottom() {
                    let by = gpui_kit::point(px(0.), shown.bottom() - copy.bottom() - px(8.));
                    w.scroll("demo-code", gpui_kit::ScrollDelta::Pixels(by), cx);
                }
                w.click("copy-code", cx);
                let code = cx.read_from_clipboard().unwrap().text().unwrap();
                assert!(code.len() > 40, "{name}");
                w.click("demo-reset", cx);
                // Back to the tabs at the top.
                let back = gpui_kit::point(px(0.), px(4000.));
                w.scroll("demo-code", gpui_kit::ScrollDelta::Pixels(back), cx);
                w.click("tab-api", cx);
                assert!(w.try_find("signature").is_some(), "{name}");
                w.click("tab-interaction", cx);
                assert!(w.try_find("pointer-guide").is_some(), "{name}");
            }
        });
    }
}

/// The text of every page in both languages, for pages outside the window.
pub fn guide_data(extension: Option<&'static Extension>) -> serde_json::Value {
    let mut cx = TestAppContext::single();
    if let Some(extension) = extension {
        cx.update(|cx| crate::extend(extension, cx));
    }
    let (handle, gallery) = open_gallery(&mut cx, 1060., 800.);
    cx.update_window(handle.into(), |_, window, cx| {
        gallery.update(cx, |gallery, cx| gallery.open_guide(window, cx));
        let guide = gallery.read(cx).guide.clone().expect("the open guide");
        crate::docs::record::record(&guide, cx)
    })
    .expect("the window of the gallery")
}
