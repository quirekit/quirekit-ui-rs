use std::{cell::RefCell, rc::Rc};

use super::*;
use gpui_kit::{Pixels, Point, TestSupportExt as _, WindowHandle, point};
use quirekit_prose::{Markdown, ProseControls};
use quirekit_ui::Controls;

type Opened = Rc<RefCell<Vec<String>>>;

/// A page with nothing but a text, 600 wide.
struct Page {
    markdown: Entity<Markdown>,
    scroll: ScrollHandle,
    opened: Opened,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let opened = self.opened.clone();
        let prose = Controls::desktop(Colors::current(cx))
            .markdown(&self.markdown)
            .on_link(move |url, _, _| opened.borrow_mut().push(url.to_owned()))
            .track_scroll(&self.scroll);
        div()
            .id("page")
            .test_support()
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(prose)
    }
}

fn open(
    cx: &mut TestAppContext,
    source: &str,
) -> (WindowHandle<Root>, Entity<Markdown>, Opened, ScrollHandle) {
    cx.update(gpui_kit::init);
    cx.update(quirekit_ui::apply_theme);
    let (opened, scroll) = (Opened::default(), ScrollHandle::new());
    let mut content = None;
    let handle = cx.open_window(size(px(600.), px(300.)), |window, cx| {
        let markdown = cx.new(|cx| {
            let mut markdown = Markdown::new(cx);
            markdown.update(source, cx);
            markdown
        });
        content = Some(markdown.clone());
        let (opened, scroll) = (opened.clone(), scroll.clone());
        let page = cx.new(|_| Page {
            markdown,
            scroll,
            opened,
        });
        Root::new(page, window, cx)
    });
    (handle, content.unwrap(), opened, scroll)
}

fn with(
    cx: &mut TestAppContext,
    handle: WindowHandle<Root>,
    check: impl FnOnce(&mut Window, &mut App),
) {
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        check(window, cx);
    })
    .unwrap();
}

fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

fn click(window: &mut Window, position: Point<Pixels>, cx: &mut App) {
    window.click_at("page", position, cx);
}

#[gpui_kit::test]
fn text_is_selected_across_blocks_and_copied(cx: &mut TestAppContext) {
    let (handle, markdown, ..) = open(cx, "# 标题\n\n正文**粗**\n\n- 一\n- 二");
    with(cx, handle, |window, cx| {
        // From before the title to after the last item.
        window.drag(at(1., 10.), at(400., 110.), cx);
        let selected = markdown.read(cx).selected_text();
        assert_eq!(selected.as_deref(), Some("标题\n\n正文粗\n\n一\n二"));
        window.press("secondary-c", cx);
        let copied = cx.read_from_clipboard().unwrap().text().unwrap();
        assert_eq!(Some(copied), selected);

        click(window, at(5., 55.), cx);
        assert_eq!(markdown.read(cx).selected_text(), None);
        window.press("secondary-a", cx);
        assert_eq!(markdown.read(cx).selected_text(), selected);
    });
}

#[gpui_kit::test]
fn links_open_only_on_a_click(cx: &mut TestAppContext) {
    let source = "[链接](https://x.co)后面\n\n[坏](javascript:alert(1))";
    let (handle, _, opened, _) = open(cx, source);
    with(cx, handle, |window, cx| {
        window.drag(at(3., 10.), at(60., 10.), cx);
        assert!(opened.borrow().is_empty(), "a drag selects");
        click(window, at(60., 10.), cx);
        click(window, at(10., 40.), cx);
        assert!(opened.borrow().is_empty(), "not links");
        click(window, at(10., 10.), cx);
        assert_eq!(*opened.borrow(), ["https://x.co"]);
    });
}

#[gpui_kit::test]
fn a_footnote_scrolls_to_its_definition(cx: &mut TestAppContext) {
    let source = format!("[^1]\n\n{}[^1]: 说明", "段落\n\n".repeat(40));
    let (handle, _, opened, scroll) = open(cx, &source);
    with(cx, handle, |window, cx| click(window, at(3., 8.), cx));
    cx.run_until_parked();
    with(cx, handle, |window, cx| {
        window.render_frame(cx);
        assert!(scroll.offset().y < px(-500.), "{:?}", scroll.offset());
        assert!(opened.borrow().is_empty());
    });
}

#[gpui_kit::test]
fn an_arriving_answer_shows_and_then_rests(cx: &mut TestAppContext) {
    let (handle, markdown, ..) = open(cx, "");
    cx.update(|cx| {
        markdown.update(cx, |markdown, cx| {
            markdown.set_streaming(true, cx);
            markdown.append("**粗", cx);
        });
    });
    let shown = |cx: &mut TestAppContext| {
        let mut shown = None;
        with(cx, handle, |window, cx| {
            window.drag(at(1., 1.), at(590., 290.), cx);
            shown = markdown.read(cx).selected_text();
        });
        shown.unwrap_or_default()
    };
    assert_eq!(shown(cx), "粗");
    cx.update(|cx| {
        markdown.update(cx, |markdown, cx| {
            markdown.append("体**\n\n```rust\nlet a;", cx);
            markdown.set_streaming(false, cx);
        });
    });
    assert_eq!(shown(cx), "粗体\n\nlet a;");
    assert_eq!(
        markdown.read_with(cx, |m, _| m.source()),
        "**粗体**\n\n```rust\nlet a;"
    );
}
