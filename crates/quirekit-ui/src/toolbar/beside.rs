//! A surface that floats next to what it works on, such as the tools over a
//! selected table.
use std::rc::Rc;

use crate::{Controls, handler::Run};
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, Pixels, TestSupportExt, Window,
    base::{Align, GlobalState, POPUP_PRIORITY, Placement, Positioner, actions::Cancel},
    deferred, point,
    prelude::*,
    px, size,
};

/// Space kept to the edge of the window.
const EDGE: f32 = 8.;

/// Tools or a small card next to an object. It stays inside the window and
/// moves to the other side of the object where there is no room. Draw it while
/// the object is selected, after what it should cover.
#[derive(IntoElement)]
pub struct Beside {
    ui: Controls,
    id: ElementId,
    object: Bounds<Pixels>,
    below: bool,
    raised: bool,
    gap: f32,
    inset: f32,
    width: Option<f32>,
    region: Option<Bounds<Pixels>>,
    dismiss: Option<Run>,
    children: Vec<AnyElement>,
}

impl Controls {
    /// Centered above `object`, given in window coordinates.
    pub fn beside(self, id: impl Into<ElementId>, object: Bounds<Pixels>) -> Beside {
        Beside {
            ui: self,
            id: id.into(),
            object,
            below: false,
            raised: false,
            gap: 8.,
            inset: 6.,
            width: None,
            region: None,
            dismiss: None,
            children: Vec::new(),
        }
    }
}

impl Beside {
    setters! {
        /// Stand below the object, from where it starts, as a card about it does.
        flag below;
        /// Cover what is drawn after it too, as one opened in a dialog does.
        flag raised;
        /// Distance to the object.
        value gap: f32;
        /// Room between its edges and what is in it.
        value inset: f32;
        /// Be this wide instead of as wide as the content. A narrow window
        /// limits it further.
        some width: f32;
    }

    /// Runs `dismiss` at Escape inside it and at a press outside it. A press
    /// while a popover is open is for that popover.
    pub fn on_dismiss(mut self, dismiss: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.dismiss = Some(Rc::new(dismiss));
        self
    }

    /// Keeps it inside `region` of the window, where the object scrolls. It
    /// follows an object that scrolls out of there; an element with the same
    /// bounds that clips has to hold it.
    pub fn within(mut self, region: Bounds<Pixels>) -> Self {
        self.region = Some(region);
        self
    }
}

/// `object`, moved down by the shift returned as far as it takes to touch
/// `region`.
fn touching(object: Bounds<Pixels>, region: Bounds<Pixels>) -> (Bounds<Pixels>, Pixels) {
    let shift = if object.bottom() < region.top() {
        region.top() - object.bottom()
    } else {
        (region.bottom() - object.top()).min(px(0.))
    };
    (object + point(px(0.), shift), shift)
}

impl ParentElement for Beside {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Beside {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let room = window.viewport_size() - size(px(2. * EDGE), px(2. * EDGE));
        let (placement, align) = match self.below {
            true => (Placement::Bottom, Align::Start),
            false => (Placement::Top, Align::Center),
        };
        let surface = self.ui.overlay().id(self.id).test_support();
        let surface = surface
            .flex()
            .flex_col()
            .p(px(self.inset))
            .max_h(room.height)
            .when_some(self.width, |s, width| s.w(px(width).min(room.width)))
            .when_some(self.dismiss, |s, dismiss| {
                let escape = dismiss.clone();
                s.key_context("PopoverContent")
                    .on_action(move |_: &Cancel, window, cx| escape(window, cx))
                    .on_mouse_down_out(move |_, window, cx| {
                        // A press in a popover opened from here leaves that
                        // open; another press closes it first.
                        let dismiss = dismiss.clone();
                        window.defer(cx, move |window, cx| {
                            if !GlobalState::is_in_deferred_context(cx) {
                                dismiss(window, cx);
                            }
                        });
                    })
            })
            .children(self.children);
        let place = |object| {
            Positioner::side(object)
                .placement(placement)
                .align(align)
                .offset(px(self.gap))
                .margin(px(EDGE))
        };
        let placed = match self.region {
            None => place(self.object).occlude().child(surface),
            Some(region) => {
                let (object, shift) = touching(self.object, region);
                place(object)
                    .boundary(region.inset(px(EDGE)))
                    .child(surface.occlude().mt(-shift))
            }
        };
        match self.raised {
            true => deferred(placed)
                .with_priority(POPUP_PRIORITY)
                .into_any_element(),
            false => placed.into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_scrolled_away_counts_where_it_left() {
        let region = Bounds::new(point(px(0.), px(100.)), size(px(500.), px(400.)));
        let shift = |top: f32| {
            let object = Bounds::new(point(px(50.), px(top)), size(px(100.), px(20.)));
            let (moved, shift) = touching(object, region);
            assert_eq!(moved.top(), px(top) + shift);
            f32::from(shift)
        };
        assert_eq!(shift(90.), 0.);
        assert_eq!(shift(300.), 0.);
        assert_eq!(shift(30.), 50.);
        assert_eq!(shift(530.), -30.);
    }
}
