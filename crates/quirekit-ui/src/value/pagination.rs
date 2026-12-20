use crate::handler::Handler;
use crate::{ButtonKind, Controls, IconName, steady, steady::tabular};
use gpui_kit::{
    App, ElementId, Role, Window,
    base::{PaginationItem, PaginationState},
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

/// Pages of a list, starting at 1.
#[derive(IntoElement)]
pub struct Pagination {
    ui: Controls,
    id: ElementId,
    page: usize,
    pages: usize,
    visible: usize,
    compact: bool,
    disabled: bool,
    change: Handler<usize>,
}

impl Controls {
    /// Buttons for the pages of a list.
    pub fn pagination(
        self,
        id: impl Into<ElementId>,
        page: usize,
        pages: usize,
        change: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Pagination {
        Pagination {
            ui: self,
            id: id.into(),
            page,
            pages: pages.max(1),
            visible: 7,
            compact: false,
            disabled: false,
            change: Rc::new(change),
        }
    }
}

impl Pagination {
    setters! {
        /// How many page numbers fit before an ellipsis replaces the rest.
        value visible: usize;
        /// Show `3 / 12` between the arrows instead of numbers.
        flag compact;
        /// Show it as unavailable and ignore input.
        value disabled: bool;
    }
}

impl RenderOnce for Pagination {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        let state = PaginationState::new(self.page, self.pages).visible_pages(self.visible);
        let go = |target: usize| {
            let change = self.change.clone();
            move |_: &gpui_kit::ClickEvent, window: &mut Window, cx: &mut App| {
                change(&target, window, cx);
            }
        };
        let arrow = |id: &'static str, label: &'static str, icon, target: Option<usize>| {
            let button = ui
                .icon_button(id, label, icon, ButtonKind::Ghost)
                .disabled(self.disabled || target.is_none());
            match target {
                Some(target) => button.on_click(go(target)),
                None => button,
            }
        };
        let mut row = div()
            .id(self.id)
            .role(Role::Navigation)
            .aria_label(crate::locale().page.label)
            .flex()
            .flex_wrap()
            .justify_center()
            .max_w_full()
            .flex_none()
            .items_center()
            .gap(px(4.))
            .text_size(ui.font_size())
            .font_features(tabular())
            .child(arrow(
                "previous-page",
                crate::locale().page.previous,
                IconName::ChevronLeft,
                state.previous_page(),
            ));
        if self.compact {
            row = row.child(
                steady(
                    format!("{} / {}", state.current_page(), state.total_pages()),
                    [format!("{0} / {0}", state.total_pages())],
                )
                .px(px(6.))
                .text_center()
                .text_color(colors.menu_ink()),
            );
        } else {
            for item in state.items() {
                row = match item {
                    PaginationItem::Page(page) => {
                        let current = page == state.current_page();
                        let button = ui
                            .button(("page", page), page.to_string(), ButtonKind::Ghost)
                            .px(px(4.))
                            .min_w(ui.height())
                            .disabled(self.disabled)
                            .toggled(current);
                        row.child(if current {
                            button.bg(colors.selected).text_color(colors.accent)
                        } else {
                            button.on_click(go(page))
                        })
                    }
                    _ => row.child(
                        div()
                            .w(ui.height())
                            .flex()
                            .justify_center()
                            .text_color(colors.muted)
                            .child("…"),
                    ),
                };
            }
        }
        row.child(arrow(
            "next-page",
            crate::locale().page.next,
            IconName::ChevronRight,
            state.next_page(),
        ))
    }
}
