use crate::handler::Handler;
use crate::{ControlSize, Controls, IconName, Tone};
use gpui_kit::{
    AnyElement, App, Axis, ElementId, Role, SharedString, TestSupportExt, Window,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

/// One stage of a task.
pub struct Step {
    title: SharedString,
    description: Option<SharedString>,
    failed: bool,
}

impl Step {
    /// A stage named `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            failed: false,
        }
    }

    setters! {
        /// Text below the title.
        maybe description: SharedString;
        /// Mark it as failed.
        value failed: bool;
    }
}

/// Ordered stages. Earlier stages show a check, and the current one is filled.
#[derive(IntoElement)]
pub struct Steps {
    ui: Controls,
    id: ElementId,
    steps: Vec<Step>,
    current: usize,
    axis: Axis,
    change: Option<Handler<usize>>,
}

/// One event in a timeline. Later content keeps its own controls.
pub struct TimelineItem {
    title: SharedString,
    time: Option<SharedString>,
    description: Option<SharedString>,
    icon: Option<IconName>,
    tone: Tone,
}

impl TimelineItem {
    /// An event named `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            time: None,
            description: None,
            icon: None,
            tone: Tone::Neutral,
        }
    }

    setters! {
        /// When it happened.
        maybe time: SharedString;
        /// Text below the title.
        maybe description: SharedString;
        /// An icon in place of the dot.
        some icon: IconName;
        /// The meaning its color carries.
        value tone: Tone;
    }
}

impl Controls {
    /// `current` equals the number of steps once everything is complete.
    pub fn steps(
        self,
        id: impl Into<ElementId>,
        steps: impl IntoIterator<Item = Step>,
        current: usize,
    ) -> Steps {
        Steps {
            ui: self,
            id: id.into(),
            steps: steps.into_iter().collect(),
            current,
            axis: Axis::Horizontal,
            change: None,
        }
    }

    /// Events from top to bottom in the order the host supplies.
    pub fn timeline(self, items: impl IntoIterator<Item = TimelineItem>) -> impl IntoElement {
        let colors = self.colors;
        let items: Vec<_> = items.into_iter().collect();
        let last = items.len().saturating_sub(1);
        div()
            .w_full()
            .flex()
            .flex_col()
            .children(items.into_iter().enumerate().map(|(at, item)| {
                let tone = colors.tone(item.tone);
                let (face, ink) = if item.tone == Tone::Neutral {
                    (colors.subtle, colors.menu_ink())
                } else {
                    (tone.soft, tone.text)
                };
                let mark = match item.icon {
                    Some(icon) => div()
                        .size(px(24.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(face)
                        .text_color(ink)
                        .child(Icon::new(icon).with_size(px(14.))),
                    None => div()
                        .size(px(24.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(div().size(px(8.)).rounded_full().map(|s| {
                            if item.tone == Tone::Neutral {
                                s.border_2().border_color(colors.aside())
                            } else {
                                s.bg(tone.solid)
                            }
                        })),
                };
                div()
                    .flex()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .flex_none()
                            .child(mark)
                            .when(at < last, |s| {
                                s.child(div().flex_1().w(px(1.)).bg(colors.rule()))
                            }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .pt(px(1.))
                            .when(at < last, |s| s.pb(px(24.)))
                            .text_size(px(14.))
                            .line_height(px(22.))
                            .child(
                                div()
                                    .flex()
                                    .justify_between()
                                    .gap(px(12.))
                                    .child(
                                        div()
                                            .min_w_0()
                                            .font_weight(crate::MEDIUM)
                                            .child(item.title),
                                    )
                                    .children(item.time.map(|time| self.note(time).flex_none())),
                            )
                            .children(item.description.map(|text| {
                                div().pt(px(4.)).text_color(colors.menu_ink()).child(text)
                            })),
                    )
            }))
    }
}

impl Steps {
    /// Run from top to bottom.
    pub fn vertical(mut self) -> Self {
        self.axis = Axis::Vertical;
        self
    }

    /// Let completed stages be reopened. Later stages stay unavailable.
    pub fn on_change(mut self, change: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(change));
        self
    }
}

impl RenderOnce for Steps {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let primary = colors.tone(Tone::Primary);
        let danger = colors.tone(Tone::Danger);
        let vertical = self.axis == Axis::Vertical;
        let last = self.steps.len().saturating_sub(1);
        let current = self.current;
        let side = px(if self.ui.size <= ControlSize::Sm {
            24.
        } else {
            28.
        });
        let parts = self.steps.into_iter().enumerate().map(|(at, step)| {
            let done = at < current;
            let active = at == current;
            let circle = div()
                .size(side)
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .map(|s| {
                    if step.failed {
                        s.bg(danger.soft)
                            .text_color(danger.text)
                            .child(Icon::new(IconName::Close).with_size(px(16.)))
                    } else if done {
                        s.bg(primary.soft)
                            .text_color(primary.text)
                            .child(Icon::new(IconName::Check).with_size(px(16.)))
                    } else if active {
                        s.bg(primary.solid)
                            .text_color(primary.on_solid)
                            .child(format!("{}", at + 1))
                    } else {
                        s.bg(colors.subtle)
                            .text_color(colors.menu_ink())
                            .child(format!("{}", at + 1))
                    }
                });
            let text = div()
                .min_w_0()
                .child(
                    div()
                        .line_height(side)
                        .when(step.failed, |s| s.text_color(danger.text))
                        .child(step.title.clone()),
                )
                .children(step.description.map(|text| self.ui.note(text)));
            let state = if step.failed {
                crate::locale().display.failed
            } else if done {
                crate::locale().display.completed
            } else if active {
                crate::locale().display.active
            } else {
                crate::locale().display.waiting
            };
            let head = div()
                .id(("step", at))
                .test_support()
                .role(Role::ListItem)
                .aria_label(crate::locale().said(&step.title, state))
                .flex()
                .gap(px(6.))
                .min_w_0()
                .mx(px(-4.))
                .p(px(4.))
                .rounded(px(4.))
                .child(circle)
                .child(text);
            let head: AnyElement = match &self.change {
                Some(change) if done => {
                    let change = change.clone();
                    head.role(Role::Button)
                        .tab_index(0)
                        .cursor_pointer()
                        .hover(|s| s.opacity(0.8))
                        .focus_visible(|s| s.shadow(colors.inner_ring()))
                        .on_click(move |_, window, cx| change(&at, window, cx))
                        .into_any_element()
                }
                _ => head.into_any_element(),
            };
            let line = div().bg(if done { primary.text } else { colors.rule() });
            if vertical {
                div().flex().flex_col().child(head).when(at < last, |s| {
                    s.child(line.w(px(1.)).h(px(20.)).ml(side / 2.))
                })
            } else {
                let cell = div().flex().items_start().min_w_0().child(head);
                if at < last {
                    cell.flex_1().child(
                        line.flex_1()
                            .min_w(px(16.))
                            .h(px(1.))
                            .mx(px(10.))
                            .mt(side / 2. + px(4.)),
                    )
                } else {
                    cell.flex_none()
                }
            }
        });
        div()
            .id(self.id)
            .role(Role::List)
            .w_full()
            .flex()
            .when(vertical, |s| s.flex_col())
            .text_size(px(14.))
            .children(parts)
    }
}
