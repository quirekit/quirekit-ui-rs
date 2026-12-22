use super::watch;
use crate::{ChatColors, ChatControls};
use gpui_kit::{
    Anchor, AnyElement, App, ClipboardEntry, ClipboardItem, Context, Entity, EventEmitter,
    ExternalPaths, Focusable, FontWeight, Image, MouseButton, Role, ScrollHandle, SharedString,
    Subscription, Task, TestSupportExt, Window, anchored,
    component::input::{
        Enter, Escape, InlineToken, InputContent, InputEvent, MoveDown, MoveUp, Textarea,
        TextareaState,
    },
    deferred, div, point,
    prelude::*,
    px,
};
use quirekit_ui::{
    AttachmentAction, AttachmentItem, AttachmentsLayout, ButtonKind, ControlSize, Controls,
    IconName, internal::step, setters,
};
use std::{ops::Range, path::PathBuf, rc::Rc, sync::Arc};

/// A query longer than this is ordinary text.
const LONGEST: usize = 64;

/// What has been written and not sent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft {
    pub text: SharedString,
    /// In the order of the text.
    pub mentions: Vec<Mention>,
}

/// A piece of the text that stands for something, such as a document or a command.
#[derive(Clone, Debug, PartialEq)]
pub struct Mention {
    /// Its bytes in the text, with the sign that started it.
    pub range: Range<usize>,
    pub id: SharedString,
}

/// Something to mention. `name` follows the sign in the text.
#[derive(Clone, Debug)]
pub struct Candidate {
    pub id: SharedString,
    pub name: SharedString,
    pub note: Option<SharedString>,
    pub icon: Option<IconName>,
    pub disabled: bool,
}

impl Candidate {
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            note: None,
            icon: None,
            disabled: false,
        }
    }

    setters! {
        maybe note: SharedString;
        some icon: IconName;
        value disabled: bool;
    }
}

/// A file or an image the reader pasted or dropped.
#[derive(Clone, Debug)]
pub enum Incoming {
    File(PathBuf),
    Image(Arc<Image>),
}

#[derive(Clone, Debug)]
pub enum ComposerEvent {
    Change,
    /// Send this. The text stays until the host clears it.
    Submit(Draft),
    /// Stop the answer that is arriving.
    Stop,
    /// Attach these.
    Files(Vec<Incoming>),
    Attachment {
        id: SharedString,
        act: AttachmentAction,
    },
}

/// `@` or `/` and what has been typed after it.
#[derive(Clone, Debug, PartialEq)]
struct Query {
    sign: char,
    text: String,
    range: Range<usize>,
}

/// The query that ends at `cursor`, if the text there is one.
fn query(text: &str, cursor: usize, signs: &str) -> Option<Query> {
    let before = text.get(..cursor)?;
    let start = before
        .char_indices()
        .rev()
        .find(|(_, c)| c.is_whitespace())
        .map_or(0, |(at, c)| at + c.len_utf8());
    let word = &before[start..];
    let sign = word.chars().next().filter(|sign| signs.contains(*sign))?;
    let rest = &word[sign.len_utf8()..];
    let plain = !rest.contains(['@', '/']) && rest.chars().count() <= LONGEST;
    plain.then(|| Query {
        sign,
        text: rest.to_owned(),
        range: start..cursor,
    })
}

type Complete = Rc<dyn Fn(char, &str, &mut App) -> Task<Vec<Candidate>>>;

/// The box to write a message in. It keeps the draft; the host decides what sending means.
pub struct Composer {
    input: Entity<TextareaState>,
    label: SharedString,
    attachments: Vec<AttachmentItem>,
    busy: bool,
    disabled: bool,
    blocked: bool,
    signs: String,
    complete: Option<Complete>,
    query: Option<Query>,
    found: Vec<Candidate>,
    at: Option<usize>,
    scroll: ScrollHandle,
    search: Option<Task<()>>,
    _events: Subscription,
}

impl EventEmitter<ComposerEvent> for Composer {}

impl Focusable for Composer {
    fn focus_handle(&self, cx: &App) -> gpui_kit::FocusHandle {
        self.input.focus_handle(cx)
    }
}

impl Composer {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 8)
                .submit_on_enter(true)
                .placeholder("输入消息…")
        });
        let events = cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
            InputEvent::Change => {
                this.ask(cx);
                cx.emit(ComposerEvent::Change);
                cx.notify();
            }
            InputEvent::PressEnter { shift: false, .. } => this.submit(window, cx),
            InputEvent::Focus | InputEvent::Blur => cx.notify(),
            InputEvent::PressEnter { .. } => {}
        });
        Self {
            input,
            label: "输入消息".into(),
            attachments: Vec::new(),
            busy: false,
            disabled: false,
            blocked: false,
            signs: String::new(),
            complete: None,
            query: None,
            found: Vec::new(),
            at: None,
            scroll: ScrollHandle::new(),
            search: None,
            _events: events,
        }
    }

    /// Offers candidates after any of `signs`, such as `@/`. `find` gets the sign and the text
    /// after it. A result that arrives too late is dropped.
    pub fn complete(
        mut self,
        signs: &str,
        find: impl Fn(char, &str, &mut App) -> Task<Vec<Candidate>> + 'static,
    ) -> Self {
        signs.clone_into(&mut self.signs);
        self.complete = Some(Rc::new(find));
        self
    }

    /// The height in lines when empty and at most.
    pub fn set_rows(&mut self, least: usize, most: usize, cx: &mut Context<Self>) {
        self.input
            .update(cx, |input, cx| input.set_auto_grow(least, most, cx));
    }

    pub fn set_placeholder(
        &mut self,
        text: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.input
            .update(cx, |input, cx| input.set_placeholder(text, window, cx));
    }

    /// An answer is arriving: the button stops it and Enter starts a new line.
    pub fn set_busy(&mut self, busy: bool, cx: &mut Context<Self>) {
        self.busy = busy;
        self.follow_enter(cx);
    }

    /// Nothing can be written.
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        self.disabled = disabled;
        cx.notify();
    }

    /// The draft can be written but not sent, such as while a file is uploading.
    pub fn set_blocked(&mut self, blocked: bool, cx: &mut Context<Self>) {
        self.blocked = blocked;
        self.follow_enter(cx);
    }

    fn follow_enter(&mut self, cx: &mut Context<Self>) {
        let sends = !self.busy && !self.blocked;
        self.input
            .update(cx, |input, cx| input.set_submit_on_enter(sends, cx));
        cx.notify();
    }

    /// The field the text is written in.
    pub fn input(&self) -> &Entity<TextareaState> {
        &self.input
    }

    pub fn attachments(&self) -> &[AttachmentItem] {
        &self.attachments
    }

    pub fn set_attachments(&mut self, attachments: Vec<AttachmentItem>, cx: &mut Context<Self>) {
        self.attachments = attachments;
        cx.notify();
    }

    pub fn draft(&self, cx: &App) -> Draft {
        let input = self.input.read(cx);
        let mentions = input.tokens().iter().map(|span| Mention {
            range: span.range(),
            id: span.token().id().clone(),
        });
        Draft {
            text: input.value(),
            mentions: mentions.collect(),
        }
    }

    /// Replaces the text, such as with an earlier message to send again. Mentions that do not
    /// fit the text are left as text.
    pub fn set_draft(&mut self, draft: Draft, window: &mut Window, cx: &mut Context<Self>) {
        let mut content = InputContent::new(draft.text.clone());
        for mention in &draft.mentions {
            let Some(text) = draft.text.get(mention.range.clone()) else {
                continue;
            };
            let token = InlineToken::new(mention.id.clone(), text.to_owned());
            if let Ok(with) = content.clone().with_token(mention.range.clone(), token) {
                content = with;
            }
        }
        self.input.update(cx, |input, cx| {
            input.set_value(content, window, cx);
            let end = input.value().len();
            input.set_selected_range(end..end, cx);
        });
        self.close(cx);
    }

    /// Empties the text and the attachments.
    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.attachments.clear();
        self.set_draft(Draft::default(), window, cx);
    }

    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| input.focus(window, cx));
    }

    /// Types `sign` at the caret, as a button for mentions does.
    pub fn start_mention(&mut self, sign: char, window: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| {
            let before = input.value()[..input.cursor()].chars().next_back();
            let space = before.is_some_and(|c| !c.is_whitespace());
            input.focus(window, cx);
            let text = if space {
                format!(" {sign}")
            } else {
                sign.into()
            };
            input.insert(text, window, cx);
        });
    }

    fn can_submit(&self, cx: &App) -> bool {
        let written = !self.input.read(cx).value().trim().is_empty();
        !(self.disabled || self.busy || self.blocked) && (written || !self.attachments.is_empty())
    }

    fn submit(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        // The return key that ends a composition belongs to the input method.
        if self.can_submit(cx) && !self.input.read(cx).is_composing() {
            let draft = self.draft(cx);
            cx.emit(ComposerEvent::Submit(draft));
        }
    }

    /// Looks for candidates for what is typed now.
    fn ask(&mut self, cx: &mut Context<Self>) {
        let Some(complete) = self.complete.clone() else {
            return;
        };
        let input = self.input.read(cx);
        let cursor = input.cursor();
        let next = match input.is_composing() || !input.selected_range().is_empty() {
            true => None,
            false => query(&input.value(), cursor, &self.signs),
        };
        // A mention already made is not a query.
        let made = input.tokens().iter().any(|span| {
            let range = span.range();
            range.start < cursor && cursor <= range.end
        });
        let next = next.filter(|_| !made);
        if next == self.query {
            return;
        }
        let Some(query) = next else {
            self.close(cx);
            return;
        };
        if self.query.as_ref().is_none_or(|old| old.sign != query.sign) {
            self.found.clear();
            self.at = None;
        }
        let search = complete(query.sign, &query.text, cx);
        self.query = Some(query);
        self.search = Some(cx.spawn(async move |this, cx| {
            let found = search.await;
            let _ = this.update(cx, |this, cx| {
                this.found = found;
                this.at = None;
                this.move_to(true, cx);
                this.search = None;
            });
        }));
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.query = None;
        self.search = None;
        self.found.clear();
        self.at = None;
        cx.notify();
    }

    fn is_open(&self) -> bool {
        self.query.is_some() && !self.found.is_empty()
    }

    fn move_to(&mut self, forward: bool, cx: &mut Context<Self>) {
        let rows: Vec<_> = self.found.iter().map(|it| !it.disabled).collect();
        self.at = step(&rows, self.at, forward);
        if let Some(at) = self.at {
            self.scroll.scroll_to_item(at);
        }
        cx.notify();
    }

    fn choose(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(query), Some(found)) = (self.query.clone(), self.found.get(at).cloned()) else {
            return;
        };
        if found.disabled {
            return;
        }
        let token = InlineToken::new(found.id, format!("{}{}", query.sign, found.name));
        self.input.update(cx, |input, cx| {
            let range = query.range;
            let start = range.start;
            let length = token.text().len();
            if input
                .replace_range_with_token(range, token, window, cx)
                .is_ok()
            {
                let end = start + length;
                input.set_selected_range(end..end, cx);
                if !input.value()[end..].starts_with(char::is_whitespace) {
                    input.insert(" ", window, cx);
                }
            }
        });
        self.close(cx);
    }

    /// Takes files and pictures from the clipboard. Text is left to the input.
    fn paste(&mut self, item: &ClipboardItem, cx: &mut Context<Self>) -> bool {
        let mut files = Vec::new();
        let mut images = Vec::new();
        for entry in item.entries() {
            match entry {
                ClipboardEntry::ExternalPaths(paths) => {
                    files.extend(paths.paths().iter().cloned().map(Incoming::File));
                }
                ClipboardEntry::Image(image) => {
                    images.push(Incoming::Image(Arc::new(image.clone())));
                }
                ClipboardEntry::String(_) => {}
            }
        }
        // A document copied as text often carries a picture of itself.
        if files.is_empty() && item.text().is_none_or(|text| text.trim().is_empty()) {
            files = images;
        }
        let any = !files.is_empty();
        if any {
            cx.emit(ComposerEvent::Files(files));
        }
        any
    }
}

/// The face of the box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComposerLook {
    #[default]
    Outline,
    /// Lifted off the page, for the box below a conversation.
    Raised,
    /// Filled, without an edge.
    Soft,
}

/// Shows a [`Composer`].
#[derive(IntoElement)]
pub struct ComposerView {
    ui: Controls,
    composer: Entity<Composer>,
    look: ComposerLook,
    inline: bool,
    compact: bool,
    send: Option<SharedString>,
    header: Vec<AnyElement>,
    tools: Vec<AnyElement>,
    actions: Vec<AnyElement>,
    footer: Option<AnyElement>,
}

impl ComposerView {
    pub(crate) fn new(ui: Controls, composer: Entity<Composer>) -> Self {
        Self {
            ui,
            composer,
            look: ComposerLook::default(),
            inline: false,
            compact: false,
            send: None,
            header: Vec::new(),
            tools: Vec::new(),
            actions: Vec::new(),
            footer: None,
        }
    }
}

impl ComposerView {
    setters! {
        value look: ComposerLook;
        /// One line with everything beside the text.
        flag inline;
        /// Less space around the text, for a narrow panel.
        flag compact;
        /// Send with a button that says this instead of an arrow.
        maybe send: SharedString;
    }

    /// Something above the text, such as a quoted message.
    pub fn header(mut self, element: impl IntoElement) -> Self {
        self.header.push(element.into_any_element());
        self
    }

    /// A control at the leading end of the bar, such as for attaching files.
    pub fn tool(mut self, element: impl IntoElement) -> Self {
        self.tools.push(element.into_any_element());
        self
    }

    /// A control before the button that sends.
    pub fn action(mut self, element: impl IntoElement) -> Self {
        self.actions.push(element.into_any_element());
        self
    }

    /// A note below the box.
    pub fn footer(mut self, element: impl IntoElement) -> Self {
        self.footer = Some(element.into_any_element());
        self
    }
}

fn candidates(
    ui: Controls,
    composer: &Entity<Composer>,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let colors = ui.colors();
    let state = composer.read(cx);
    if !state.is_open() || !state.focus_handle(cx).is_focused(window) {
        return None;
    }
    let range = state.query.as_ref()?.range.clone();
    let place = state.input.read(cx).range_to_bounds(&range)?;
    let rows = state.found.iter().enumerate().map(|(at, it)| {
        let on = state.at == Some(at);
        let (choose, over) = (composer.clone(), composer.clone());
        div()
            .id(("candidate", at))
            .test_support()
            .role(Role::ListBoxOption)
            .aria_selected(on)
            .aria_label(it.name.clone())
            .flex()
            .flex_none()
            .items_center()
            .gap(px(6.))
            .px(px(6.))
            .py(px(4.))
            .rounded(px(4.))
            .when(on, |s| s.bg(colors.overlay_hover))
            .when(it.disabled, |s| {
                s.text_color(colors.choice.disabled_text)
                    .cursor_not_allowed()
            })
            .when(!it.disabled, |s| {
                s.cursor_pointer()
                    .on_mouse_move(move |_, _, cx| {
                        if over.read(cx).at != Some(at) {
                            over.update(cx, |it, cx| {
                                it.at = Some(at);
                                cx.notify();
                            });
                        }
                    })
                    .on_click(move |_, window, cx| {
                        choose.update(cx, |it, cx| it.choose(at, window, cx));
                    })
            })
            .children(it.icon.map(super::actions::mark))
            .child(div().min_w_0().truncate().child(it.name.clone()))
            .children(it.note.clone().map(|note| {
                super::small(false)
                    .ml_auto()
                    .pl(px(12.))
                    .min_w_0()
                    .truncate()
                    .text_color(colors.third())
                    .child(note)
            }))
    });
    let panel = ui
        .overlay()
        .id("candidates")
        .test_support()
        .role(Role::ListBox)
        .aria_label("引用与指令候选")
        // A press must not take the focus from the text.
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
        })
        .occlude()
        .flex()
        .flex_col()
        .w(px(320.))
        .max_h(px(256.))
        .overflow_y_scroll()
        .track_scroll(&state.scroll)
        .p(px(4.))
        .rounded(px(12.))
        .text_size(px(14.))
        .line_height(px(22.))
        .children(rows);
    let above = point(place.left() - px(10.), place.top() - px(6.));
    Some(
        deferred(
            anchored()
                .position(above)
                .anchor(Anchor::BottomLeft)
                .snap_to_window_with_margin(px(8.))
                .child(panel),
        )
        .with_priority(1)
        .into_any_element(),
    )
}

impl RenderOnce for ComposerView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (ui, inline, compact) = (self.ui, self.inline, self.compact);
        let colors = ui.colors();
        let composer = self.composer;
        watch(&composer, window, cx);
        let popup = candidates(ui, &composer, window, cx);
        let state = composer.read(cx);
        let focused = state.focus_handle(cx).is_focused(window);
        let (disabled, busy, ready) = (state.disabled, state.busy, state.can_submit(cx));
        let input = state.input.clone();

        let pasted = composer.clone();
        let text = Textarea::new(&input)
            .appearance(false)
            .bordered(false)
            .disabled(disabled)
            .aria_label(state.label.clone())
            .token(move |token, _, _| ui.token_chip(token))
            .on_paste(move |item, _, cx| pasted.update(cx, |it, cx| it.paste(item, cx)))
            .p_0()
            .text_size(px(14.))
            .line_height(px(22.));
        let text = div()
            .min_w_0()
            .when(inline, |s| s.flex_1())
            .when(!inline, |s| s.w_full())
            .child(text);

        let pressed = composer.clone();
        let size = match inline || compact {
            true => ControlSize::Sm,
            false => ControlSize::Md,
        };
        let send = match self.send.filter(|_| !busy) {
            Some(label) => ui.sized(size).button("send", label, ButtonKind::Primary),
            None => ui.sized(size).send_button("send", busy),
        };
        let send = send
            .disabled(!busy && !ready)
            .on_click(move |_, window, cx| {
                pressed.update(cx, |it, cx| match it.busy {
                    true => cx.emit(ComposerEvent::Stop),
                    false => it.submit(window, cx),
                });
            });

        let files = (!state.attachments.is_empty()).then(|| {
            let composer = composer.clone();
            // The files are not part of the text around them.
            div().w_full().cursor_default().child(
                ui.attachments(
                    "attachments",
                    state.attachments.clone(),
                    move |id, act, _, cx| {
                        let id = id.clone();
                        composer.update(cx, |_, cx| cx.emit(ComposerEvent::Attachment { id, act }));
                    },
                )
                .layout(AttachmentsLayout::Strip),
            )
        });

        let edge = match (self.look, focused) {
            (_, true) if compact || self.look == ComposerLook::Raised => colors.choice.strong,
            (_, true) => colors.accent,
            (ComposerLook::Soft, false) => gpui_kit::transparent_black().into(),
            (_, false) => colors.outline,
        };
        let face = match (disabled, self.look) {
            (true, _) => colors.choice.disabled_surface,
            (_, ComposerLook::Soft) => colors.bubble(),
            _ => colors.choice.page,
        };
        let (wide, high) = match (inline, compact) {
            (true, _) => (6., 6.),
            (_, true) => (12., 6.),
            _ => (12., 12.),
        };
        let (dropped, up, down, enter, escape) = (
            composer.clone(),
            composer.clone(),
            composer.clone(),
            composer.clone(),
            composer.clone(),
        );
        let walk = |composer: Entity<Composer>, forward: bool, cx: &mut App| {
            if composer.read(cx).is_open() {
                cx.stop_propagation();
                composer.update(cx, |it, cx| it.move_to(forward, cx));
            }
        };
        let row = |gap: f32| div().flex().flex_none().items_center().gap(px(gap));
        let frame = div()
            .id("composer")
            .test_support()
            .relative()
            .w_full()
            .px(px(wide))
            .py(px(high))
            .flex()
            .rounded(px(12.))
            .border_1()
            .border_color(edge)
            .bg(face)
            .text_color(colors.text)
            .when(self.look == ComposerLook::Raised, |s| {
                s.shadow(colors.floating())
            })
            .when(disabled, |s| s.cursor_not_allowed())
            .when(!disabled, |s| {
                s.cursor_text()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        // After the press has been handled, which would take the focus away.
                        let input = input.clone();
                        window.defer(cx, move |window, cx| {
                            input.update(cx, |input, cx| input.focus(window, cx));
                        });
                    })
                    .drag_over::<ExternalPaths>(move |s, _, _, _| s.border_color(colors.primary))
                    .on_drop::<ExternalPaths>(move |paths, _, cx| {
                        let files = paths.paths().iter().cloned().map(Incoming::File);
                        let files = files.collect();
                        dropped.update(cx, |_, cx| cx.emit(ComposerEvent::Files(files)));
                    })
            })
            .capture_action(move |_: &MoveUp, _, cx| walk(up.clone(), false, cx))
            .capture_action(move |_: &MoveDown, _, cx| walk(down.clone(), true, cx))
            .capture_action(move |action: &Enter, window, cx| {
                let state = enter.read(cx);
                let at = state.at.filter(|_| state.is_open() && !action.shift);
                if let Some(at) = at
                    && !state.input.read(cx).is_composing()
                {
                    cx.stop_propagation();
                    enter.update(cx, |it, cx| it.choose(at, window, cx));
                }
            })
            .capture_action(move |_: &Escape, _, cx| {
                let state = escape.read(cx);
                if state.input.read(cx).is_composing() {
                    return;
                }
                if state.is_open() {
                    cx.stop_propagation();
                    escape.update(cx, |it, cx| {
                        // The query stays, so it opens again only once it changes.
                        let query = it.query.clone();
                        it.close(cx);
                        it.query = query;
                    });
                } else if state.busy {
                    cx.stop_propagation();
                    escape.update(cx, |_, cx| cx.emit(ComposerEvent::Stop));
                }
            })
            .children(popup);
        // Presses on the controls keep to themselves.
        let calm = |s: gpui_kit::Div| {
            s.cursor_default()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        };
        let tools = (!self.tools.is_empty()).then(|| calm(row(4.)).children(self.tools));
        let ends = calm(row(4.)).children(self.actions).child(send);
        let frame = if inline {
            frame
                .items_center()
                .gap(px(4.))
                .children(files)
                .children(tools)
                .child(text)
                .child(ends)
        } else {
            frame
                .flex_col()
                .gap(px(6.))
                .children(self.header)
                .children(files)
                .child(text)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(4.))
                        .child(tools.unwrap_or_else(|| row(4.)))
                        .child(ends),
                )
        };
        div()
            .w_full()
            .max_w(px(768.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(frame)
            .children(self.footer.map(|footer| {
                super::small(false)
                    .px(px(6.))
                    .font_weight(FontWeight::NORMAL)
                    .text_color(colors.second())
                    .child(footer)
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::query;

    #[test]
    fn a_query_is_the_word_before_the_caret() {
        let find = |text: &str| query(text, text.len(), "@/").map(|it| (it.sign, it.text));
        assert_eq!(find("看看 @报告"), Some(('@', "报告".into())));
        assert_eq!(find("/"), Some(('/', String::new())));
        assert_eq!(find("a@b"), None);
        assert_eq!(find("/usr/bin"), None);
        assert_eq!(find("@报告 "), None);
        assert_eq!(find(&format!("@{}", "长".repeat(65))), None);
        let inside = query("@报告 后面", 4, "@").unwrap();
        assert_eq!((inside.text.as_str(), inside.range), ("报", 0..4));
        assert_eq!(query("/改写", 7, "@"), None);
    }
}
