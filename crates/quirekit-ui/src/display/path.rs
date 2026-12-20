use crate::handler::Handler;
use crate::{Controls, IconName};
use gpui_kit::{
    App, ElementId, Role, SharedString, TestSupportExt, Window,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

/// The location of the current page. The last part is plain text.
#[derive(IntoElement)]
pub struct Breadcrumb {
    ui: Controls,
    id: ElementId,
    parts: Vec<SharedString>,
    open: Handler<usize>,
    limit: usize,
}

impl Controls {
    /// The callback receives the position of the chosen ancestor.
    pub fn breadcrumb(
        self,
        id: impl Into<ElementId>,
        parts: impl IntoIterator<Item = impl Into<SharedString>>,
        open: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Breadcrumb {
        Breadcrumb {
            ui: self,
            id: id.into(),
            parts: parts.into_iter().map(Into::into).collect(),
            open: Rc::new(open),
            limit: usize::MAX,
        }
    }
}

impl Breadcrumb {
    setters! {
        /// Replace the middle of a longer path with an ellipsis.
        value limit: usize;
    }
}

impl RenderOnce for Breadcrumb {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let last = self.parts.len().saturating_sub(1);
        let hidden =
            (self.parts.len().saturating_sub(self.limit.max(2))).min(last.saturating_sub(1));
        let mut row = div()
            .id(self.id)
            .role(Role::Navigation)
            .aria_label(crate::locale().display.path)
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(2.))
            .text_size(px(14.))
            .line_height(px(22.));
        let arrow = || {
            Icon::new(IconName::ChevronRight)
                .with_size(px(16.))
                .text_color(colors.aside())
                .flex_none()
        };
        for (at, part) in self.parts.into_iter().enumerate() {
            if at > 0 && at <= hidden {
                if at == 1 {
                    row = row
                        .child(arrow())
                        .child(div().px(px(6.)).text_color(colors.muted).child("…"));
                }
                continue;
            }
            if at > 0 {
                row = row.child(arrow());
            }
            let item = div()
                .id(("part", at))
                .test_support()
                .px(px(6.))
                .py(px(3.))
                .rounded(px(5.));
            row = row.child(if at == last {
                item.font_weight(crate::MEDIUM)
                    .aria_label(crate::locale().said(&part, crate::locale().display.current_page))
                    .child(part)
            } else {
                let open = self.open.clone();
                item.role(Role::Link)
                    .aria_label(part.clone())
                    .tab_index(0)
                    .text_color(colors.muted)
                    .cursor_pointer()
                    .hover(|s| s.bg(colors.subtle).text_color(colors.text))
                    .focus_visible(|s| s.shadow(colors.inner_ring()))
                    .on_click(move |_, window, cx| open(&at, window, cx))
                    .child(part)
            });
        }
        row
    }
}
