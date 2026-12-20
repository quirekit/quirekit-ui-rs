use crate::{ControlSize, Controls, IconName, Tone};
use gpui_kit::{
    App, FontWeight, SharedString, Window,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};

/// One number with its name, unit and change.
#[derive(IntoElement)]
pub struct Statistic {
    ui: Controls,
    label: SharedString,
    value: SharedString,
    unit: Option<SharedString>,
    note: Option<SharedString>,
    trend: Option<(f32, bool)>,
    loading: bool,
}

impl Controls {
    /// The host formats the number, including its separators.
    pub fn statistic(
        self,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Statistic {
        Statistic {
            ui: self,
            label: label.into(),
            value: value.into(),
            unit: None,
            note: None,
            trend: None,
            loading: false,
        }
    }
}

impl Statistic {
    setters! {
        /// Text after the number.
        maybe unit: SharedString;
        /// Text below the number.
        maybe note: SharedString;
        /// Show a placeholder in place of the number.
        value loading: bool;
    }

    /// Change in percent. Set `good` to false when a rise is bad news, such as a cost.
    pub fn trend(mut self, percent: f32, good: bool) -> Self {
        self.trend = Some((percent, good));
        self
    }
}

impl RenderOnce for Statistic {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let (font, line) = match self.ui.size {
            ControlSize::Xs | ControlSize::Sm => (20., 28.),
            ControlSize::Md => (28., 36.),
            ControlSize::Lg | ControlSize::Xl => (34., 42.),
        };
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .gap(px(if self.ui.size <= ControlSize::Sm {
                4.
            } else {
                6.
            }))
            .child(
                div()
                    .text_size(px(14.))
                    .line_height(px(22.))
                    .text_color(colors.menu_ink())
                    .child(self.label),
            )
            .child(if self.loading {
                div()
                    .h(px(line))
                    .flex()
                    .items_center()
                    .child(self.ui.skeleton().width(font * 3.).height(font * 0.8))
            } else {
                div()
                    .flex()
                    .items_baseline()
                    .gap(px(6.))
                    .line_height(px(line))
                    .child(
                        div()
                            .text_size(px(font))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.value),
                    )
                    .children(self.unit.map(|unit| {
                        div()
                            .text_size(px(14.))
                            .text_color(colors.menu_ink())
                            .child(unit)
                    }))
            })
            .when(!self.loading, |s| {
                s.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .children(self.trend.map(|(percent, good)| {
                            let up = percent >= 0.;
                            let tone = if up == good {
                                Tone::Success
                            } else {
                                Tone::Danger
                            };
                            div()
                                .flex()
                                .items_center()
                                .gap(px(2.))
                                .text_size(px(12.))
                                .line_height(px(20.))
                                .font_weight(crate::MEDIUM)
                                .text_color(colors.tone(tone).text)
                                .child(
                                    Icon::new(if up {
                                        IconName::ArrowUp
                                    } else {
                                        IconName::ArrowDown
                                    })
                                    .with_size(px(13.)),
                                )
                                .child(format!("{:.1}%", percent.abs()))
                        }))
                        .children(self.note.map(|note| self.ui.note(note))),
                )
            })
    }
}
