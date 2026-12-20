use crate::{ControlSize, Controls, Tone, hold::hold, steady};
use gpui_kit::{
    App, Axis, Bounds, ElementId, EntityId, MouseButton, Pixels, Point, Role, SharedString,
    TestSupportExt, Window, canvas, div, prelude::*, px, relative, rgb,
};
use std::{cell::Cell, ops::RangeInclusive, rc::Rc};

type Change = Rc<dyn Fn(usize, f32, &mut Window, &mut App)>;

/// One number, or a start and an end, on a track. Drag, press the track or use the arrow keys.
#[derive(IntoElement)]
pub struct Slider {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    values: Vec<f32>,
    range: RangeInclusive<f32>,
    step: f32,
    unit: SharedString,
    show_value: bool,
    ticks: usize,
    axis: Axis,
    tone: Tone,
    disabled: bool,
    change: Change,
}

/// The drag payload names its slider, because every slider hears every drag.
struct Grip(EntityId);

impl Controls {
    /// Choose a number in a range by dragging or with the arrow keys.
    pub fn slider(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: f32,
        range: RangeInclusive<f32>,
        change: impl Fn(&f32, &mut Window, &mut App) + 'static,
    ) -> Slider {
        let change =
            move |_, value: f32, window: &mut Window, cx: &mut App| change(&value, window, cx);
        self.track(id.into(), label.into(), vec![value], range, Rc::new(change))
    }

    /// Two thumbs that cannot pass each other.
    pub fn range_slider(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        (start, end): (f32, f32),
        range: RangeInclusive<f32>,
        change: impl Fn(&(f32, f32), &mut Window, &mut App) + 'static,
    ) -> Slider {
        let change = move |thumb, value: f32, window: &mut Window, cx: &mut App| {
            let next = if thumb == 0 {
                (value.min(end), end)
            } else {
                (start, value.max(start))
            };
            change(&next, window, cx);
        };
        self.track(
            id.into(),
            label.into(),
            vec![start, end],
            range,
            Rc::new(change),
        )
    }

    fn track(
        self,
        id: ElementId,
        label: SharedString,
        values: Vec<f32>,
        range: RangeInclusive<f32>,
        change: Change,
    ) -> Slider {
        assert!(
            range.start() < range.end(),
            "slider needs a non-empty range"
        );
        Slider {
            ui: self,
            id,
            label,
            values: values
                .into_iter()
                .map(|value| value.clamp(*range.start(), *range.end()))
                .collect(),
            range,
            step: 1.,
            unit: SharedString::default(),
            show_value: false,
            ticks: 0,
            axis: Axis::Horizontal,
            tone: Tone::Primary,
            disabled: false,
            change,
        }
    }
}

impl Slider {
    setters! {
        /// Smallest change, 1 by default.
        value step: f32;
        /// Show the value beside the track.
        flag show_value;
        /// Number of evenly spaced marks under the track, including both ends.
        value ticks: usize;
        /// The meaning its color carries.
        value tone: Tone;
        /// Show it as unavailable and ignore input.
        value disabled: bool;
    }

    /// Text after the shown value.
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = unit.into();
        self
    }

    /// The smallest value sits at the bottom. The slider fills the height of its parent.
    pub fn vertical(mut self) -> Self {
        self.axis = Axis::Vertical;
        self
    }
}

/// Snap to the step grid, which starts at the lower bound.
fn snap(value: f32, range: &RangeInclusive<f32>, step: f32) -> f32 {
    let (low, high) = (*range.start(), *range.end());
    if step <= 0. {
        return value.clamp(low, high);
    }
    (low + ((value - low) / step).round() * step).clamp(low, high)
}

fn print(value: f32, step: f32) -> String {
    if step.fract() == 0. {
        format!("{value:.0}")
    } else if (step * 10.).fract().abs() < 1e-4 {
        format!("{value:.1}")
    } else {
        format!("{value:.2}")
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            ui,
            range,
            step,
            disabled,
            ..
        } = self;
        let colors = ui.colors;
        let solid = if disabled {
            colors.choice.disabled_edge
        } else {
            colors.tone(self.tone).solid
        };
        let vertical = self.axis == Axis::Vertical;
        let (low, high) = (*range.start(), *range.end());
        let part = |value: f32| (value - low) / (high - low);
        let single = self.values.len() == 1;
        let (from, to) = if single {
            (0., part(self.values[0]))
        } else {
            (part(self.values[0]), part(self.values[1]))
        };
        let grip = px(if ui.touch {
            24.
        } else if ui.size >= ControlSize::Lg {
            20.
        } else {
            16.
        });
        let groove = px(6.);
        let active = window.use_keyed_state((self.id.clone(), "grip"), cx, |_, _| 0usize);
        let focus = window.use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| {
            [cx.focus_handle(), cx.focus_handle()]
        });
        let focus = focus.read(cx).clone();
        let owner = active.entity_id();
        let bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));
        // Thumbs stop half their width before each end, so the value follows their centers.
        let read = {
            let range = range.clone();
            move |at: Point<Pixels>, area: Bounds<Pixels>| {
                let share = if vertical {
                    (area.bottom() - grip / 2. - at.y) / (area.size.height - grip)
                } else {
                    (at.x - area.left() - grip / 2.) / (area.size.width - grip)
                };
                snap(low + share.clamp(0., 1.) * (high - low), &range, step)
            }
        };
        let values = self.values.clone();
        let emit = {
            let (change, values) = (self.change.clone(), values.clone());
            move |thumb: usize, value: f32, window: &mut Window, cx: &mut App| {
                if (values[thumb] - value).abs() > f32::EPSILON {
                    change(thumb, value, window, cx);
                }
            }
        };
        let thumbs = values.iter().copied().enumerate().map(|(index, value)| {
            let (emit, range) = (emit.clone(), range.clone());
            let name = match (single, index) {
                (true, _) => self.label.clone(),
                (false, 0) => (crate::locale().value.range_start)(&self.label).into(),
                (false, _) => (crate::locale().value.range_end)(&self.label).into(),
            };
            let place = relative(part(value));
            div()
                .id(("thumb", index))
                .track_focus(&focus[index])
                .test_support()
                .role(Role::Slider)
                .aria_label(name)
                .aria_value(format!("{}{}", print(value, step), self.unit))
                .aria_numeric_value(value.into())
                .aria_min_numeric_value(low.into())
                .aria_max_numeric_value(high.into())
                .absolute()
                .map(|s| {
                    if vertical {
                        s.bottom(place).mb(-grip / 2.).left(px(0.))
                    } else {
                        s.left(place).ml(-grip / 2.).top(px(0.))
                    }
                })
                .size(grip)
                .rounded_full()
                .bg(if disabled {
                    colors.choice.disabled_surface
                } else {
                    rgb(0xffffff)
                })
                .border_2()
                .border_color(solid)
                .when(!disabled, |s| {
                    s.tab_index(0)
                        .cursor_grab()
                        .focus_visible(move |s| s.shadow(colors.ring()))
                        .on_key_down(move |event, window, cx| {
                            let page = (high - low) / 10.;
                            let next = match event.keystroke.key.as_str() {
                                "left" | "down" => value - step,
                                "right" | "up" => value + step,
                                "pagedown" => value - page,
                                "pageup" => value + page,
                                "home" => low,
                                "end" => high,
                                _ => return,
                            };
                            cx.stop_propagation();
                            emit(index, snap(next, &range, step), window, cx);
                        })
                })
        });
        let length = relative((to - from).max(0.));
        let bar = div().absolute().rounded_full().map(|s| {
            if vertical {
                s.bottom(relative(from)).h(length).w(groove).bg(solid)
            } else {
                s.left(relative(from)).w(length).h(groove).bg(solid)
            }
        });
        let inset = (grip - groove) / 2.;
        // The thumb stops half its width inside the groove. One value fills that end as well.
        let cap = (self.values.len() == 1).then(|| {
            let s = div().absolute().rounded_full().bg(solid);
            if vertical {
                s.bottom(-grip / 2.)
                    .h(grip / 2. + groove)
                    .left(inset)
                    .w(groove)
            } else {
                s.left(-grip / 2.)
                    .w(grip / 2. + groove)
                    .top(inset)
                    .h(groove)
            }
        });
        let rail = div()
            .absolute()
            .rounded_full()
            .bg(colors.choice.disabled_edge)
            .map(|s| {
                if vertical {
                    s.top_0().bottom_0().left(inset).w(groove)
                } else {
                    s.left_0().right_0().top(inset).h(groove)
                }
            });
        let inner = div()
            .absolute()
            .map(|s| {
                if vertical {
                    s.top(grip / 2.).bottom(grip / 2.).left_0().w(grip)
                } else {
                    s.left(grip / 2.).right(grip / 2.).top_0().h(grip)
                }
            })
            .children(cap)
            .child(bar.map(|s| {
                if vertical {
                    s.left(inset)
                } else {
                    s.top(inset)
                }
            }))
            .children(thumbs);
        let measured = bounds.clone();
        let track = div()
            .id("track")
            .test_support()
            .relative()
            .flex_none()
            .map(|s| {
                if vertical {
                    s.h_full().w(grip)
                } else {
                    s.w_full().h(grip)
                }
            })
            .child(rail)
            .child(inner)
            .child(
                canvas(move |area, _, _| measured.set(area), |_, _, _, _| {})
                    .absolute()
                    .inset_0(),
            )
            .when(disabled, |s| s.cursor_not_allowed())
            .when(!disabled, |s| {
                let press = {
                    let (active, emit, read) = (active.clone(), emit.clone(), read.clone());
                    move |at: Point<Pixels>, window: &mut Window, cx: &mut App| {
                        let value = read(at, bounds.get());
                        // Ties at the same spot go to the thumb that can still move that way.
                        let thumb = if values.len() == 1 {
                            0
                        } else {
                            let (a, b) = ((value - values[0]).abs(), (value - values[1]).abs());
                            usize::from(b < a || (a == b && value > values[0]))
                        };
                        active.update(cx, |active, _| *active = thumb);
                        emit(thumb, value, window, cx);
                        // A press continues on the keyboard. Keep the page from taking focus.
                        focus[thumb].focus(window, cx);
                        window.prevent_default();
                    }
                };
                s.cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                        press(event.position, window, cx);
                    })
                    .on_drag(Grip(owner), hold)
                    .on_drag_move::<Grip>(move |event, window, cx| {
                        if event.drag(cx).0 == owner {
                            let thumb = *active.read(cx);
                            emit(thumb, read(event.event.position, event.bounds), window, cx);
                        }
                    })
            });
        let ticks = (self.ticks > 1 && !vertical).then(|| {
            div()
                .flex()
                .justify_between()
                .px(grip / 2. - px(1.))
                .children(
                    (0..self.ticks)
                        .map(|_| div().w(px(2.)).h(px(5.)).rounded_full().bg(colors.outline)),
                )
        });
        let written = |values: &[f32]| {
            let values: Vec<_> = values.iter().map(|value| print(*value, step)).collect();
            format!("{}{}", values.join(" – "), self.unit)
        };
        let value = self.show_value.then(|| {
            let ends = [low, high].map(|end| written(&vec![end; self.values.len()]));
            steady(written(&self.values), ends)
                .id("value")
                .test_support()
                .min_w(px(40.))
                .text_size(ui.font_size())
                .line_height(grip)
                .text_color(colors.aside())
                .map(|s| {
                    if vertical {
                        s.text_center()
                    } else {
                        s.text_right()
                    }
                })
        });
        div()
            .id(self.id)
            .test_support()
            .flex()
            .map(|s| {
                if vertical {
                    s.flex_col().h_full().items_center().gap(px(8.))
                } else {
                    s.w_full().items_start().gap(px(12.))
                }
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .gap(px(4.))
                    .child(track)
                    .children(ticks),
            )
            .children(value)
    }
}

#[cfg(test)]
mod tests {
    use super::snap;

    #[test]
    fn values_follow_the_step_grid_and_stay_in_range() {
        assert_eq!(snap(7.4, &(5.0..=20.), 5.), 5.);
        assert_eq!(snap(7.6, &(5.0..=20.), 5.), 10.);
        assert_eq!(snap(99., &(5.0..=20.), 5.), 20.);
        assert_eq!(snap(-3., &(0.0..=1.), 0.1), 0.);
        assert_eq!(snap(0.333, &(0.0..=1.), 0.), 0.333);
    }
}
