//! Every page in English. GPUI Kit keeps its language for the whole process, so this
//! stays apart from the other tests.
extern crate gpui_kit as gpui;

use std::path::Path;

use gpui_kit::{AppContext, TestAppContext, test::TestWindowExt};
use quirekit_chat_gallery::EXTENSION;
use quirekit_gallery::{extend, testing};

/// The controls on these pages write their own text in Chinese only.
const CHINESE: [&str; 8] = [
    "MessageList",
    "Message",
    "Composer",
    "MessageActions",
    "Confirmation",
    "Process",
    "ChatControls",
    "Prose",
];

#[gpui_kit::test]
fn the_guide_changes_its_language(cx: &mut TestAppContext) {
    cx.update(|cx| extend(&EXTENSION, cx));
    let missing =
        testing::language::untranslated(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
    assert!(missing.is_empty(), "{missing:#?}");

    // On a phone and on a desktop, changed on the first screen and with a page open.
    let (handle, _) = testing::open_gallery(cx, 320., 700.);
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        let button = |w: &gpui_kit::Window| w.find("language").label().map(str::to_owned);
        assert_eq!(button(w).as_deref(), Some("English"));
        let edge = w.find("appearance").bounds().right();
        assert!(edge <= gpui_kit::px(320.), "{edge:?}");
        assert_eq!(w.find("title").value(), Some("平江路的清晨"));
        w.click("language", cx);
        assert_eq!(button(w).as_deref(), Some("中文"));
        assert_eq!(w.find("title").value(), Some("Morning on Pingjiang Road"));
        w.click("docs", cx);
        assert_eq!(w.find("directory").label(), Some("Components"));
        let edge = w.find("appearance").bounds().right();
        assert!(edge <= gpui_kit::px(320.), "{edge:?}");
        w.click("language", cx);
        assert_eq!(w.find("directory").label(), Some("组件目录"));
        w.click("language", cx);
    })
    .unwrap();

    for width in [360., 1060.] {
        let chinese = testing::language::chinese_labels(cx, width, |page| !CHINESE.contains(&page));
        assert!(chinese.is_empty(), "{chinese:#?}");
    }
}
