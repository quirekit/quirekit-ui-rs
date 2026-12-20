use super::{measure, shadows};
use crate::{Controls, IconName, handler::Run, hold::hold, tool_button};
use gpui_kit::{
    AnyElement, App, Bounds, DragMoveEvent, ElementId, EntityId, FontWeight, MouseButton, Pixels,
    Point, Role, SharedString, Size, TestSupportExt, Window, base::actions::Cancel, div, point,
    prelude::*, px, size,
};
use std::rc::Rc;

/// Distance from the edges of the area it floats over.
const EDGE: f32 = 12.;

/// A panel that stays open over a page and can be moved out of the way, such as find
/// and replace. Place it last in a `relative` element, which it stays inside of.
#[derive(IntoElement)]
pub struct FloatingPanel {
    ui: Controls,
    id: ElementId,
    title: SharedString,
    close: Run,
    width: f32,
    content: Vec<AnyElement>,
}

impl Controls {
    /// Draw it while it should show. It starts in the upper right corner.
    pub fn floating_panel(
        self,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> FloatingPanel {
        FloatingPanel {
            ui: self,
            id: id.into(),
            title: title.into(),
            close: Rc::new(close),
            width: 340.,
            content: Vec::new(),
        }
    }
}

impl FloatingPanel {
    setters! {
        /// Width in logical pixels. A narrow area limits it further.
        value width: f32;
    }
}

impl ParentElement for FloatingPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

#[derive(Default)]
struct Place {
    area: Bounds<Pixels>,
    panel: Size<Pixels>,
    /// Where it was put, measured from the area. It stays in the corner until then.
    at: Option<Point<Pixels>>,
    /// The pointer and the panel when the drag began.
    held: Option<(Point<Pixels>, Point<Pixels>)>,
}

/// Where a panel goes so that all of it stays in the area.
fn fit(area: Size<Pixels>, panel: Size<Pixels>, at: Option<Point<Pixels>>) -> Point<Pixels> {
    let edge = px(EDGE).min(area.width / 2.).min(area.height / 2.);
    let right = (area.width - edge - panel.width).max(edge);
    let bottom = (area.height - edge - panel.height).max(edge);
    let at = at.unwrap_or(point(right, edge));
    point(at.x.clamp(edge, right), at.y.clamp(edge, bottom))
}

struct Grip(EntityId);

impl RenderOnce for FloatingPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        let state = window.use_keyed_state((self.id.clone(), "place"), cx, |_, _| Place::default());
        let place = state.read(cx);
        let area = place.area.size;
        let known = area.width > px(0.);
        let width = match known {
            true => px(self.width).min(area.width - px(2. * EDGE)).max(px(0.)),
            false => px(self.width),
        };
        let at = fit(area, size(width, place.panel.height), place.at);
        let owner = state.entity_id();
        let (pressed, moved) = (state.clone(), state.clone());
        let (measured, sized) = (state.clone(), state.clone());
        let (close, escape) = (self.close.clone(), self.close);
        let header = div()
            .id("header")
            .test_support()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .pt(px(6.))
            .px(px(12.))
            .cursor_grab()
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                pressed.update(cx, |place, _| place.held = Some((event.position, at)));
            })
            .on_drag(Grip(owner), hold)
            .on_drag_move::<Grip>(move |event: &DragMoveEvent<Grip>, _, cx| {
                if event.drag(cx).0 != owner {
                    return;
                }
                moved.update(cx, |place, cx| {
                    if let Some((from, start)) = place.held {
                        let to = start + (event.event.position - from);
                        place.at = Some(fit(place.area.size, place.panel, Some(to)));
                        cx.notify();
                    }
                });
            })
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_size(px(14.))
                    .line_height(px(22.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.title.clone()),
            )
            .child(
                tool_button(
                    "floating-close",
                    crate::locale().common.close,
                    IconName::Close,
                )
                .size(px(if ui.touch { 44. } else { 24. }))
                .mr(px(-4.))
                .text_color(colors.menu_ink())
                .on_click(move |_, window, cx| close(window, cx)),
            );
        let panel = div()
            .id(self.id)
            .test_support()
            .role(Role::Dialog)
            .aria_label(self.title)
            .key_context("PopoverContent")
            .on_action(move |_: &Cancel, window, cx| escape(window, cx))
            .occlude()
            .absolute()
            .left(at.x)
            .top(at.y)
            .w(width)
            .when(known, |s| {
                s.max_h((area.height - px(2. * EDGE)).max(px(0.)))
            })
            .flex()
            .flex_col()
            .rounded(px(8.))
            .border_1()
            .border_color(colors.rule())
            .bg(colors.overlay)
            .text_color(colors.text)
            .text_size(ui.font_size())
            .shadow(shadows(colors, false))
            // It is measured first, so that it does not jump into its place.
            .when(!known, |s| s.invisible())
            .child(header)
            .child(
                div()
                    .id("body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p(px(12.))
                    .children(self.content),
            )
            .child(measure(move |bounds, cx| {
                follow(&sized, cx, |place| &mut place.panel, bounds.size);
            }));
        div()
            .absolute()
            .inset_0()
            .child(measure(move |bounds, cx| {
                follow(&measured, cx, |place| &mut place.area, bounds);
            }))
            .child(panel)
    }
}

/// Keep a measurement, and draw again if it changed.
fn follow<T: PartialEq>(
    state: &gpui_kit::Entity<Place>,
    cx: &mut App,
    part: impl FnOnce(&mut Place) -> &mut T,
    value: T,
) {
    state.update(cx, |place, cx| {
        let part = part(place);
        if *part != value {
            *part = value;
            cx.notify();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panel_stays_inside_its_area() {
        let area = size(px(600.), px(400.));
        let panel = size(px(340.), px(200.));
        let at = |x: f32, y: f32| fit(area, panel, Some(point(px(x), px(y))));
        assert_eq!(fit(area, panel, None), point(px(248.), px(12.)));
        assert_eq!(at(100., 50.), point(px(100.), px(50.)));
        assert_eq!(at(-90., 900.), point(px(12.), px(188.)));
        let small = size(px(200.), px(100.));
        assert_eq!(fit(small, panel, None), point(px(12.), px(12.)));
    }
}
