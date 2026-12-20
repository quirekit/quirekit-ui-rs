//! A scroll area scrolls however its size is decided.
use super::*;
use gpui_kit::{
    Entity, IntoElement, Pixels, Render, ScrollDelta, ScrollHandle, WindowHandle, point, size,
};
use quirekit_ui::{Controls, ScrollArea, ScrollAxis};

/// The side of the content, which is larger than every place it scrolls in.
const LONG: f32 = 1000.;

type Place = fn(ScrollArea) -> gpui_kit::Div;

struct Scrolling {
    scroll: ScrollHandle,
    axis: ScrollAxis,
    content: gpui_kit::Size<Pixels>,
    place: Place,
}

impl Render for Scrolling {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Controls::desktop(Colors::current(cx));
        let content = div()
            .flex_none()
            .w(self.content.width)
            .h(self.content.height);
        let area = ui
            .scroll_area("area")
            .axis(self.axis)
            .scroll(self.scroll.clone())
            .child(content);
        (self.place)(area)
    }
}

/// Draws an area and returns its size and how far it scrolls. Also turns the wheel, and
/// returns where that leads.
fn measure(
    cx: &mut TestAppContext,
    axis: ScrollAxis,
    content: (f32, f32),
    place: Place,
) -> [(f32, f32); 3] {
    cx.update(gpui_kit::init);
    let scroll = ScrollHandle::new();
    let handle: WindowHandle<Root> = cx.open_window(size(px(400.), px(600.)), |window, cx| {
        let view: Entity<Scrolling> = cx.new(|_| Scrolling {
            scroll: scroll.clone(),
            axis,
            content: size(px(content.0), px(content.1)),
            place,
        });
        Root::new(view, window, cx)
    });
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        let area = w.find("area").bounds().size;
        let most = scroll.max_offset();
        let by = point(px(-30.), px(-40.));
        w.scroll("area", ScrollDelta::Pixels(by), cx);
        let at = scroll.offset();
        [
            (area.width.as_f32(), area.height.as_f32()),
            (most.x.as_f32(), most.y.as_f32()),
            (at.x.as_f32(), at.y.as_f32()),
        ]
    })
    .unwrap()
}

#[gpui_kit::test]
fn an_area_scrolls_in_a_height_from_anywhere(cx: &mut TestAppContext) {
    let places: [(&str, Place); 5] = [
        ("its own height", |area| div().child(area.h(px(288.)))),
        ("the rest of a column", |area| {
            div().flex().flex_col().h(px(288.)).child(area.flex_1())
        }),
        ("its own limit", |area| div().child(area.max_h(px(288.)))),
        ("the limit of a column", |area| {
            div()
                .flex()
                .flex_col()
                .max_h(px(288.))
                .child(area.flex_initial())
        }),
        ("a full size", |area| {
            div().h(px(288.)).child(area.size_full())
        }),
    ];
    for (name, place) in places {
        let [area, most, at] = measure(cx, ScrollAxis::Vertical, (100., LONG), place);
        assert_eq!(area, (400., 288.), "{name}");
        assert_eq!(most, (0., LONG - 288.), "{name}");
        assert_eq!(at, (0., -40.), "{name}");
    }
}

#[gpui_kit::test]
fn an_area_under_a_limit_is_no_taller_than_its_content(cx: &mut TestAppContext) {
    let place: Place = |area| div().child(area.max_h(px(288.)));
    let [area, most, _] = measure(cx, ScrollAxis::Vertical, (100., 120.), place);
    assert_eq!((area, most), ((400., 120.), (0., 0.)));
}

#[gpui_kit::test]
fn an_area_scrolls_across_and_both_ways(cx: &mut TestAppContext) {
    let limit: Place = |area| div().child(area.max_h(px(288.)));
    let fixed: Place = |area| div().child(area.h(px(288.)));
    let [area, most, at] = measure(cx, ScrollAxis::Horizontal, (LONG, 100.), limit);
    assert_eq!((area, most.0, at.0), ((400., 100.), LONG - 400., -30.));
    for place in [limit, fixed] {
        let [area, most, at] = measure(cx, ScrollAxis::Both, (LONG, LONG), place);
        assert_eq!(area, (400., 288.));
        assert_eq!(most, (LONG - 400., LONG - 288.));
        // A turn of the wheel moves along its longer direction.
        assert_eq!(at, (0., -40.));
    }
}
