use super::appear;
use crate::Controls;
use gpui_kit::{
    Anchor, AnyElement, App, ElementId, TestSupportExt, Window, base, div, prelude::*, px,
};
use std::{rc::Rc, time::Duration};

type Content = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Details that appear while the pointer rests on their subject.
#[derive(IntoElement)]
pub struct HoverCard {
    ui: Controls,
    id: ElementId,
    trigger: AnyElement,
    anchor: Anchor,
    width: f32,
    content: Content,
}

impl Controls {
    /// Touch screens have no hover, so everything here must also be reachable elsewhere.
    pub fn hover_card<E: IntoElement>(
        self,
        id: impl Into<ElementId>,
        trigger: impl IntoElement,
        content: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> HoverCard {
        HoverCard {
            ui: self,
            id: id.into(),
            trigger: trigger.into_any_element(),
            anchor: Anchor::TopLeft,
            width: 260.,
            content: Rc::new(move |window, cx| content(window, cx).into_any_element()),
        }
    }
}

impl HoverCard {
    setters! {
        /// The corner of the trigger that the panel lines up with.
        value anchor: Anchor;
        /// Width in logical pixels.
        value width: f32;
    }
}

impl RenderOnce for HoverCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (ui, width, content) = (self.ui, px(self.width), self.content);
        base::HoverCard::new(self.id)
            .anchor(self.anchor)
            .open_delay(Duration::from_millis(350))
            .close_delay(Duration::from_millis(150))
            .trigger(self.trigger)
            .content(move |_, window, cx| {
                let panel = ui
                    .overlay()
                    .id("hover-card")
                    .test_support()
                    .mt(px(4.))
                    .w(width)
                    .p(px(16.))
                    .child(content(window, cx));
                div()
                    .id("hover-surface")
                    .child(appear(panel, "hover-enter", cx))
            })
    }
}
