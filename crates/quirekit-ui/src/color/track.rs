//! The surfaces of the color editor that are dragged on.

use gpui_kit::{
    Bounds, Corners, CursorStyle, Div, Hsla, Pixels, Point, canvas, div, fill, linear_color_stop,
    linear_gradient, point, prelude::*, px, relative, rgb, size, transparent_black,
};

use super::{swatch::checks, value::Hsb};

/// Side of a thumb.
const THUMB: f32 = 14.;
/// Height of a slider's track.
const TRACK: f32 = 10.;

/// What a pointer drags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    /// Saturation across, brightness up.
    Area,
    Hue,
    Alpha,
}

impl Part {
    /// Over it, or while it is dragged.
    pub(crate) fn cursor(self, held: bool) -> CursorStyle {
        match self {
            Self::Area => CursorStyle::Crosshair,
            _ if held => CursorStyle::ClosedHand,
            _ => CursorStyle::OpenHand,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Area => crate::locale().color.area,
            Self::Hue => crate::locale().color.hue,
            Self::Alpha => crate::locale().color.opacity,
        }
    }

    /// The color with the thumb at `at` in `bounds`.
    pub(crate) fn read(self, color: Hsb, at: Point<Pixels>, bounds: Bounds<Pixels>) -> Hsb {
        let at = at - bounds.origin;
        let share = |at: Pixels, length: Pixels, inset: f32| {
            let room = length - px(inset * 2.);
            if room <= px(0.) {
                return 0.;
            }
            ((at - px(inset)) / room).clamp(0., 1.)
        };
        let along = share(at.x, bounds.size.width, THUMB / 2.);
        match self {
            Self::Area => Hsb {
                saturation: share(at.x, bounds.size.width, 0.),
                brightness: 1. - share(at.y, bounds.size.height, 0.),
                ..color
            },
            Self::Hue => Hsb {
                hue: along * 360.,
                ..color
            },
            Self::Alpha => Hsb {
                alpha: along,
                ..color
            },
        }
    }

    /// The color after a key press on the thumb, if the key moves it.
    pub(crate) fn step(self, color: Hsb, key: &str, large: bool) -> Option<Hsb> {
        let step = if large { 10. } else { 1. };
        let move_by = |across: f32, up: f32| match self {
            Self::Area => Hsb {
                saturation: (color.saturation + across / 100.).clamp(0., 1.),
                brightness: (color.brightness + up / 100.).clamp(0., 1.),
                ..color
            },
            Self::Hue => Hsb {
                hue: (color.hue + across + up).clamp(0., 360.),
                ..color
            },
            Self::Alpha => Hsb {
                alpha: (color.alpha + (across + up) / 100.).clamp(0., 1.),
                ..color
            },
        };
        Some(match key {
            "left" => move_by(-step, 0.),
            "right" => move_by(step, 0.),
            "up" => move_by(0., step),
            "down" => move_by(0., -step),
            "pageup" => move_by(0., 10.),
            "pagedown" => move_by(0., -10.),
            "home" => move_by(-360., 0.),
            "end" => move_by(360., 0.),
            _ => return None,
        })
    }

    /// Its value in words.
    pub(crate) fn words(self, color: Hsb) -> String {
        let percent = |part: f32| (part * 100.).round();
        match self {
            Self::Area => (crate::locale().color.area_value)(
                percent(color.saturation),
                percent(color.brightness),
            ),
            Self::Hue => format!("{}°", color.hue.round()),
            Self::Alpha => format!("{}%", percent(color.alpha)),
        }
    }

    /// The surface and its thumb.
    pub(crate) fn draw(self, color: Hsb, focused: bool) -> Div {
        let solid = rgb(color.value().rgb);
        let (face, left, top) = match self {
            Self::Area => (
                solid,
                relative(color.saturation),
                relative(1. - color.brightness),
            ),
            Self::Hue => (color.pure(), relative(color.hue / 360.), relative(0.5)),
            Self::Alpha => (solid, relative(color.alpha), relative(0.5)),
        };
        let thumb = div()
            .absolute()
            .left(left)
            .top(top)
            .size(px(THUMB))
            .ml(px(-THUMB / 2.))
            .mt(px(-THUMB / 2.))
            .rounded_full()
            .border_2()
            .border_color(rgb(0xffffff))
            .bg(face)
            .when(focused, |s| {
                s.child(
                    div()
                        .absolute()
                        .inset(px(-4.))
                        .rounded_full()
                        .border_2()
                        .border_color(rgb(0x425be1)),
                )
            });
        if self == Self::Area {
            let clear = transparent_black();
            return div()
                .relative()
                .w_full()
                .h(px(232.))
                .child(
                    div()
                        .size_full()
                        .rounded(px(6.))
                        .bg(linear_gradient(
                            90.,
                            linear_color_stop(rgb(0xffffff), 0.),
                            linear_color_stop(color.pure(), 1.),
                        ))
                        .child(div().size_full().rounded(px(6.)).bg(linear_gradient(
                            180.,
                            linear_color_stop(clear, 0.),
                            linear_color_stop(rgb(0x000000), 1.),
                        ))),
                )
                .child(thumb);
        }
        let groove = div()
            .absolute()
            .left_0()
            .right_0()
            .top(px((THUMB - TRACK) / 2.))
            .h(px(TRACK))
            .rounded_full();
        let groove = if self == Self::Hue {
            groove.child(rainbow().size_full())
        } else {
            let solid = Hsla::from(solid);
            groove.child(checks(px(TRACK / 2.))).child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded_full()
                    .bg(linear_gradient(
                        90.,
                        linear_color_stop(solid.alpha(0.), 0.),
                        linear_color_stop(solid, 1.),
                    )),
            )
        };
        div()
            .relative()
            .w_full()
            .h(px(THUMB))
            .child(groove)
            // The thumb stops inside the rounded ends.
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(THUMB / 2.))
                    .right(px(THUMB / 2.))
                    .child(thumb),
            )
    }
}

/// Every hue in order. A gradient has two stops, so this takes one per sixth.
fn rainbow() -> impl IntoElement + Styled {
    canvas(
        |_, _, _| {},
        |bounds, _, window, _| {
            let hue = |sixth: usize| {
                Hsb {
                    hue: sixth as f32 * 60.,
                    saturation: 1.,
                    brightness: 1.,
                    alpha: 1.,
                }
                .pure()
            };
            let scale = window.scale_factor();
            // Whole device pixels leave no seam between two sixths.
            let edge = |sixth: usize| {
                let at = bounds.left() + bounds.size.width * (sixth as f32 / 6.);
                px((f32::from(at) * scale).round() / scale)
            };
            let round = bounds.size.height / 2.;
            for sixth in 0..6 {
                let (from, to) = (edge(sixth), edge(sixth + 1));
                let part = Bounds::new(
                    point(from, bounds.top()),
                    size(to - from, bounds.size.height),
                );
                let end = |at: usize| if sixth == at { round } else { px(0.) };
                let colors = linear_gradient(
                    90.,
                    linear_color_stop(hue(sixth), 0.),
                    linear_color_stop(hue(sixth + 1), 1.),
                );
                window.paint_quad(fill(part, colors).corner_radii(Corners {
                    top_left: end(0),
                    bottom_left: end(0),
                    top_right: end(5),
                    bottom_right: end(5),
                }));
            }
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::ColorValue;

    #[test]
    fn thumbs_follow_the_pointer_and_stop_at_the_ends() {
        let blue = Hsb::from(ColorValue::from(0x3e63dd));
        let bounds = Bounds::new(point(px(10.), px(20.)), size(px(214.), px(100.)));
        let at = |part: Part, x: f32, y: f32| part.read(blue, point(px(x), px(y)), bounds);
        let corner = at(Part::Area, 500., -5.);
        assert_eq!((corner.saturation, corner.brightness), (1., 1.));
        assert_eq!(corner.hue, blue.hue);
        assert_eq!(at(Part::Hue, 10., 20.).hue, 0.);
        assert_eq!(at(Part::Hue, 117., 20.).hue, 180.);
        assert_eq!(at(Part::Hue, 400., 20.).hue, 360.);
        assert_eq!(at(Part::Alpha, 117., 20.).alpha, 0.5);
    }

    #[test]
    fn keys_move_a_thumb_in_steps() {
        let blue = Hsb::from(ColorValue::from(0x3e63dd));
        let next = Part::Area.step(blue, "up", true).unwrap();
        assert!((next.brightness - blue.brightness - 0.1).abs() < 1e-5);
        assert_eq!(Part::Hue.step(blue, "home", false).unwrap().hue, 0.);
        assert_eq!(Part::Alpha.step(blue, "right", false).unwrap().alpha, 1.);
        assert!(Part::Hue.step(blue, "a", false).is_none());
    }
}
