//! A place that scrolls, with the same slim bars everywhere.
use crate::{Controls, theme::mix};
use gpui_kit::{
    AnyElement, App, ElementId, Role, ScrollHandle, SharedString, StyleRefinement, TestSupportExt,
    Window,
    base::{Scrollbar, ScrollbarAxis, ScrollbarMode},
    div, point,
    prelude::*,
    px,
};

/// The directions a [`ScrollArea`] moves in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollAxis {
    /// Up and down.
    #[default]
    Vertical,
    /// Left and right.
    Horizontal,
    /// Both ways.
    Both,
}

/// An end of the content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollEdge {
    /// The top.
    Top,
    /// The bottom.
    Bottom,
    /// The left end.
    Left,
    /// The right end.
    Right,
}

/// Go to one end of what `scroll` moves.
pub fn scroll_to_edge(scroll: &ScrollHandle, edge: ScrollEdge) {
    let (at, most) = (scroll.offset(), scroll.max_offset());
    scroll.set_offset(match edge {
        ScrollEdge::Top => point(at.x, px(0.)),
        ScrollEdge::Bottom => point(at.x, -most.y),
        ScrollEdge::Left => point(px(0.), at.y),
        ScrollEdge::Right => point(-most.x, at.y),
    });
}

/// Content that scrolls inside the size it is given. The bars lie over it and
/// show while the pointer is there or it moves.
#[derive(IntoElement)]
pub struct ScrollArea {
    ui: Controls,
    id: ElementId,
    axis: ScrollAxis,
    always: bool,
    wide: bool,
    label: Option<SharedString>,
    scroll: Option<ScrollHandle>,
    content: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Controls {
    /// Content that scrolls in the size it is given.
    pub fn scroll_area(self, id: impl Into<ElementId>) -> ScrollArea {
        ScrollArea {
            ui: self,
            id: id.into(),
            axis: ScrollAxis::default(),
            always: false,
            wide: false,
            label: None,
            scroll: None,
            content: Vec::new(),
            style: StyleRefinement::default(),
        }
    }
}

impl ScrollArea {
    setters! {
        /// The directions it moves in.
        value axis: ScrollAxis;
        /// Keep the bars in view.
        flag always;
        /// Draw wider bars.
        flag wide;
        /// Name it as a region, which the keyboard can then reach and scroll.
        maybe label: SharedString;
        /// Scroll with this handle, to read or change the place from outside.
        some scroll: ScrollHandle;
    }
}

impl ParentElement for ScrollArea {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl Styled for ScrollArea {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ScrollArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let own =
            window.use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| ScrollHandle::new());
        let scroll = self.scroll.unwrap_or_else(|| own.read(cx).clone());
        let axis = self.axis;
        let width = if self.wide { 10. } else { 8. };
        let (down, across) = (axis != ScrollAxis::Horizontal, axis != ScrollAxis::Vertical);
        let keys = scroll.clone();
        let view = div()
            .id("viewport")
            .w_full()
            .min_h_0()
            // A share of the height would not count where the area only has a limit.
            .flex_auto()
            .when(down, |s| s.overflow_y_scroll())
            .when(across, |s| s.overflow_x_scroll())
            .track_scroll(&scroll)
            .children(self.content);
        let bar = Scrollbar::new(&scroll)
            .id((self.id.clone(), "bar"))
            .axis(match axis {
                ScrollAxis::Vertical => ScrollbarAxis::Vertical,
                ScrollAxis::Horizontal => ScrollbarAxis::Horizontal,
                ScrollAxis::Both => ScrollbarAxis::Both,
            })
            .mode(if self.always {
                ScrollbarMode::Always
            } else {
                ScrollbarMode::Hover
            })
            .styles(|s| {
                let (rest, held) = (colors.line, colors.outline);
                let thumb = px(width - 4.);
                let track = colors.subtle.into();
                s.track(|t| t.width(px(width)))
                    .track_hover(|t| t.bg(track))
                    .track_active(|t| t.bg(track))
                    .thumb(|t| {
                        t.bg(rest)
                            .width(thumb)
                            .inset(px(2.))
                            .radius(thumb / 2.)
                            .min_length(px(20.))
                    })
                    .thumb_hover(|t| t.bg(held))
                    .thumb_active(|t| t.bg(mix(held, colors.text, 0.1)))
            });
        let mut area = div()
            .id(self.id)
            .test_support()
            .relative()
            .flex()
            .flex_col()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .when_some(self.label, |s, label| {
                s.role(Role::Region)
                    .aria_label(label)
                    .tab_index(0)
                    .focus_visible(|s| s.bg(colors.overlay_hover))
                    .on_key_down(move |event, window, cx| {
                        let (at, most) = (keys.offset(), keys.max_offset());
                        let page = keys.bounds().size.height * 0.9;
                        let line = px(40.);
                        let (x, y) = match event.keystroke.key.as_str() {
                            "down" if down => (px(0.), -line),
                            "up" if down => (px(0.), line),
                            "pagedown" | "space" if down => (px(0.), -page),
                            "pageup" if down => (px(0.), page),
                            "home" if down => (px(0.), most.y),
                            "end" if down => (px(0.), -most.y),
                            "right" if across => (-line, px(0.)),
                            "left" if across => (line, px(0.)),
                            _ => return,
                        };
                        cx.stop_propagation();
                        keys.set_offset(point(
                            (at.x + x).clamp(-most.x, px(0.)),
                            (at.y + y).clamp(-most.y, px(0.)),
                        ));
                        window.refresh();
                    })
            })
            .child(view)
            .child(div().absolute().inset_0().child(bar));
        area.style().refine(&self.style);
        area
    }
}
