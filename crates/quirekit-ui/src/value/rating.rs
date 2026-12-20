use crate::handler::Handler;
use crate::{ControlSize, Controls, IconName, Tone, icons::solid};
use gpui_kit::{
    App, ElementId, Role, SharedString, TestSupportExt, Window,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px, relative,
};
use std::rc::Rc;

/// A score out of a few symbols. Choosing the current score again clears it.
#[derive(IntoElement)]
pub struct Rating {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    value: f32,
    count: usize,
    halves: bool,
    icon: IconName,
    tone: Tone,
    disabled: bool,
    change: Option<Handler<f32>>,
}

impl Controls {
    /// Without `on_change` the score is read only.
    pub fn rating(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: f32,
    ) -> Rating {
        Rating {
            ui: self,
            id: id.into(),
            label: label.into(),
            value,
            count: 5,
            halves: false,
            icon: IconName::Star,
            tone: Tone::Warning,
            disabled: false,
            change: None,
        }
    }
}

impl Rating {
    setters! {
        /// How many stars there are.
        value count: usize;
        /// The leading half of each symbol counts as a half point.
        flag halves;
        /// A shape in place of the star.
        value icon: IconName;
        /// The meaning its color carries.
        value tone: Tone;
        /// Show it as unavailable and ignore input.
        value disabled: bool;
    }

    /// Receives the next value. The host decides whether to keep it.
    pub fn on_change(mut self, change: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(change));
        self
    }
}

impl RenderOnce for Rating {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        let hover = window.use_keyed_state((self.id.clone(), "hover"), cx, |_, _| None::<f32>);
        let change = self.change.filter(|_| !self.disabled);
        let editable = change.is_some();
        let shown = hover.read(cx).filter(|_| editable).unwrap_or(self.value);
        let side = px(match ui.size {
            ControlSize::Xs | ControlSize::Sm => 16.,
            ControlSize::Md => 20.,
            ControlSize::Lg | ControlSize::Xl => 24.,
        });
        let cell = if ui.touch { px(44.) } else { side + px(8.) };
        let ink = if self.disabled {
            colors.choice.disabled_text
        } else {
            colors.tone(self.tone).solid
        };
        let count = self.count;
        let step = if self.halves { 0.5 } else { 1. };
        let value = self.value;
        let choose = change.map(|change| {
            Rc::new(move |next: f32, window: &mut Window, cx: &mut App| {
                let next = if next == value { 0. } else { next };
                change(&next, window, cx);
            })
        });
        let symbols = (0..count).map(|at| {
            let fill = (shown - at as f32).clamp(0., 1.);
            let symbol = |icon: Icon, color| icon.with_size(side).flex_none().text_color(color);
            // The colored copy is cut at the score and lies over the gray one.
            let mark = div()
                .relative()
                .size(side)
                .child(symbol(Icon::new(self.icon), colors.choice.strong))
                .when(fill > 0., |s| {
                    s.child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .h_full()
                            .w(relative(fill))
                            .overflow_hidden()
                            .child(symbol(solid(self.icon), ink)),
                    )
                });
            let hover = hover.clone();
            let zones = choose.clone().map(|choose| {
                let parts = if self.halves { 2 } else { 1 };
                (0..parts).map(move |part| {
                    let score = at as f32 + (part + 1) as f32 / parts as f32;
                    let (choose, hover) = (choose.clone(), hover.clone());
                    div()
                        .id(("score", at * 2 + part))
                        .test_support()
                        .absolute()
                        .top_0()
                        .h_full()
                        .left(relative(part as f32 / parts as f32))
                        .w(relative(1. / parts as f32))
                        .cursor_pointer()
                        .on_hover(move |&inside, _, cx| {
                            hover.update(cx, |hover, cx| {
                                if inside {
                                    *hover = Some(score);
                                } else if *hover == Some(score) {
                                    *hover = None;
                                }
                                cx.notify();
                            });
                        })
                        .on_click(move |_, window, cx| choose(score, window, cx))
                })
            });
            div()
                .relative()
                .size(cell)
                .flex()
                .items_center()
                .justify_center()
                .child(mark)
                .children(zones.into_iter().flatten())
        });
        let root = div()
            .id(self.id)
            .test_support()
            .role(Role::Slider)
            .aria_label(self.label)
            .aria_value((crate::locale().value.rating)(&value.to_string(), count))
            .aria_numeric_value(value.into())
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(count as f64)
            .flex()
            .flex_none()
            .rounded(px(6.))
            .children(symbols);
        match choose {
            Some(choose) => root
                .tab_index(0)
                .focus_visible(|s| s.shadow(colors.inner_ring()))
                .on_key_down(move |event, window, cx| {
                    let next = match event.keystroke.key.as_str() {
                        "left" | "down" => value - step,
                        "right" | "up" => value + step,
                        "home" => 0.,
                        "end" => count as f32,
                        _ => return,
                    };
                    cx.stop_propagation();
                    let next = next.clamp(0., count as f32);
                    if next != value {
                        choose(next, window, cx);
                    }
                }),
            None => root,
        }
    }
}
