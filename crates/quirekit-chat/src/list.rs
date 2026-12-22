use super::{ChatEvent, Emit, Keep, Message, Part};
use crate::{ChatColors, ChatControls};
use gpui_kit::{
    AnyElement, App, Bounds, Context, Entity, EventEmitter, FollowMode, ListAlignment, ListOffset,
    ListState, Pixels, Role, SharedString, Subscription, TestSupportExt, Window,
    base::ScrollBounce, component::scroll::ScrollableElement, div, list, prelude::*, px,
};
use quirekit_ui::{ButtonKind, ControlSize, Controls, IconName};
use std::{cell::Cell, collections::HashMap, ops::Range, rc::Rc};

/// Laid out beyond each edge of the view.
const OVERDRAW: f32 = 400.;
/// What a message counts for in the scroll bar until it has been laid out.
const GUESS: f32 = 160.;
/// Messages on each side of the visible ones that keep their layout.
const NEAR: usize = 8;
/// Between messages, and around all of them.
const GAP: f32 = 24.;
const EDGE: f32 = 16.;
/// Width of the content without its margins.
const WIDTH: f32 = 768.;

/// Whether there are messages before the first one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum History {
    #[default]
    Complete,
    /// Offer a button that asks for them.
    More,
    Loading,
}

struct Held {
    message: SharedString,
    space: Pixels,
    /// Whether a frame has shown the space, which also laid out what is above.
    drawn: bool,
}

/// A conversation and how it is being read. Show it with [`Controls::message_list`].
///
/// Only messages near the view keep their layout and images.
pub struct MessageList {
    messages: Vec<Rc<Message>>,
    /// Row 0 is the space above the first message, with the button for earlier ones.
    rows: ListState,
    history: History,
    empty: SharedString,
    kept: HashMap<SharedString, (Entity<Keep>, Subscription)>,
    /// Messages drawn since the last look.
    drawn: Rc<Cell<Option<(usize, usize)>>>,
    /// Rows have been added that still count for nothing in the scroll bar.
    unmeasured: bool,
    width: Pixels,
    /// Space above a message that keeps it in place until what is above it has been laid out.
    held: Option<Held>,
    reported: bool,
    /// Whether the newest message is far enough away to offer the way back.
    away: bool,
    controls: Option<Controls>,
}

impl EventEmitter<ChatEvent> for MessageList {}

impl MessageList {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let rows = ListState::new(1, ListAlignment::Top, px(OVERDRAW));
        rows.set_follow_mode(FollowMode::Tail);
        let this = cx.weak_entity();
        rows.set_scroll_handler(move |_, _, cx| {
            let this = this.clone();
            // The list is in use while it reports.
            cx.defer(move |cx| {
                let _ = this.update(cx, Self::look);
            });
        });
        Self {
            messages: Vec::new(),
            rows,
            history: History::Complete,
            empty: "暂无消息".into(),
            kept: HashMap::new(),
            drawn: Rc::default(),
            unmeasured: false,
            width: px(0.),
            held: None,
            reported: true,
            away: false,
            controls: None,
        }
    }

    pub fn messages(&self) -> &[Rc<Message>] {
        &self.messages
    }

    /// Shows another conversation from its end.
    pub fn set(&mut self, messages: Vec<Message>, cx: &mut Context<Self>) {
        self.messages = messages.into_iter().map(Rc::new).collect();
        self.kept.clear();
        self.held = None;
        self.rows.reset(self.messages.len() + 1);
        self.rows.set_follow_mode(FollowMode::Tail);
        self.unmeasured = true;
        self.look(cx);
        cx.notify();
    }

    /// Adds a message at the end.
    pub fn push(&mut self, message: Message, cx: &mut Context<Self>) {
        let end = self.messages.len() + 1;
        self.messages.push(Rc::new(message));
        self.rows.splice(end..end, 1);
        // The row before it is no longer the last one.
        self.rows.remeasure_items(end - 1..end);
        self.unmeasured = true;
        cx.notify();
    }

    /// Adds earlier messages. What is in view stays where it is.
    pub fn prepend(&mut self, messages: Vec<Message>, cx: &mut Context<Self>) {
        let count = messages.len();
        if count == 0 {
            return;
        }
        let top = self.rows.logical_scroll_top();
        let first = self.messages.first().map(|message| message.id.clone());
        let head = self.rows.bounds_for_item(0).map(|row| row.size.height);
        self.messages
            .splice(0..0, messages.into_iter().map(Rc::new));
        self.rows.splice(1..1, count);
        if let (0, Some(first), Some(head), false) =
            (top.item_ix, first, head, self.rows.is_following_tail())
        {
            // The row at the top of the view stays the first, so it cannot hold the place.
            self.rows.scroll_to(ListOffset {
                item_ix: count + 1,
                offset_in_item: px(0.),
            });
            self.held = Some(Held {
                message: first,
                space: head - top.offset_in_item,
                drawn: false,
            });
        }
        self.unmeasured = true;
        cx.notify();
    }

    /// Changes one message. Returns whether it was found.
    pub fn update(
        &mut self,
        id: &str,
        change: impl FnOnce(&mut Message),
        cx: &mut Context<Self>,
    ) -> bool {
        // What changes is mostly at the end.
        let Some(at) = self.messages.iter().rposition(|it| it.id.as_ref() == id) else {
            return false;
        };
        change(Rc::make_mut(&mut self.messages[at]));
        self.rows.remeasure_items(at + 1..at + 2);
        cx.notify();
        true
    }

    /// Changes one part, a step of a process with `process/step`.
    pub fn update_part(
        &mut self,
        message: &str,
        part: &str,
        change: impl FnOnce(&mut Part),
        cx: &mut Context<Self>,
    ) -> bool {
        let mut found = false;
        let run = |message: &mut Message| {
            if let Some(part) = message.part_mut(part) {
                change(part);
                found = true;
            }
        };
        self.update(message, run, cx);
        found
    }

    /// Adds text that has arrived to a text or a reasoning.
    pub fn append(
        &mut self,
        message: &str,
        part: &str,
        chunk: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        self.update_part(message, part, |part| part.append(chunk), cx)
    }

    /// Removes messages, such as those after one that is asked again.
    pub fn remove(&mut self, range: Range<usize>, cx: &mut Context<Self>) {
        for message in self.messages.drain(range.clone()) {
            self.kept.remove(&message.id);
        }
        self.rows.splice(range.start + 1..range.end + 1, 0);
        self.rows.remeasure_items(range.start..range.start + 1);
        cx.notify();
    }

    pub fn set_history(&mut self, history: History, cx: &mut Context<Self>) {
        if self.history != history {
            self.history = history;
            self.rows.remeasure_items(0..1);
            cx.notify();
        }
    }

    /// The text shown when there are no messages.
    pub fn set_empty(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.empty = text.into();
        cx.notify();
    }

    /// Whether new content keeps the end in view.
    pub fn is_following(&self) -> bool {
        self.rows.is_following_tail()
    }

    pub fn scroll_to_latest(&mut self, cx: &mut Context<Self>) {
        self.rows.set_follow_mode(FollowMode::Tail);
        self.rows.scroll_to_end();
        self.look(cx);
        cx.notify();
    }

    /// Brings a message to the top of the view. Returns whether it was found.
    pub fn scroll_to(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        let Some(at) = self.messages.iter().position(|it| it.id.as_ref() == id) else {
            return false;
        };
        self.rows.pause_following_tail();
        self.rows.scroll_to(ListOffset {
            item_ix: at + 1,
            offset_in_item: px(0.),
        });
        cx.notify();
        true
    }

    /// How many messages hold a layout, for tests.
    #[doc(hidden)]
    pub fn kept(&self, cx: &App) -> usize {
        let keeps = self.kept.values();
        keeps
            .filter(|(keep, _)| keep.read(cx).laid_out() > 0)
            .count()
    }

    /// Where a message is in the window, once it has been laid out.
    pub fn bounds(&self, id: &str) -> Option<Bounds<Pixels>> {
        let at = self.messages.iter().position(|it| it.id.as_ref() == id)?;
        self.rows.bounds_for_item(at + 1)
    }

    /// Reports whether the end is followed, and draws again when the way back appears or goes.
    fn look(&mut self, cx: &mut Context<Self>) {
        let following = self.rows.is_following_tail();
        if self.reported != following {
            self.reported = following;
            cx.emit(ChatEvent::Following(following));
        }
        let left =
            self.rows.max_offset_for_scrollbar().y + self.rows.scroll_px_offset_for_scrollbar().y;
        let away = !following && left > px(66.);
        if self.away != away {
            self.away = away;
            cx.notify();
        }
    }

    /// Lets go of what messages far from the view keep.
    fn prune(&mut self, cx: &mut Context<Self>) {
        let Some((first, last)) = self.drawn.take() else {
            return;
        };
        let near = first.saturating_sub(NEAR)..last + NEAR + 1;
        if self.kept.len() <= near.len() {
            return;
        }
        let near = near.start.min(self.messages.len())..near.end.min(self.messages.len());
        let near: std::collections::HashSet<_> =
            self.messages[near].iter().map(|it| it.id.clone()).collect();
        self.kept
            .retain(|id, (keep, _)| near.contains(id) || keep.update(cx, |keep, cx| keep.rest(cx)));
    }

    /// What has to wait until the rows have been laid out.
    fn settle(&mut self, cx: &mut Context<Self>) {
        let width = self.rows.viewport_bounds().size.width;
        if width <= px(0.) {
            return;
        }
        // Another width makes the list forget every height.
        if self.unmeasured || self.width != width {
            (self.unmeasured, self.width) = (false, width);
            let _ = self.rows.clone().with_uniform_item_height(px(GUESS));
            cx.notify();
        }
        if let Some(held) = self.held.take_if(|held| held.drawn) {
            let at = self.messages.iter().position(|it| it.id == held.message);
            if let Some(at) = at {
                self.rows.remeasure_items(at + 1..at + 2);
                self.rows.scroll_by(-held.space);
            }
            cx.notify();
        }
        self.look(cx);
    }

    fn keep(&mut self, id: &SharedString, cx: &mut Context<Self>) -> Entity<Keep> {
        let (keep, _) = self.kept.entry(id.clone()).or_insert_with(|| {
            let keep = cx.new(|_| Keep::default());
            let watch = cx.observe(&keep, |_, _, cx| cx.notify());
            (keep, watch)
        });
        keep.clone()
    }

    fn head(&self, ui: Controls, cx: &mut Context<Self>) -> AnyElement {
        let loading = self.history == History::Loading;
        let button = (self.history != History::Complete).then(|| {
            let label = "加载更早消息";
            ui.sized(ControlSize::Md)
                .button("history", label, ButtonKind::Ghost)
                .loading(loading)
                .on_click(cx.listener(|_, _, _, cx| cx.emit(ChatEvent::LoadOlder)))
        });
        div()
            .pt(px(EDGE))
            .children(button.map(|button| div().flex().justify_center().pb(px(EDGE)).child(button)))
            .into_any_element()
    }

    fn row(&mut self, row: usize, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(ui) = self.controls else {
            return div().into_any_element();
        };
        let Some(at) = row.checked_sub(1) else {
            return self.head(ui, cx);
        };
        let Some(message) = self.messages.get(at).cloned() else {
            return div().into_any_element();
        };
        self.drawn.set(Some(match self.drawn.get() {
            Some((first, last)) => (first.min(at), last.max(at)),
            None => (at, at),
        }));
        let last = at + 1 == self.messages.len();
        let held = self.held.as_mut().filter(|it| it.message == message.id);
        let held = held.map_or(px(0.), |held| {
            held.drawn = true;
            held.space
        });
        let keep = self.keep(&message.id, cx);
        let this = cx.weak_entity();
        let emit: Emit = Rc::new(move |event, _, cx| {
            let _ = this.update(cx, |_, cx| cx.emit(event));
        });
        div()
            .w_full()
            .flex()
            .justify_center()
            .px(px(EDGE))
            .pt(held)
            .pb(px(if last { EDGE } else { GAP }))
            .child(
                div()
                    .w_full()
                    .max_w(px(WIDTH))
                    .min_w_0()
                    .child(ui.message(message).latest(last).kept(keep, emit)),
            )
            .into_any_element()
    }
}

impl Render for MessageList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(ui) = self.controls else {
            return div().into_any_element();
        };
        let colors = ui.colors();
        self.prune(cx);
        let frame = div()
            .id("messages")
            .test_support()
            .role(Role::Log)
            .aria_label("消息列表")
            .relative()
            .size_full()
            .min_h_0()
            .overflow_hidden()
            .text_color(colors.text);
        if self.messages.is_empty() && self.history == History::Complete {
            return frame
                .flex()
                .items_center()
                .justify_center()
                .min_h(px(160.))
                .text_size(px(13.))
                .text_color(colors.quiet())
                .child(self.empty.clone())
                .into_any_element();
        }
        let this = cx.weak_entity();
        window.defer(cx, move |_, cx| {
            let _ = this.update(cx, Self::settle);
        });
        let rows = list(self.rows.clone(), cx.processor(Self::row)).size_full();
        let back = self.away.then(|| {
            let button = ui
                .sized(ControlSize::Lg)
                .icon_button("latest", "回到最新", IconName::ArrowDown, ButtonKind::Ghost)
                .rounded_full()
                .bg(colors.overlay)
                .shadow(colors.floating())
                .on_click(cx.listener(|this, _, _, cx| this.scroll_to_latest(cx)));
            // In a low view the middle is needed for the text.
            let low = self.rows.viewport_bounds().size.height <= px(192.);
            div()
                .absolute()
                .bottom(px(12.))
                .when(low, |s| s.right(px(12.)))
                .when(!low, |s| s.left_0().right_0().flex().justify_center())
                .child(button)
        });
        let look = cx.weak_entity();
        frame
            .child(
                ScrollBounce::new("bounce", &self.rows, rows).on_scroll(move |_, cx| {
                    let _ = look.update(cx, Self::look);
                }),
            )
            .vertical_scrollbar(&self.rows)
            .children(back)
            .into_any_element()
    }
}

/// Shows a [`MessageList`] in all the space there is.
#[derive(IntoElement)]
pub struct MessageListView {
    ui: Controls,
    list: Entity<MessageList>,
}

impl MessageListView {
    pub(crate) fn new(ui: Controls, list: Entity<MessageList>) -> Self {
        Self { ui, list }
    }
}

impl RenderOnce for MessageListView {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.list
            .update(cx, |list, _| list.controls = Some(self.ui));
        div().size_full().min_h_0().child(self.list)
    }
}
