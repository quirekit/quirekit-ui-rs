//! Areas that arrange other content: resizable panes and slides.
use crate::{Controls, IconName, tool_button};
use gpui_kit::{
    AnyElement, App, Axis, ElementId, Entity, Role, SharedString, TestSupportExt, Window,
    component::{
        carousel::{self, CarouselContent, CarouselItem, CarouselState},
        resizable::{ResizablePanelGroup, h_resizable, v_resizable},
    },
    div,
    prelude::*,
    px,
};

/// One slide at a time, with arrows and a position indicator.
#[derive(IntoElement)]
pub struct Carousel {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    state: Entity<CarouselState>,
    slides: Vec<AnyElement>,
}

impl Controls {
    /// Panes with a draggable divider. Add each one with `resizable_panel`.
    pub fn split(self, id: impl Into<ElementId>, axis: Axis) -> ResizablePanelGroup {
        match axis {
            Axis::Horizontal => h_resizable(id),
            Axis::Vertical => v_resizable(id),
        }
    }

    /// The state must be created with the same number of slides.
    pub fn carousel(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<CarouselState>,
        slides: impl IntoIterator<Item = impl IntoElement>,
    ) -> Carousel {
        Carousel {
            ui: self,
            id: id.into(),
            label: label.into(),
            state: state.clone(),
            slides: slides
                .into_iter()
                .map(IntoElement::into_any_element)
                .collect(),
        }
    }
}

impl RenderOnce for Carousel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let count = self.slides.len();
        let current = self.state.read(cx).selected_index().unwrap_or(0);
        let side = if self.ui.touch { px(44.) } else { px(28.) };
        let turn = |id, label, icon, target: Option<usize>| {
            let state = self.state.clone();
            tool_button(id, label, icon)
                .size(side)
                .disabled(target.is_none())
                .on_click(move |_, _, cx| {
                    if let Some(target) = target {
                        state.update(cx, |state, cx| {
                            state.select_index(target, cx);
                        });
                    }
                })
        };
        let dots = (0..count).map(|at| {
            let state = self.state.clone();
            let active = at == current;
            div()
                .id(("slide-dot", at))
                .test_support()
                .role(Role::Button)
                .aria_label((crate::locale().page.number)(at + 1))
                .py(px(8.))
                .px(px(3.))
                .cursor_pointer()
                .on_click(move |_, _, cx| {
                    state.update(cx, |state, cx| {
                        state.select_index(at, cx);
                    });
                })
                .child(
                    div()
                        .h(px(6.))
                        .w(px(if active { 18. } else { 6. }))
                        .rounded_full()
                        .bg(if active {
                            colors.primary
                        } else {
                            colors.outline
                        }),
                )
        });
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                carousel::Carousel::new(self.id, &self.state)
                    .accessibility_label(self.label)
                    .w_full()
                    .child(
                        CarouselContent::new(&self.state)
                            .w_full()
                            .rounded(px(10.))
                            .children(self.slides.into_iter().enumerate().map(|(at, slide)| {
                                CarouselItem::new(("slide", at), at, &self.state).child(slide)
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(8.))
                    .child(turn(
                        "slide-previous",
                        crate::locale().page.previous,
                        IconName::ChevronLeft,
                        current.checked_sub(1),
                    ))
                    .child(div().flex().children(dots))
                    .child(turn(
                        "slide-next",
                        crate::locale().page.next,
                        IconName::ChevronRight,
                        Some(current + 1).filter(|&at| at < count),
                    )),
            )
    }
}
