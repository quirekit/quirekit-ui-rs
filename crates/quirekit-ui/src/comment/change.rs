use super::time::{written_at, written_at_exactly};
use crate::{
    ButtonKind, ControlSize, Controls, IconName, Tone, Tooltip, handler::Run, short::short,
    theme::mix,
};
use gpui_kit::{
    App, ElementId, Rgba, Role, SharedString, TestSupportExt, Window, div, prelude::*, px,
};
use jiff::ZonedDateTime;
use std::rc::Rc;

/// The space right of the buttons, and between them.
const EDGE: f32 = 8.;
const TIGHT: f32 = 4.;
/// Side of a button.
const TOOL: f32 = 28.;
/// Text longer than this can be opened up.
const SHORT: usize = 40;

/// What someone did with the card of a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeEvent {
    /// Show the change in the text.
    Activate,
    /// Keep the change.
    Accept,
    /// Undo the change.
    Reject,
    /// Go to the change before.
    Previous,
    /// Go to the change after.
    Next,
    /// Show all of its text, or only the first lines.
    Expand(bool),
    /// Treat what was replaced and what replaces it as two changes.
    TakeApart,
}

type Tell = Rc<dyn Fn(ChangeEvent, &mut Window, &mut App)>;

/// What somebody changed in a document, waiting to be accepted or rejected.
#[derive(IntoElement)]
pub struct ChangeCard {
    ui: Controls,
    key: SharedString,
    author: SharedString,
    kind: SharedString,
    text: SharedString,
    time: Option<SharedString>,
    ink: Rgba,
    by_assistant: bool,
    selected: bool,
    expanded: bool,
    decides: bool,
    fixed: bool,
    twofold: bool,
    steps: (bool, bool),
    tell: Tell,
}

impl Controls {
    /// `key` tells this change from the others, `kind` is what it does, such
    /// as 插入, and `text` what it is done to.
    pub fn change_card(
        self,
        key: impl Into<SharedString>,
        author: impl Into<SharedString>,
        kind: impl Into<SharedString>,
        text: impl Into<SharedString>,
        tell: impl Fn(ChangeEvent, &mut Window, &mut App) + 'static,
    ) -> ChangeCard {
        ChangeCard {
            ui: self,
            key: key.into(),
            author: author.into(),
            kind: kind.into(),
            text: text.into(),
            time: None,
            ink: self.colors.primary,
            by_assistant: false,
            selected: false,
            expanded: false,
            decides: false,
            fixed: false,
            twofold: false,
            steps: (false, false),
            tell: Rc::new(tell),
        }
    }
}

impl ChangeCard {
    setters! {
        /// When it was made, in ISO 8601.
        maybe time: SharedString;
        /// The color its author has in the text.
        value ink: Rgba;
        /// Whether an assistant made it.
        value by_assistant: bool;
        /// Whether it is the one being looked at. It then has buttons.
        value selected: bool;
        /// Whether it shows all of its text.
        value expanded: bool;
        /// Whether it can be accepted and rejected while it is not selected
        /// too, as for one that has no place in the text.
        value decides: bool;
        /// Whether it can only be read.
        value fixed: bool;
        /// Whether it can be taken apart into two.
        #[doc(hidden)]
        value twofold: bool;
    }

    /// Whether there is a change before it, and one after it.
    pub fn steps(mut self, before: bool, after: bool) -> Self {
        self.steps = (before, after);
        self
    }

    fn send(&self, event: ChangeEvent) -> Run {
        let tell = self.tell.clone();
        Rc::new(move |window, cx| tell(event, window, cx))
    }

    fn tool(
        &self,
        id: &'static str,
        label: &'static str,
        icon: IconName,
        (event, enabled): (ChangeEvent, bool),
    ) -> impl IntoElement {
        let send = self.send(event);
        self.ui
            .sized(ControlSize::Sm)
            .icon_button(
                SharedString::from(format!("{id}-{}", self.key)),
                label,
                icon,
                ButtonKind::Ghost,
            )
            .size(px(TOOL))
            .disabled(!enabled)
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                send(window, cx);
            })
    }

    /// The buttons in the corner.
    fn tools(&self) -> impl IntoElement {
        let (before, after) = self.steps;
        let steps = self.selected.then(|| {
            [
                self.tool(
                    "change-previous",
                    crate::locale().review.previous,
                    IconName::ChevronUp,
                    (ChangeEvent::Previous, before),
                )
                .into_any_element(),
                self.tool(
                    "change-next",
                    crate::locale().review.next,
                    IconName::ChevronDown,
                    (ChangeEvent::Next, after),
                )
                .into_any_element(),
                div()
                    .w(px(1.))
                    .h(px(16.))
                    .bg(self.ui.colors.line)
                    .into_any_element(),
            ]
        });
        div()
            .absolute()
            .top(px(6.))
            .right(px(EDGE))
            .flex()
            .items_center()
            .gap(px(TIGHT))
            .children(steps.into_iter().flatten())
            .child(self.tool(
                "change-accept",
                crate::locale().review.accept,
                IconName::Check,
                (ChangeEvent::Accept, !self.fixed),
            ))
            .child(self.tool(
                "change-reject",
                crate::locale().review.reject,
                IconName::Close,
                (ChangeEvent::Reject, !self.fixed),
            ))
    }

    /// The room the buttons take beside the name.
    fn taken(&self) -> f32 {
        match (self.selected, self.decides) {
            (true, _) => 4. * TOOL + 5. * TIGHT + 1.,
            (false, true) => 2. * TOOL + 2. * TIGHT,
            _ => 0.,
        }
    }
}

impl RenderOnce for ChangeCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (ui, colors) = (self.ui, self.ui.colors);
        let now = ZonedDateTime::now();
        let taken = self.taken();
        let time = self.time.clone().filter(|_| taken == 0.).map(|time| {
            div()
                .id(SharedString::from(format!("change-time-{}", self.key)))
                .flex_none()
                .ml_auto()
                .text_size(px(12.))
                .line_height(px(20.))
                .text_color(colors.muted)
                .tooltip(Tooltip::new(written_at_exactly(&time, &now)).build())
                .child(written_at(&time, &now))
        });
        let heading = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .min_h(px(24.))
            .pr(px(taken))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(crate::MEDIUM)
                    .child(short(self.author.clone())),
            )
            .children(
                self.by_assistant
                    .then(|| ui.badge("AI").tone(Tone::Primary)),
            )
            .children(time);
        let kind = match self.text.is_empty() {
            true => self.kind.clone(),
            false => format!("{}{}", self.kind, crate::locale().colon).into(),
        };
        let says = SharedString::from(format!("{kind}{}", self.text));
        // Lines are only counted within a paragraph.
        let shown = match self.expanded {
            true => says.clone(),
            false => says.replace('\n', " ").into(),
        };
        let quiet = [(0..kind.len(), colors.muted.into())];
        let text = short(shown)
            .marks(quiet.map(|(range, color)| (range, gpui_kit::HighlightStyle::color(color))));
        let text = div()
            .id(SharedString::from(format!("change-text-{}", self.key)))
            .test_support()
            .aria_label(says.clone())
            .min_w_0()
            .text_color(colors.aside())
            .map(|s| match self.expanded {
                true => s.max_h(px(240.)).overflow_y_scroll(),
                false => s.line_clamp(3),
            })
            .child(text);
        let long = self.text.chars().count() > SHORT || self.text.contains('\n');
        let small = |id: &str, label: &'static str, event: ChangeEvent| {
            let send = self.send(event);
            let id = SharedString::from(format!("{id}-{}", self.key));
            ui.sized(ControlSize::Xs)
                .button(id, label, ButtonKind::Ghost)
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    send(window, cx);
                })
        };
        let more = long.then(|| {
            let label = match self.expanded {
                true => crate::locale().review.collapse,
                false => crate::locale().review.expand,
            };
            small("change-more", label, ChangeEvent::Expand(!self.expanded))
        });
        let apart = (self.selected && self.twofold && !self.fixed).then(|| {
            small(
                "change-apart",
                crate::locale().review.separate,
                ChangeEvent::TakeApart,
            )
        });
        let more = (more.is_some() || apart.is_some())
            .then(|| div().flex().gap(px(TIGHT)).children(more).children(apart));
        let tools = (taken > 0.).then(|| self.tools());
        let (face, edge) = match self.selected {
            true => (colors.choice.page, mix(colors.line, self.ink, 0.45)),
            false => (mix(colors.choice.page, colors.subtle, 0.5), colors.rule()),
        };
        let open = self.send(ChangeEvent::Activate);
        let id: ElementId = SharedString::from(format!("change-{}", self.key)).into();
        div()
            .id(id)
            .test_support()
            .role(Role::Button)
            .aria_label(format!("{} {says}", self.author))
            .aria_selected(self.selected)
            .tab_index(0)
            .relative()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(8.))
            .pl(px(16.))
            .pr(px(12.))
            .py(px(8.))
            .rounded(px(6.))
            .border_1()
            .border_color(edge)
            .bg(face)
            .shadow(colors.raised())
            .text_size(px(13.))
            .line_height(px(21.))
            .text_color(colors.menu_ink())
            .cursor_pointer()
            .focus_visible(|s| s.shadow(colors.ring()))
            .on_click(move |_, window, cx| open(window, cx))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(8.))
                    .bottom(px(8.))
                    .w(px(3.))
                    .rounded_full()
                    .bg(self.ink)
                    .when(!self.selected, |s| s.opacity(0.5)),
            )
            .child(heading)
            .child(text)
            .children(more)
            .children(tools)
    }
}
