use crate::{ControlSize, Controls, Tone, steady};
use gpui_kit::{
    App, Easing, ElementId, PathBuilder, Pixels, Rgba, Role, SharedString, Svg, TestSupportExt,
    TimedTransformation, Transformation, Window, canvas, div, point, prelude::*, px, relative, svg,
};
use std::f32::consts::TAU;
use web_time::{Duration, Instant};

/// Progress toward a known end, as a bar or a ring. Without a value it keeps moving.
#[derive(IntoElement)]
pub struct Progress {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    value: Option<f32>,
    tone: Tone,
    caption: Option<SharedString>,
    circle: bool,
    show_value: bool,
}

/// A placeholder with the shape of the content that is loading.
#[derive(IntoElement)]
pub struct Skeleton {
    ui: Controls,
    width: Option<f32>,
    height: f32,
    circle: bool,
}

impl Controls {
    /// The value runs from 0 to 1. Pass `None` while the end is unknown.
    pub fn progress(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: impl Into<Option<f32>>,
    ) -> Progress {
        Progress {
            ui: self,
            id: id.into(),
            label: label.into(),
            value: value.into().map(|value| value.clamp(0., 1.)),
            tone: Tone::Primary,
            caption: None,
            circle: false,
            show_value: false,
        }
    }

    /// One line of text by default. It fills the container unless it has a width.
    pub fn skeleton(self) -> Skeleton {
        Skeleton {
            ui: self,
            width: None,
            height: 14.,
            circle: false,
        }
    }
}

impl Progress {
    setters! {
        /// The meaning its color carries.
        value tone: Tone;
        /// Show the label and this text above the bar, such as a file size.
        maybe caption: SharedString;
        /// Draw a ring in place of a bar.
        flag circle;
        /// Print the percentage beside the bar or inside the ring.
        flag show_value;
    }
}

impl Skeleton {
    setters! {
        /// Width in logical pixels.
        some width: f32;
        /// Height in logical pixels.
        value height: f32;
        /// A portrait. The height is also its diameter.
        flag circle;
    }
}

/// Time in which a bar covers about two thirds of the distance to its value.
const FOLLOW: f32 = 0.04;

struct Follow {
    shown: f32,
    at: Option<Instant>,
}

/// Ease toward a value that may change on every frame, such as during a drag. A timed
/// transition would start over on each change and hardly move until the changes stop.
fn follow(id: impl Into<ElementId>, target: f32, window: &mut Window, cx: &mut App) -> f32 {
    let state = window.use_keyed_state(id.into(), cx, |_, _| Follow {
        shown: target,
        at: None,
    });
    let now = Instant::now();
    let still = cx.reduce_motion();
    let shown = state.update(cx, |state, _| {
        let passed = state.at.map_or(1. / 120., |at| (now - at).as_secs_f32());
        state.shown += (target - state.shown) * (1. - (-passed / FOLLOW).exp());
        let arrived = still || (target - state.shown).abs() < 0.001;
        if arrived {
            state.shown = target;
        }
        state.at = (!arrived).then_some(now);
        state.shown
    });
    if shown != target {
        window.request_animation_frame();
    }
    shown
}

/// Draw a shape whose width comes from layout. The window moves such a shape by itself, so the
/// page is not rendered again for each frame of an endless animation.
fn measured(shape: impl FnOnce(Pixels) -> Svg + 'static) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let mut shape = shape(bounds.size.width).into_any_element();
            shape.prepaint_as_root(bounds.origin, bounds.size.into(), window, cx);
            shape
        },
        |_, mut shape, window, cx| shape.paint(window, cx),
    )
    .absolute()
    .inset_0()
}

/// A filled bar or block drawn as one sprite.
fn block(width: Pixels, height: Pixels, radius: Pixels) -> Svg {
    let (w, h, r) = (width.as_f32(), height.as_f32(), radius.as_f32());
    let data = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}"><rect width="{w}" height="{h}" rx="{r}"/></svg>"#
    );
    svg().data(data.as_bytes()).w(width).h(height)
}

/// A quarter of a ring that turns without end.
fn turning(side: Pixels, stroke: Pixels, color: Rgba) -> Svg {
    let (s, w) = (side.as_f32(), stroke.as_f32());
    let (c, r, top, right) = (s / 2., (s - w) / 2., w / 2., s - w / 2.);
    let data = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {s} {s}" fill="none" stroke="black" stroke-width="{w}" stroke-linecap="round"><path d="M{c} {top}A{r} {r} 0 0 1 {right} {c}"/></svg>"#
    );
    svg()
        .data(data.as_bytes())
        .absolute()
        .inset_0()
        .size(side)
        .text_color(color)
        .with_timed_transformation(TimedTransformation::rotation(
            Duration::from_millis(1100),
            Transformation::default(),
        ))
}

fn ring(side: Pixels, stroke: Pixels, from: f32, sweep: f32, color: Rgba) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            if sweep <= 0. {
                return;
            }
            let center = bounds.center();
            let radius = (side - stroke) / 2.;
            let at = |turn: f32| {
                let angle = (turn - 0.25) * TAU;
                point(
                    center.x + radius * angle.cos(),
                    center.y + radius * angle.sin(),
                )
            };
            // Short chords look round. A full ring overlaps its start, which hides the seam.
            let sweep = if sweep < 1. { sweep } else { 1.01 };
            let steps = (sweep * 96.).ceil().max(2.) as usize;
            let mut path = PathBuilder::stroke(stroke);
            path.move_to(at(from));
            for step in 1..=steps {
                path.line_to(at(from + sweep * step as f32 / steps as f32));
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
            if sweep < 1. {
                for turn in [from, from + sweep] {
                    let cap =
                        gpui_kit::Bounds::centered_at(at(turn), gpui_kit::size(stroke, stroke));
                    window.paint_quad(gpui_kit::fill(cap, color).corner_radii(stroke / 2.));
                }
            }
        },
    )
    .absolute()
    .inset_0()
}

impl RenderOnce for Progress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let solid = colors.tone(self.tone).solid;
        let groove = colors.rule();
        let value = self
            .value
            .map(|value| follow((self.id.clone(), "value"), value, window, cx));
        let text = self.value.map(|value| format!("{:.0}%", value * 100.));
        let root = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::ProgressIndicator)
            .aria_label(self.label.clone())
            .when_some(self.value, |s, value| {
                s.aria_numeric_value(f64::from(value) * 100.)
                    .aria_min_numeric_value(0.)
                    .aria_max_numeric_value(100.)
            });
        if self.circle {
            let (side, stroke) = match self.ui.size {
                ControlSize::Xs | ControlSize::Sm => (48., 4.),
                ControlSize::Md => (72., 6.),
                ControlSize::Lg | ControlSize::Xl => (96., 8.),
            };
            let (side, stroke) = (px(side), px(stroke));
            let arc = match value {
                Some(value) => ring(side, stroke, 0., value, solid).into_any_element(),
                None => turning(side, stroke, solid).into_any_element(),
            };
            return root
                .relative()
                .flex_none()
                .size(side)
                .flex()
                .items_center()
                .justify_center()
                .child(ring(side, stroke, 0., 1., groove))
                .child(arc)
                .when(self.show_value, |s| {
                    s.children(text.map(|text| {
                        steady(text, ["100%"])
                            .text_center()
                            .text_size(px(match stroke.as_f32() {
                                4. => 11.,
                                6. => 12.,
                                _ => 14.,
                            }))
                            .line_height(px(18.))
                            .font_weight(crate::MEDIUM)
                    }))
                })
                .into_any_element();
        }
        let thick = px(match self.ui.size {
            ControlSize::Xs | ControlSize::Sm => 4.,
            ControlSize::Md => 6.,
            ControlSize::Lg | ControlSize::Xl => 8.,
        });
        let fill = match value {
            Some(value) => div()
                .h(thick)
                .rounded_full()
                .bg(solid)
                .when(value > 0., |s| s.min_w(thick))
                .w(relative(value))
                .into_any_element(),
            None => measured(move |width| {
                let part = width * 0.35;
                block(part, thick, thick / 2.)
                    .text_color(solid)
                    .with_timed_transformation(
                        TimedTransformation::new(Duration::from_millis(1400))
                            .to(Transformation::translate(point(width - part, px(0.))))
                            .with_easing(Easing::EaseInOut)
                            .alternate(),
                    )
            })
            .into_any_element(),
        };
        root.w_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .when_some(self.caption, |s, caption| {
                s.child(
                    div()
                        .flex()
                        .justify_between()
                        .gap(px(12.))
                        .text_size(px(13.))
                        .line_height(px(21.))
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .font_weight(crate::MEDIUM)
                                .child(self.label),
                        )
                        .child(
                            div()
                                .flex_none()
                                .text_size(px(12.))
                                .text_color(colors.menu_ink())
                                .child(caption),
                        ),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .h(thick)
                            .rounded_full()
                            .overflow_hidden()
                            .bg(groove)
                            .child(fill),
                    )
                    .when(self.show_value, |s| {
                        s.children(text.map(|text| {
                            steady(text, ["100%"])
                                .text_right()
                                .text_size(px(12.))
                                .text_color(colors.menu_ink())
                        }))
                    }),
            )
            .into_any_element()
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let color = self.ui.colors.track;
        let height = px(self.height);
        let radius = if self.circle { height / 2. } else { px(4.) };
        let breathe = move |width: Pixels| {
            block(width, height, radius)
                .text_color(color)
                .with_timed_transformation(
                    TimedTransformation::new(Duration::from_millis(1600))
                        .to(Transformation::alpha(0.44))
                        .with_easing(Easing::EaseInOut)
                        .alternate(),
                )
        };
        let frame = div().relative().flex_none().h(height);
        match (self.circle, self.width) {
            (true, _) => frame.w(height).child(breathe(height)),
            (false, Some(width)) => frame.w(px(width)).child(breathe(px(width))),
            (false, None) => frame.w_full().child(measured(breathe)),
        }
    }
}
