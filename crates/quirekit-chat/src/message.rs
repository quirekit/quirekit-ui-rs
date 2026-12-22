use super::{
    Author, ChatEvent, Content, Emit, Keep, Message, Notice, Part, Place, Progress, Scene, Text,
    actions::{CopyButton, MessageActions, mark, scene_actions},
    confirmation, process, question, small, sources,
};
use crate::{ChatColors, ChatControls};
use gpui_kit::{
    AnyElement, App, Entity, Role, SharedString, TestSupportExt, Window, base::SelectableText, div,
    prelude::*, px,
};
use quirekit_prose::ProseControls;
use quirekit_ui::{AttachmentItem, AttachmentsLayout, Controls, IconName, setters};
use std::rc::Rc;

/// One message outside a list. What it remembers is gone once it is no longer shown.
#[derive(IntoElement)]
pub struct MessageView {
    ui: Controls,
    message: Rc<Message>,
    /// The newest message keeps its actions in view.
    latest: bool,
    keep: Option<Entity<Keep>>,
    emit: Option<Emit>,
}

/// One part outside a message.
#[derive(IntoElement)]
pub struct PartView {
    ui: Controls,
    part: Part,
    emit: Option<Emit>,
}

impl MessageView {
    pub(crate) fn new(ui: Controls, message: Rc<Message>) -> Self {
        Self {
            ui,
            message,
            latest: true,
            keep: None,
            emit: None,
        }
    }
}

impl PartView {
    pub(crate) fn new(ui: Controls, part: Part) -> Self {
        Self {
            ui,
            part,
            emit: None,
        }
    }
}

impl MessageView {
    setters! {
        /// Whether the actions are always in view instead of on hover.
        value latest: bool;
    }

    pub fn on_event(mut self, emit: impl Fn(ChatEvent, &mut Window, &mut App) + 'static) -> Self {
        self.emit = Some(Rc::new(emit));
        self
    }

    pub(super) fn kept(mut self, keep: Entity<Keep>, emit: Emit) -> Self {
        (self.keep, self.emit) = (Some(keep), Some(emit));
        self
    }
}

impl PartView {
    pub fn on_event(mut self, emit: impl Fn(ChatEvent, &mut Window, &mut App) + 'static) -> Self {
        self.emit = Some(Rc::new(emit));
        self
    }
}

impl RenderOnce for PartView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let keep = window.use_keyed_state(self.part.id.clone(), cx, |_, _| Keep::default());
        let scene = Scene {
            ui: self.ui,
            place: Place::default(),
            keep,
            emit: self.emit.unwrap_or_else(|| Rc::new(|_, _, _| {})),
        };
        parts(&scene, std::slice::from_ref(&self.part), false, window, cx)
    }
}

/// Text that can be selected, in the font around it.
pub(super) fn selectable(scene: &Scene, name: &str, text: &SharedString) -> AnyElement {
    let colors = scene.colors();
    let selection = colors.accent.alpha(if colors.dark { 0.32 } else { 0.2 });
    div()
        .cursor_text()
        .child(
            SelectableText::new(
                SharedString::from(format!("{}/{}", scene.place.message, scene.id(name))),
                text.clone(),
            )
            .selection_color(selection.into()),
        )
        .into_any_element()
}

/// Parts below each other; steps in a row are closer.
pub(super) fn parts(
    scene: &Scene,
    parts: &[Part],
    bubbles: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let mut stack = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .when(bubbles, |s| s.items_end());
    let mut step = false;
    for (at, part) in parts.iter().enumerate() {
        let gap = match (at, step && part.is_step()) {
            (0, _) => 0.,
            (_, true) => 4.,
            (_, false) => 12.,
        };
        step = part.is_step();
        let scene = scene.step(&part.id);
        let content = draw(&scene, &part.content, bubbles, window, cx);
        stack = stack.child(
            div()
                .id(part.id.clone())
                .max_w_full()
                .min_w_0()
                .when(!bubbles, |s| s.w_full())
                .mt(px(gap))
                .child(content),
        );
    }
    stack.into_any_element()
}

fn draw(
    scene: &Scene,
    content: &Content,
    bubble: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    match content {
        Content::Text(it) => text(scene, it, bubble, cx),
        Content::Reasoning(it) => process::reasoning(scene, it, window, cx),
        Content::Tool(it) => process::tool(scene, it, window, cx),
        Content::Process(it) => process::process(scene, it, window, cx),
        Content::Notice(it) => notice(scene, it),
        Content::Attachments(layout, items) => attachments(scene, *layout, items, cx),
        Content::Sources(it) => sources::sources(scene, it, window, cx),
        Content::Confirmation(it) => confirmation::confirmation(scene, it, window, cx),
        Content::Question(it) => question::question(scene, it, window, cx),
        Content::Custom(draw) => draw(window, cx),
    }
}

fn attachments(
    scene: &Scene,
    layout: AttachmentsLayout,
    items: &[AttachmentItem],
    cx: &mut App,
) -> AnyElement {
    let kept = scene
        .keep
        .update(cx, |keep, cx| keep.thumbnails(&scene.place.part, cx));
    let (emit, place) = (scene.emit.clone(), scene.place.clone());
    scene
        .ui
        .attachments(
            scene.id("attachments"),
            items.to_vec(),
            move |id, act, window, cx| {
                let event = ChatEvent::Attachment {
                    place: place.clone(),
                    attachment: id.clone(),
                    act,
                };
                emit(event, window, cx);
            },
        )
        .layout(layout)
        .thumbnails(kept)
        .into_any_element()
}

fn text(scene: &Scene, text: &Text, bubble: bool, cx: &mut App) -> AnyElement {
    let colors = scene.colors();
    let content = if text.markdown {
        let part = &scene.place.part;
        let markdown = scene.keep.update(cx, |keep, cx| {
            keep.markdown(part, &text.source, text.arriving, cx)
        });
        let emit = scene.emit.clone();
        scene
            .ui
            .markdown(&markdown)
            .on_link(move |url, window, cx| {
                emit(ChatEvent::Link(url.to_owned().into()), window, cx);
            })
            .into_any_element()
    } else {
        selectable(scene, "text", &text.source)
    };
    div()
        .min_w_0()
        .text_size(px(14.))
        .line_height(px(22.))
        .text_color(colors.text)
        .when(bubble, |s| {
            s.px(px(16.))
                .py(px(10.))
                .rounded(px(12.))
                .bg(colors.bubble())
        })
        .child(content)
        .into_any_element()
}

fn notice(scene: &Scene, notice: &Notice) -> AnyElement {
    let alert = scene
        .ui
        .alert(scene.id("notice"), notice.title.clone())
        .tone(notice.tone);
    match &notice.text {
        Some(text) => alert.description(text.clone()),
        None => alert,
    }
    .into_any_element()
}

/// What the whole message is doing, unless it is simply done.
fn state(scene: &Scene, progress: &Progress) -> Option<AnyElement> {
    let colors = scene.colors();
    let line = small(false)
        .mt(px(6.))
        .flex()
        .items_center()
        .gap(px(6.))
        .text_color(colors.second());
    let label = match progress {
        Progress::Done => return None,
        Progress::Pending | Progress::Running => {
            let label = match progress {
                Progress::Pending => "正在等待回复",
                _ => "正在生成",
            };
            let dot = div()
                .flex_none()
                .size(px(6.))
                .rounded_full()
                .bg(colors.choice.action);
            return Some(
                line.child(dot)
                    .child(scene.ui.shimmer("progress", label))
                    .into_any_element(),
            );
        }
        Progress::Waiting => (IconName::Clock, "等待确认".into()),
        Progress::Stopped => (IconName::Stop, "已停止生成".into()),
        Progress::Unknown => (IconName::CircleHelp, "结果未确认".into()),
        Progress::Failed(text) if text.is_empty() => (IconName::CircleX, "生成失败".into()),
        Progress::Failed(text) => (IconName::CircleX, text.clone()),
    };
    let failed = matches!(progress, Progress::Failed(_));
    Some(
        line.when(failed, |s| s.text_color(colors.danger()))
            .child(mark(label.0))
            .child(div().min_w_0().child(label.1))
            .into_any_element(),
    )
}

fn header(scene: &Scene, message: &Message) -> Option<AnyElement> {
    if message.name.is_none() && message.mark.is_none() {
        return None;
    }
    let colors = scene.colors();
    let badge = message.mark.clone().map(|mark| {
        div()
            .flex_none()
            .h(px(20.))
            .min_w(px(24.))
            .px(px(5.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(4.))
            .bg(colors.subtle)
            .text_size(px(11.))
            .text_color(colors.second())
            .child(mark)
    });
    Some(
        small(true)
            .mb(px(12.))
            .flex()
            .items_center()
            .gap(px(8.))
            .font_weight(quirekit_ui::MEDIUM)
            .text_color(colors.text)
            .children(badge)
            .children(message.name.clone())
            .into_any_element(),
    )
}

/// The version switch, the actions and the note after them.
fn footer(
    scene: &Scene,
    message: &Message,
    actions: Option<MessageActions>,
    end: bool,
    latest: bool,
) -> Option<AnyElement> {
    let live = message.progress.is_live();
    let branches = message.branch.filter(|(_, count)| *count > 1);
    if actions.is_none() && branches.is_none() && message.meta.is_none() {
        return None;
    }
    let branches = branches.map(|(index, count)| {
        let (emit, id) = (scene.emit.clone(), message.id.clone());
        scene
            .ui
            .branches("branches", index, count, move |&index, window, cx| {
                let message = id.clone();
                emit(ChatEvent::Branch { message, index }, window, cx);
            })
            .disabled(live)
    });
    // Anything the reader must not miss is not hidden.
    let needed = message
        .actions
        .iter()
        .any(|action| action.offered(live) && action.when != super::When::Settled);
    let shown = latest || needed || matches!(message.progress, Progress::Failed(_));
    Some(
        div()
            .id("footer")
            .mt(px(6.))
            .min_h(px(24.))
            .flex()
            .items_center()
            .gap(px(6.))
            .when(end, |s| s.justify_end())
            .when(!shown, |s| {
                s.opacity(0.).group_hover("message", |s| s.opacity(1.))
            })
            .children(branches)
            .children(actions)
            .children(
                message
                    .meta
                    .clone()
                    .map(|meta| small(false).text_color(scene.colors().third()).child(meta)),
            )
            .into_any_element(),
    )
}

impl RenderOnce for MessageView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let message = &*self.message;
        let keep = self.keep.unwrap_or_else(|| {
            window.use_keyed_state(message.id.clone(), cx, |_, _| Keep::default())
        });
        let scene = Scene {
            ui: self.ui,
            place: Place {
                message: message.id.clone(),
                part: SharedString::default(),
            },
            keep,
            emit: self.emit.unwrap_or_else(|| Rc::new(|_, _, _| {})),
        };
        let end = message.author == Author::User;
        let live = message.progress.is_live();
        let copied = (message.copy && !live)
            .then(|| SharedString::from(message.text()))
            .filter(|text| !text.is_empty());
        // A lone bubble has its copy button beside it instead of a line of its own.
        let beside = end
            && message.parts.len() == 1
            && message.meta.is_none()
            && message.branch.is_none_or(|(_, count)| count < 2)
            && !message.actions.iter().any(|action| action.offered(live));
        let content = parts(&scene, &message.parts, end, window, cx);
        let body = match &copied {
            Some(text) if beside => div()
                .w_full()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(6.))
                .child(
                    div()
                        .flex_none()
                        .opacity(0.)
                        .group_hover("message", |s| s.opacity(1.))
                        .child(CopyButton {
                            ui: self.ui,
                            id: "copy".into(),
                            label: "复制消息".into(),
                            text: text.clone(),
                        }),
                )
                .child(div().min_w_0().child(content))
                .into_any_element(),
            _ => content,
        };
        let actions = scene_actions(&scene, &message.actions, live);
        let actions = match copied.filter(|_| !beside) {
            Some(text) => actions.copy(text),
            None => actions,
        };
        let actions = (!actions.is_empty()).then_some(actions);
        div()
            .id(message.id.clone())
            .test_support()
            .role(Role::Article)
            .group("message")
            .w_full()
            .flex()
            .flex_col()
            .when(end, |s| s.items_end())
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .when(end, |s| s.max_w(px(640.)))
                    .children(header(&scene, message))
                    .child(body)
                    .children(state(&scene, &message.progress))
                    .children(footer(&scene, message, actions, end, self.latest)),
            )
    }
}
