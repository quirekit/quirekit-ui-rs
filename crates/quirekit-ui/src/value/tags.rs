use crate::handler::Handler;
use crate::{Controls, IconName, Tone, tool_button};
use gpui_kit::{
    App, ElementId, Entity, Focusable, Role, SharedString, TestSupportExt, Window,
    component::{
        Sizable,
        input::{Input, InputState},
    },
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

/// Keywords inside one input. The host adds a word when the input reports Enter.
#[derive(IntoElement)]
pub struct TagsField {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    tags: Vec<SharedString>,
    state: Entity<InputState>,
    disabled: bool,
    invalid: bool,
    remove: Handler<usize>,
}

impl Controls {
    /// Backspace in an empty input removes the last keyword.
    pub fn tags_input(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        tags: impl IntoIterator<Item = impl Into<SharedString>>,
        state: &Entity<InputState>,
        remove: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> TagsField {
        TagsField {
            ui: self,
            id: id.into(),
            label: label.into(),
            tags: tags.into_iter().map(Into::into).collect(),
            state: state.clone(),
            disabled: false,
            invalid: false,
            remove: Rc::new(remove),
        }
    }
}

impl TagsField {
    setters! {
        /// Show it as unavailable and ignore input.
        value disabled: bool;
        /// Mark a value that cannot be used.
        value invalid: bool;
    }
}

impl RenderOnce for TagsField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        let focused = self.state.read(cx).focus_handle(cx).is_focused(window);
        let empty = self.state.read(cx).value().is_empty();
        let last = self.tags.len().checked_sub(1);
        let state = self.state.clone();
        let tags = self.tags.into_iter().enumerate().map(|(at, tag)| {
            let remove = self.remove.clone();
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(4.))
                .h(ui.height() - px(6.))
                .max_w_full()
                .pl(px(8.))
                .pr(px(if self.disabled { 8. } else { 4. }))
                .rounded(px(4.))
                .bg(colors.tool().selected)
                .text_size(ui.font_size())
                .text_color(if self.disabled {
                    colors.choice.disabled_text
                } else {
                    colors.text
                })
                .child(div().min_w_0().truncate().child(tag.clone()))
                .when(!self.disabled, |s| {
                    s.child(
                        tool_button(
                            ("tag", at),
                            (crate::locale().common.remove)(&tag),
                            IconName::Close,
                        )
                        .size(px(16.))
                        .rounded_full()
                        .xsmall_icon()
                        .on_click(move |_, window, cx| remove(&at, window, cx)),
                    )
                })
        });
        let erase = self.remove.clone();
        div()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(self.label.clone())
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(4.))
            .w_full()
            .min_h(ui.height())
            .p(px(2.))
            .pl(px(4.))
            .rounded(ui.radius())
            .bg(if self.disabled {
                colors.choice.disabled_surface
            } else {
                colors.choice.page
            })
            .border_1()
            .border_color(if self.disabled {
                colors.choice.disabled_edge
            } else if self.invalid {
                colors.tone(Tone::Danger).edge
            } else if focused {
                colors.accent
            } else {
                colors.outline
            })
            .when(self.disabled, |s| s.cursor_not_allowed())
            .when(!self.disabled, |s| {
                s.cursor_text()
                    .on_click(move |_, window, cx| {
                        state.update(cx, |input, cx| input.focus(window, cx));
                    })
                    .on_key_down(move |event, window, cx| {
                        if event.keystroke.key == "backspace"
                            && empty
                            && let Some(last) = last
                        {
                            erase(&last, window, cx);
                        }
                    })
            })
            .children(tags)
            .child(
                div().flex_1().min_w(px(88.)).child(
                    Input::new(&self.state)
                        .aria_label(self.label)
                        .appearance(false)
                        .small()
                        .disabled(self.disabled)
                        .h(ui.height() - px(6.))
                        .px(px(4.))
                        .when(self.disabled, |s| {
                            s.text_color(colors.choice.disabled_input())
                        })
                        .text_size(ui.font_size()),
                ),
            )
    }
}
