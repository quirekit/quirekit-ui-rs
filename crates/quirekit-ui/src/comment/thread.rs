use super::{
    AVATAR, CommentEvent, CommentMessage, CommentPeople, CommentQuote, edges,
    field::{Field, buttons},
    mention::written,
    quote,
    time::{written_at, written_at_exactly},
};
use crate::{
    Button, ButtonKind, ButtonLook, ControlSize, Controls, IconName, MenuItem, Tone, Tooltip,
    handler::Run, short::short, steady,
};
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, Focusable, HighlightStyle, Role, SharedString,
    Stateful, TestSupportExt, Window,
    component::{Icon, Sizable, input::TextareaState},
    div,
    prelude::*,
    px, transparent_black,
};
use jiff::ZonedDateTime;
use std::rc::Rc;

/// What a short card shows: lines while it is not active, then the height its
/// messages scroll in.
const SHORT_LINES: usize = 3;
const MESSAGES: f32 = 320.;

type Tell = Rc<dyn Fn(&CommentEvent, &mut Window, &mut App)>;

/// A discussion. Inactive it shows its first message and how many answer it.
#[derive(IntoElement)]
pub struct CommentThread {
    ui: Controls,
    key: SharedString,
    messages: Vec<CommentMessage>,
    about: Option<CommentQuote>,
    plain: bool,
    short: bool,
    resolved: bool,
    active: bool,
    resolvable: bool,
    busy: bool,
    reply: Option<Entity<TextareaState>>,
    edit: Option<(SharedString, Entity<TextareaState>)>,
    people: CommentPeople,
    position: Option<(usize, usize)>,
    tell: Tell,
}

impl Controls {
    /// `key` tells this discussion from the others.
    pub fn comment_thread(
        self,
        key: impl Into<SharedString>,
        messages: impl IntoIterator<Item = CommentMessage>,
        tell: impl Fn(&CommentEvent, &mut Window, &mut App) + 'static,
    ) -> CommentThread {
        CommentThread {
            ui: self,
            key: key.into(),
            messages: messages.into_iter().collect(),
            about: None,
            plain: false,
            short: false,
            resolved: false,
            active: false,
            resolvable: false,
            busy: false,
            reply: None,
            edit: None,
            people: CommentPeople::none(),
            position: None,
            tell: Rc::new(tell),
        }
    }
}

impl CommentThread {
    setters! {
        /// What the discussion is about.
        value about: Option<CommentQuote>;
        /// A row of a list without a card around it.
        flag plain;
        /// Keeps the card low: its first lines while it is not active, then
        /// messages that scroll between the first line and the answer.
        flag short;
        /// Whether it is settled.
        value resolved: bool;
        /// Whether it is the one being read. It then shows every answer.
        value active: bool;
        /// Whether it can be resolved and opened again.
        value resolvable: bool;
        /// Whether a change is being saved.
        value busy: bool;
        /// The text of an answer. Without it none can be given.
        value reply: Option<Entity<TextareaState>>;
        /// The message being rewritten, and its text.
        value edit: Option<(SharedString, Entity<TextareaState>)>;
    }

    /// People offered after an @: all of them, or a way to find them.
    pub fn mentions(mut self, people: impl Into<CommentPeople>) -> Self {
        self.people = people.into();
        self
    }

    /// Which of how many it is, counted from one, with buttons to the others
    /// while it is active.
    pub fn position(mut self, at: usize, of: usize) -> Self {
        self.position = Some((at, of));
        self
    }

    fn send(&self, event: CommentEvent) -> Run {
        let tell = self.tell.clone();
        Rc::new(move |window, cx| tell(&event, window, cx))
    }

    fn tool(&self, id: String, label: &'static str, icon: IconName, event: CommentEvent) -> Button {
        let send = self.send(event);
        self.ui
            .sized(ControlSize::Xs)
            .icon_button(SharedString::from(id), label, icon, ButtonKind::Ghost)
            .text_color(self.ui.colors.muted)
            .disabled(self.busy)
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                send(window, cx);
            })
    }

    /// What can be done to a message: a button for one thing, a menu for two.
    fn changes(&self, message: &CommentMessage) -> Option<AnyElement> {
        let id = &message.id;
        let edit = message.editable.then(|| {
            (
                crate::locale().common.edit,
                IconName::Edit,
                CommentEvent::StartEdit(id.clone()),
            )
        });
        let remove = message.deletable.then(|| {
            (
                crate::locale().common.delete,
                IconName::Trash,
                CommentEvent::Delete(id.clone()),
            )
        });
        let mut all: Vec<_> = edit.into_iter().chain(remove).collect();
        let name = format!("comment-more-{id}");
        if all.len() < 2 {
            let (label, icon, event) = all.pop()?;
            return Some(self.tool(name, label, icon, event).into_any_element());
        }
        let items = all.into_iter().map(|(label, icon, event)| {
            let (send, danger) = (
                self.send(event.clone()),
                matches!(event, CommentEvent::Delete(_)),
            );
            let item = MenuItem::new(label)
                .icon(icon)
                .on_select(move |window, cx| send(window, cx));
            if danger { item.danger() } else { item }
        });
        let more = self
            .ui
            .sized(ControlSize::Xs)
            .icon_button(
                SharedString::from(name),
                crate::locale().comment.more,
                IconName::MoreHorizontal,
                ButtonKind::Ghost,
            )
            .text_color(self.ui.colors.muted)
            .disabled(self.busy);
        let menu = self.ui.menu(
            SharedString::from(format!("comment-menu-{id}")),
            more,
            items.collect::<Vec<_>>(),
        );
        Some(apart(format!("comment-menu-box-{id}"), menu).into_any_element())
    }

    fn name(&self, message: &CommentMessage) -> [AnyElement; 2] {
        let ui = self.ui;
        let mut avatar = ui.avatar(message.author.clone()).side(AVATAR);
        if let Some(image) = message.avatar.clone() {
            avatar = avatar.image(image);
        }
        let name = div()
            .min_w(px(26.))
            .flex()
            .items_center()
            .gap(px(6.))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_color(ui.colors.menu_ink())
                    .font_weight(crate::MEDIUM)
                    .child(short(message.author.clone())),
            )
            .children(
                message
                    .badge
                    .clone()
                    .map(|text| ui.badge(text).tone(Tone::Primary)),
            );
        [avatar.into_any_element(), name.into_any_element()]
    }

    fn time(&self, message: &CommentMessage, now: &ZonedDateTime) -> Stateful<Div> {
        let exactly = written_at_exactly(&message.time, now);
        div()
            .id(SharedString::from(format!("comment-time-{}", message.id)))
            .flex_none()
            .whitespace_nowrap()
            .text_size(px(12.))
            .line_height(px(20.))
            .text_color(self.ui.colors.muted)
            .tooltip(Tooltip::new(exactly).build())
            .child(written_at(&message.time, now))
    }

    /// The first line of the card.
    fn header(&self, root: &CommentMessage, now: &ZonedDateTime, group: &SharedString) -> Div {
        let (ui, active) = (self.ui, self.active);
        let resolve = self.resolvable.then(|| {
            let (label, event) = match self.resolved {
                true => (crate::locale().comment.reopen, CommentEvent::Reopen),
                false => (crate::locale().comment.resolve, CommentEvent::Resolve),
            };
            let name = format!("comment-resolve-{}", self.key);
            let button = self.tool(name, label, IconName::CircleCheck, event);
            match self.resolved {
                true => button
                    .tone(Tone::Success)
                    .look(ButtonLook::Soft)
                    .text_color(ui.colors.tone(Tone::Success).text),
                false => button,
            }
        });
        let stepper = self.position.filter(|_| active).map(|(at, of)| {
            div()
                .flex()
                .items_center()
                .gap(px(2.))
                .child(self.tool(
                    "comment-previous".into(),
                    crate::locale().comment.previous,
                    IconName::ChevronUp,
                    CommentEvent::Previous,
                ))
                .child(
                    steady(format!("{at} / {of}"), [format!("{of} / {of}")])
                        .id("comment-position")
                        .test_support()
                        .aria_label((crate::locale().comment.position)(at, of))
                        .min_w(px(24.))
                        .text_center()
                        .text_size(px(12.))
                        .line_height(px(20.))
                        .text_color(ui.colors.muted),
                )
                .child(self.tool(
                    "comment-next".into(),
                    crate::locale().comment.next,
                    IconName::ChevronDown,
                    CommentEvent::Next,
                ))
        });
        let more = self.changes(root);
        let steps = stepper.is_some();
        let acts = steps || resolve.is_some() || more.is_some();
        let tools = acts.then(|| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(2.))
                .map(|s| match steps {
                    // The buttons need the room of the time.
                    true => s.mr(px(-4.)),
                    false => s.absolute().top_0().bottom_0().right(px(-4.)),
                })
                .when(!active, |s| {
                    s.opacity(0.)
                        .group_hover(group.clone(), |s| s.opacity(1.))
                        .in_focus(|s| s.opacity(1.))
                })
                .children(stepper)
                .children(resolve)
                .children(more)
        });
        let time = (!steps).then(|| {
            self.time(root, now)
                .when(!self.plain, |s| s.ml_auto())
                .when(acts && active, |s| s.opacity(0.))
                .when(acts && !active, |s| {
                    s.group_hover(group.clone(), |s| s.opacity(0.))
                })
        });
        let open = self.send(CommentEvent::Activate);
        let hover = ui.colors.overlay_hover;
        div()
            .relative()
            .w_full()
            .min_h(px(AVATAR))
            .flex()
            .items_center()
            .gap(px(6.))
            .child(
                div()
                    .id("comment-author")
                    .role(Role::Button)
                    .aria_label(root.author.clone())
                    .tab_index(0)
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .rounded(px(4.))
                    .focus_visible(move |s| s.bg(hover))
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        open(window, cx);
                    })
                    .children(self.name(root))
                    .children(time),
            )
            .children(tools)
    }

    /// The first line of an answer.
    fn answer(&self, message: &CommentMessage, now: &ZonedDateTime) -> Div {
        let group = answer_group(message);
        let editing = self.edit.as_ref().is_some_and(|(id, _)| *id == message.id);
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .min_h(px(24.))
            .children(self.name(message))
            .child(self.time(message, now))
            .children(self.changes(message).filter(|_| !editing).map(|more| {
                div()
                    .ml_auto()
                    .when(!self.ui.touch, |s| {
                        s.opacity(0.)
                            .group_hover(group, |s| s.opacity(1.))
                            .in_focus(|s| s.opacity(1.))
                    })
                    .child(more)
            }))
    }

    /// The text of a message, with the names of people in place of their links.
    fn body(&self, message: &CommentMessage) -> (SharedString, AnyElement) {
        // Lines are only counted within a paragraph.
        let lines = |text: SharedString| match self.short && !self.active {
            true => text.replace('\n', " ").into(),
            false => text,
        };
        let people = written(&message.body);
        if people.is_empty() {
            let text = message.body.clone();
            return (text.clone(), short(lines(text)).into_any_element());
        }
        let mut text = String::with_capacity(message.body.len());
        let (mut links, mut urls, mut from) = (Vec::new(), Vec::new(), 0);
        for one in people {
            text.push_str(&message.body[from..one.range.start]);
            let start = text.len();
            text.push_str(&one.label);
            from = one.range.end;
            if one.is_safe() {
                links.push(start..text.len());
                urls.push(SharedString::from(one.url));
            }
        }
        text.push_str(&message.body[from..]);
        let ink = HighlightStyle::color(self.ui.colors.primary.into());
        let marks = links.iter().map(|range| (range.clone(), ink));
        let text = SharedString::from(text);
        let tell = self.tell.clone();
        let body = short(lines(text.clone())).marks(marks.collect::<Vec<_>>());
        let body = body.links(links, move |at, window, cx| {
            // The press is for the person, not for the card.
            cx.stop_propagation();
            tell(&CommentEvent::OpenMention(urls[at].clone()), window, cx);
        });
        (text, body.into_any_element())
    }

    /// What a message says, or the field to rewrite it in.
    fn said(&self, message: &CommentMessage, window: &mut Window, cx: &mut App) -> AnyElement {
        let (ui, busy) = (self.ui, self.busy);
        let edit = self.edit.as_ref().filter(|(id, _)| *id == message.id);
        if let Some((_, input)) = edit {
            let ready = !busy && !input.read(cx).value().trim().is_empty();
            let save = self.send(CommentEvent::SaveEdit);
            let save: Run = Rc::new(move |window, cx| {
                if ready {
                    save(window, cx);
                }
            });
            let cancel = self.send(CommentEvent::CancelEdit);
            let field = Field {
                ui,
                id: "comment-edit",
                label: crate::locale().common.edit.into(),
                input: input.clone(),
                rows: (2, 6),
                busy,
                people: self.people.clone(),
                submit: save.clone(),
                cancel: cancel.clone(),
            };
            let content = div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(field.draw(window, cx))
                .child(buttons(
                    ui.sized(ControlSize::Xs),
                    crate::locale().comment.save,
                    (false, ready, busy),
                    save,
                    cancel,
                    cx,
                ));
            return apart("comment-editing", content).into_any_element();
        }
        let (text, body) = self.body(message);
        let body = div()
            .id(SharedString::from(format!("comment-said-{}", message.id)))
            .test_support()
            .aria_label(text)
            .min_w_0()
            .text_color(ui.colors.aside())
            .when(self.short && !self.active, |s| s.line_clamp(SHORT_LINES))
            .child(body);
        if !message.edited {
            return body.into_any_element();
        }
        div()
            .flex()
            .flex_wrap()
            .items_baseline()
            .gap_x(px(4.))
            .child(body)
            .child(
                ui.note(crate::locale().comment.edited)
                    .text_color(ui.colors.muted),
            )
            .into_any_element()
    }

    /// Where the discussion is answered: one line until it is used.
    fn composer(
        &self,
        input: &Entity<TextareaState>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (ui, busy) = (self.ui, self.busy);
        let written = !input.read(cx).value().trim().is_empty();
        let used = written || busy || input.focus_handle(cx).contains_focused(window, cx);
        let ready = written && !busy;
        let reply = self.send(CommentEvent::Reply);
        let reply: Run = Rc::new(move |window, cx| {
            if ready {
                reply(window, cx);
            }
        });
        let cancel = self.send(CommentEvent::CancelReply);
        let field = Field {
            ui,
            id: "comment-reply",
            label: crate::locale().comment.reply.into(),
            input: input.clone(),
            rows: (1, 4),
            busy,
            people: self.people.clone(),
            submit: reply.clone(),
            cancel: cancel.clone(),
        };
        let content = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(field.draw(window, cx))
            .when(used, |s| {
                s.child(buttons(
                    ui.sized(ControlSize::Xs),
                    crate::locale().comment.reply,
                    (true, ready, busy),
                    reply,
                    cancel,
                    cx,
                ))
            });
        apart("comment-reply-box", content).into_any_element()
    }
}

/// What the pointer is on to show what can be done to an answer.
fn answer_group(message: &CommentMessage) -> SharedString {
    format!("comment-answer-{}", message.id).into()
}

/// Something inside a card whose presses are not for the card.
fn apart(id: impl Into<ElementId>, content: impl IntoElement) -> Stateful<Div> {
    div()
        .id(id)
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(content)
}

impl RenderOnce for CommentThread {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (ui, colors, active, plain) = (self.ui, self.ui.colors, self.active, self.plain);
        let group = SharedString::from(format!("comment-group-{}", self.key));
        let now = ZonedDateTime::now();
        let Some(root) = self.messages.first() else {
            return div().into_any_element();
        };
        // Text of a plain row starts under the name.
        let inset = px(if plain { AVATAR + 6. } else { 0. });
        let mut said = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(self.said(root, window, cx));
        let answers = self.messages.len() - 1;
        for message in self.messages.iter().skip(1).filter(|_| active) {
            said = said.child(
                div()
                    .group(answer_group(message))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .pt(px(6.))
                    .border_t_1()
                    .border_color(colors.rule())
                    .child(self.answer(message, &now))
                    .child(self.said(message, window, cx)),
            );
        }
        let passage = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .children(self.about.as_ref().map(|about| {
                quote(ui, about)
                    .id(SharedString::from(format!("comment-quote-{}", self.key)))
                    .when(*about != CommentQuote::Unavailable, |s| s.cursor_pointer())
            }))
            .child(match self.short && active {
                true => div()
                    .id(SharedString::from(format!("comment-messages-{}", self.key)))
                    .test_support()
                    .max_h(px(MESSAGES))
                    .overflow_y_scroll()
                    .child(said.pl(inset))
                    .into_any_element(),
                false => said.pl(inset).into_any_element(),
            });
        let show = self.send(CommentEvent::Activate);
        let count = (answers > 0 && !active).then(|| {
            div().pl(inset).flex().child(
                ui.sized(ControlSize::Xs)
                    .button(
                        SharedString::from(format!("comment-answers-{}", self.key)),
                        (crate::locale().comment.replies)(answers),
                        ButtonKind::Ghost,
                    )
                    .text_color(colors.muted)
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        show(window, cx);
                    }),
            )
        });
        let resolved = self.resolved.then(|| {
            div()
                .pl(inset)
                .flex()
                .items_center()
                .gap(px(4.))
                .text_size(px(12.))
                .line_height(px(20.))
                .text_color(colors.tone(Tone::Success).text)
                .child(Icon::new(IconName::CircleCheck).with_size(px(12.)))
                .child(crate::locale().comment.resolved)
        });
        let written = self
            .reply
            .as_ref()
            .is_some_and(|reply| !reply.read(cx).value().trim().is_empty());
        let composer = self
            .reply
            .clone()
            .filter(|_| !self.resolved && (active || written))
            .map(|reply| div().pl(inset).child(self.composer(&reply, window, cx)));
        let activate = self.send(CommentEvent::Activate);
        let [rest, hovered, chosen] = edges(ui);
        let name = (crate::locale().comment.by)(&root.author);
        div()
            .id(SharedString::from(format!("comment-{}", self.key)))
            .test_support()
            .role(Role::Article)
            .aria_label(name)
            .group(group.clone())
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(8.))
            .px(px(12.))
            .py(px(8.))
            .rounded(px(6.))
            .border_1()
            .text_size(px(13.))
            .line_height(px(21.))
            .map(|s| match plain {
                true => s
                    .border_color(transparent_black())
                    .when(active, |s| s.bg(colors.overlay_hover))
                    .hover(|s| s.bg(colors.overlay_hover)),
                false => s
                    .bg(if self.resolved {
                        colors.subtle
                    } else {
                        colors.choice.page
                    })
                    .shadow(colors.raised())
                    .border_color(if active { chosen } else { rest })
                    .when(!active, |s| s.hover(move |s| s.border_color(hovered))),
            })
            .when(!active, |s| s.cursor_pointer())
            .on_click(move |_, window, cx| activate(window, cx))
            .child(self.header(root, &now, &group))
            .child(div().child(passage).children(count).children(resolved))
            .children(composer)
            .into_any_element()
    }
}
