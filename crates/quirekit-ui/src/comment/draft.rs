use super::{
    AVATAR, CommentPeople, CommentQuote, edges,
    field::{Field, buttons},
    quote,
};
use crate::{ControlSize, Controls, handler::Run, short::short, theme::mix};
use gpui_kit::{
    App, Entity, FontWeight, Role, SharedString, TestSupportExt, Window,
    component::input::TextareaState, div, prelude::*, px,
};
use std::rc::Rc;

/// A comment that is not sent yet. The host gives it the keyboard.
#[derive(IntoElement)]
pub struct CommentDraft {
    ui: Controls,
    input: Entity<TextareaState>,
    author: Option<SharedString>,
    about: Option<CommentQuote>,
    refused: Option<SharedString>,
    asks: Option<(SharedString, SharedString)>,
    plain: bool,
    busy: bool,
    label: SharedString,
    people: CommentPeople,
    submit: Run,
    cancel: Run,
}

impl Controls {
    /// A new comment on `quote` that has not been sent.
    pub fn comment_draft(
        self,
        input: &Entity<TextareaState>,
        submit: impl Fn(&mut Window, &mut App) + 'static,
        cancel: impl Fn(&mut Window, &mut App) + 'static,
    ) -> CommentDraft {
        CommentDraft {
            ui: self,
            input: input.clone(),
            author: None,
            about: None,
            refused: None,
            asks: None,
            plain: false,
            busy: false,
            label: crate::locale().comment.label.into(),
            people: CommentPeople::none(),
            submit: Rc::new(submit),
            cancel: Rc::new(cancel),
        }
    }
}

impl CommentDraft {
    setters! {
        /// Who writes it.
        maybe author: SharedString;
        /// What the comment is about.
        value about: Option<CommentQuote>;
        /// Say why no comment can be added here. It cannot be sent until then.
        value refused: Option<SharedString>;
        /// A field without a card around it, such as below a list.
        flag plain;
        /// Whether it is being sent.
        value busy: bool;
    }

    /// Name the field and the button that sends.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Lift the card off the page, with a title and what to do in it.
    pub fn asks(mut self, title: impl Into<SharedString>, hint: impl Into<SharedString>) -> Self {
        self.asks = Some((title.into(), hint.into()));
        self
    }

    /// People offered after an @: all of them, or a way to find them.
    pub fn mentions(mut self, people: impl Into<CommentPeople>) -> Self {
        self.people = people.into();
        self
    }
}

impl RenderOnce for CommentDraft {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (ui, colors, busy) = (self.ui, self.ui.colors, self.busy);
        let written = !self.input.read(cx).value().trim().is_empty();
        let ready = written && !busy && self.refused.is_none();
        let submit = self.submit;
        let send: Run = Rc::new(move |window, cx| {
            if ready {
                submit(window, cx);
            }
        });
        let field = Field {
            ui,
            id: "comment-draft",
            label: self.label.clone(),
            input: self.input,
            rows: (
                if self.plain { 1 } else { 2 },
                if self.asks.is_some() { 5 } else { 6 },
            ),
            busy,
            people: self.people,
            submit: send.clone(),
            cancel: self.cancel.clone(),
        };
        let field = field.draw(window, cx);
        let buttons = (!self.plain || written).then(|| {
            let size = match self.asks {
                Some(_) => ControlSize::Sm,
                None => ControlSize::Xs,
            };
            buttons(
                ui.sized(size),
                self.label.clone(),
                (true, ready, busy),
                send,
                self.cancel,
                cx,
            )
        });
        let composer = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(field)
            .children(buttons);
        if self.plain {
            return composer.into_any_element();
        }
        if let Some((title, hint)) = self.asks {
            let edge = mix(colors.line, colors.primary, 0.22);
            return div()
                .id("comment-draft-card")
                .test_support()
                .role(Role::Group)
                .aria_label(self.label)
                .relative()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(9.))
                .p(px(12.))
                .rounded(px(6.))
                .border_1()
                .border_color(edge)
                .bg(colors.raised_face())
                .shadow(crate::overlay::shadows(colors, false))
                .text_size(px(13.))
                .line_height(px(21.))
                .text_color(colors.text)
                .child(
                    div()
                        .absolute()
                        .top(px(-1.))
                        .left(px(-1.))
                        .right(px(-1.))
                        .h(px(3.))
                        .rounded_t(px(6.))
                        .bg(colors.primary),
                )
                .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                .child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(18.))
                        .text_color(colors.menu_ink())
                        .child(self.refused.unwrap_or(hint)),
                )
                .child(composer)
                .into_any_element();
        }
        let author = self.author.map(|name| {
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(ui.avatar(name.clone()).side(AVATAR))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_color(colors.text)
                        .font_weight(crate::MEDIUM)
                        .child(short(name)),
                )
        });
        let about = match self.refused {
            Some(text) => Some(ui.note(text)),
            None => self.about.map(|about| quote(ui, &about)),
        };
        div()
            .id("comment-draft-card")
            .test_support()
            .role(Role::Group)
            .aria_label(self.label)
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .px(px(12.))
            .py(px(8.))
            .rounded(px(6.))
            .border_1()
            .border_color(edges(ui)[2])
            .bg(colors.choice.page)
            .shadow(colors.raised())
            .text_size(px(13.))
            .line_height(px(21.))
            .children(author)
            .children(about)
            .child(composer)
            .into_any_element()
    }
}
