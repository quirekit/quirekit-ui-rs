use crate::{Controls, handler::Run, short::short, theme::mix};
use gpui_kit::{
    App, ElementId, Rgba, Role, SharedString, TestSupportExt, Window, div, prelude::*, px,
};
use std::rc::Rc;

/// A change or a discussion on one line, where there is no room for its card.
#[derive(IntoElement)]
pub struct ReviewRow {
    ui: Controls,
    key: SharedString,
    kind: SharedString,
    text: SharedString,
    aside: SharedString,
    ink: Rgba,
    open: Run,
}

/// What stands for the rows there is no room for either.
#[derive(IntoElement)]
pub struct ReviewMore {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    open: Run,
}

impl Controls {
    /// The height of a [`ReviewRow`] and of a [`ReviewMore`].
    #[doc(hidden)]
    pub const REVIEW_ROW: f32 = 28.;

    /// `key` tells this row from the others, `kind` is what it is, such as
    /// 插入, and `aside` stands at its end, such as who did it.
    #[doc(hidden)]
    pub fn review_row(
        self,
        key: impl Into<SharedString>,
        kind: impl Into<SharedString>,
        text: impl Into<SharedString>,
        aside: impl Into<SharedString>,
        open: impl Fn(&mut Window, &mut App) + 'static,
    ) -> ReviewRow {
        ReviewRow {
            ui: self,
            key: key.into(),
            kind: kind.into(),
            text: text.into(),
            aside: aside.into(),
            ink: self.colors.primary,
            open: Rc::new(open),
        }
    }

    /// A row that stands for the ones without room.
    #[doc(hidden)]
    pub fn review_more(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        open: impl Fn(&mut Window, &mut App) + 'static,
    ) -> ReviewMore {
        ReviewMore {
            ui: self,
            id: id.into(),
            label: label.into(),
            open: Rc::new(open),
        }
    }
}

impl ReviewRow {
    setters! {
        /// The color of its bar.
        value ink: Rgba;
    }
}

impl RenderOnce for ReviewRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let open = self.open;
        let face = mix(colors.choice.page, colors.subtle, 0.5);
        // A line break would hide what comes after it.
        let text = self.text.split_whitespace().collect::<Vec<_>>().join(" ");
        div()
            .id(SharedString::from(format!("review-row-{}", self.key)))
            .test_support()
            .role(Role::Button)
            .aria_label(format!("{} {} {text}", self.aside, self.kind))
            .tab_index(0)
            .relative()
            .w_full()
            .h(px(Controls::REVIEW_ROW))
            .flex()
            .items_center()
            .gap(px(8.))
            .pl(px(14.))
            .pr(px(10.))
            .rounded(px(6.))
            .border_1()
            .border_color(colors.rule())
            .bg(face)
            .text_size(px(12.))
            .line_height(px(20.))
            .text_color(colors.muted)
            .cursor_pointer()
            .hover(move |s| {
                s.bg(colors.choice.page)
                    .border_color(mix(colors.rule(), colors.primary, 0.28))
            })
            .focus_visible(move |s| s.shadow(colors.ring()))
            .on_click(move |_, window, cx| open(window, cx))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(5.))
                    .bottom(px(5.))
                    .w(px(3.))
                    .rounded_full()
                    .bg(self.ink)
                    .opacity(if colors.dark { 0.8 } else { 0.5 }),
            )
            .child(div().flex_none().child(self.kind))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(colors.menu_ink())
                    .child(short(text)),
            )
            .child(
                div()
                    .flex_none()
                    .max_w(gpui_kit::relative(1. / 3.))
                    .truncate()
                    .child(short(self.aside)),
            )
    }
}

impl RenderOnce for ReviewMore {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let open = self.open;
        // The color of a button is too dim as text on a dark page.
        let ink = match colors.dark {
            true => colors.accent,
            false => colors.primary,
        };
        div()
            .id(self.id)
            .test_support()
            .role(Role::Button)
            .aria_label(self.label.clone())
            .tab_index(0)
            .w_full()
            .h(px(Controls::REVIEW_ROW))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(6.))
            .border_1()
            .border_dashed()
            .border_color(colors.line)
            .text_size(px(12.))
            .line_height(px(20.))
            .text_color(ink)
            .cursor_pointer()
            .hover(move |s| s.bg(colors.overlay_hover))
            .focus_visible(move |s| s.shadow(colors.ring()))
            .on_click(move |_, window, cx| open(window, cx))
            .child(self.label)
    }
}
