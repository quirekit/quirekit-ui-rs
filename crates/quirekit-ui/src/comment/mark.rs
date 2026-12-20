use crate::{Controls, IconName, handler::Run, theme::mix};
use gpui_kit::{
    AnyElement, App, Bounds, Pixels, Rgba, Role, SharedString, TestSupportExt, Window,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

/// Stands at the edge of a page for the changes and discussions beside it,
/// where there is no room for their cards.
#[derive(IntoElement)]
pub struct ReviewMark {
    ui: Controls,
    key: SharedString,
    count: usize,
    icon: IconName,
    ink: Rgba,
    selected: bool,
    open: Run,
}

impl Controls {
    /// The sides of a [`ReviewMark`].
    #[doc(hidden)]
    pub const REVIEW_MARK: f32 = 20.;

    /// `key` tells this mark from the others, and `icon` is what it shows when
    /// it stands for one only.
    #[doc(hidden)]
    pub fn review_mark(
        self,
        key: impl Into<SharedString>,
        count: usize,
        icon: IconName,
        open: impl Fn(&mut Window, &mut App) + 'static,
    ) -> ReviewMark {
        ReviewMark {
            ui: self,
            key: key.into(),
            count,
            icon,
            ink: self.colors.primary,
            selected: false,
            open: Rc::new(open),
        }
    }

    /// The face the cards of a [`ReviewMark`] float on over the document.
    #[doc(hidden)]
    pub fn review_float(self, size: Bounds<Pixels>, content: impl IntoElement) -> AnyElement {
        div()
            .id("review-float")
            .test_support()
            .role(Role::Dialog)
            .aria_label(crate::locale().review.label)
            .occlude()
            .w(size.size.width)
            .h(size.size.height)
            .rounded(px(10.))
            .border_1()
            .border_color(self.colors.line)
            .bg(self.colors.workspace)
            .shadow(self.colors.floating())
            .overflow_hidden()
            .child(content)
            .into_any_element()
    }
}

impl ReviewMark {
    setters! {
        /// The color of who made the change, or that of discussions.
        value ink: Rgba;
        /// Whether one it stands for is selected, or its cards show.
        value selected: bool;
    }
}

impl RenderOnce for ReviewMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let (open, ink, page) = (self.open, self.ink, colors.choice.page);
        let many = self.count > 1;
        let label = match self.count {
            0..=99 => self.count.to_string(),
            _ => "99+".to_owned(),
        };
        let tint = |amount| mix(page, ink, amount);
        let (face, text) = match self.selected {
            true => (ink, gpui_kit::white().into()),
            false if colors.dark => (tint(0.3), mix(ink, gpui_kit::white(), 0.5)),
            false => (tint(0.12), mix(ink, colors.text, 0.2)),
        };
        div()
            .id(SharedString::from(format!("review-mark-{}", self.key)))
            .test_support()
            .role(Role::Button)
            .aria_label((crate::locale().review.count)(self.count))
            .block_mouse_except_scroll()
            .tab_index(0)
            .size(px(Controls::REVIEW_MARK))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(5.))
            .border_1()
            .border_color(tint(0.6))
            .bg(face)
            .text_color(text)
            .text_size(px(if self.count > 99 { 9. } else { 11. }))
            .line_height(px(18.))
            .cursor_pointer()
            .when(!self.selected, |s| s.hover(move |s| s.bg(tint(0.4))))
            .focus_visible(move |s| s.shadow(colors.ring()))
            .on_click(move |_, window, cx| open(window, cx))
            .map(|s| match many {
                true => s.child(label),
                false => s.child(Icon::new(self.icon).with_size(px(12.))),
            })
    }
}
