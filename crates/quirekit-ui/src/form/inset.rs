//! Symbols that act inside a field, such as clearing it. They are ink only, so
//! the field may change its face and its edge under them.
use crate::{Controls, IconName, mix};
use gpui_kit::{
    App, Div, ElementId, MouseButton, Pixels, Role, SharedString, TestSupportExt, Window,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px, rgb,
};

impl Controls {
    /// The width an inset button takes. Reserve it when the button comes and goes.
    pub(crate) fn inset_room(self) -> Pixels {
        px(if self.touch { 40. } else { 20. })
    }

    /// A symbol that acts inside a field. The press stays with it: the field
    /// behind neither opens nor loses the keyboard.
    pub(crate) fn inset_button(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        icon: IconName,
        size: f32,
        press: impl Fn(&mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        let colors = self.colors;
        let deep = mix(
            colors.text,
            rgb(if colors.dark { 0xffffff } else { 0x000000 }),
            0.4,
        );
        div()
            .id(id)
            .test_support()
            .role(Role::Button)
            .aria_label(label.into())
            .tab_index(0)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(self.inset_room())
            .rounded(px(4.))
            .cursor_pointer()
            .text_color(colors.aside())
            .hover(move |s| s.text_color(colors.text))
            .active(move |s| s.text_color(deep))
            .focus_visible(move |s| s.text_color(colors.accent).shadow(colors.fine_ring()))
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            })
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                press(window, cx);
            })
            .child(Icon::new(icon).with_size(px(size)))
    }

    /// Empties a field. Without `press` only its place is kept.
    pub(crate) fn clear_button(
        self,
        label: impl Into<SharedString>,
        press: Option<impl Fn(&mut Window, &mut App) + 'static>,
    ) -> Div {
        let button =
            press.map(|press| self.inset_button("clear", label, IconName::Close, 12., press));
        div().flex_none().size(self.inset_room()).children(button)
    }
}
