use super::{Colors, mix};
use gpui_kit::{BoxShadow, Hsla, Rgba, hsla, point, px};

fn layer(color: Hsla, y: f32, blur: f32, spread: f32, inset: bool) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), px(y)),
        blur_radius: px(blur),
        spread_radius: px(spread),
        inset,
    }
}

/// Light comes from above: a face above the page casts a short shadow instead of
/// having an outline.
impl Colors {
    fn shade(self, alpha: f32) -> Hsla {
        if self.dark {
            hsla(0., 0., 0., alpha)
        } else {
            hsla(222. / 360., 0.47, 0.11, alpha)
        }
    }

    /// A filled button. The shadow keeps the hue of the face instead of turning gray.
    pub(crate) fn lit(self, face: Rgba) -> Vec<BoxShadow> {
        let cast = mix(face, gpui_kit::rgb(0x0b1220), 0.45);
        vec![
            layer(
                cast.alpha(if self.dark { 0.5 } else { 0.34 }).into(),
                1.,
                2.,
                0.,
                false,
            ),
            layer(
                hsla(0., 0., 1., if self.dark { 0.28 } else { 0.2 }),
                1.,
                0.,
                0.,
                true,
            ),
        ]
    }

    /// A face a little above what is around it, such as a thumb, a card or the
    /// selected segment. The shadow falls downwards and draws no edge.
    pub fn raised(self) -> Vec<BoxShadow> {
        if self.dark {
            vec![
                layer(self.shade(0.32), 2., 4., 0., false),
                layer(hsla(0., 0., 1., 0.06), 2., 6., -3., true),
            ]
        } else {
            vec![
                layer(self.shade(0.08), 1., 2., 0., false),
                layer(self.shade(0.04), 1., 1., 0., false),
            ]
        }
    }

    /// A face that fills a larger area. The shadow is wider and fainter than a control's.
    pub fn floating(self) -> Vec<BoxShadow> {
        if self.dark {
            vec![
                layer(self.shade(0.35), 2., 8., 0., false),
                layer(hsla(0., 0., 1., 0.06), 1., 0., 0., true),
            ]
        } else {
            vec![
                layer(self.shade(0.06), 0., 0., 1., false),
                layer(self.shade(0.06), 2., 8., 0., false),
            ]
        }
    }

    /// Keyboard focus around a control. It takes no space, so nothing moves. The ring is
    /// painted as a full face, so the control needs an opaque one of its own.
    pub(crate) fn ring(self) -> Vec<BoxShadow> {
        vec![layer(self.accent.into(), 0., 0., 2., false)]
    }

    /// Keyboard focus close around a small symbol.
    pub(crate) fn fine_ring(self) -> Vec<BoxShadow> {
        vec![layer(self.accent.into(), 0., 0., 1., true)]
    }

    /// Keyboard focus inside a control without a face, or next to a clipping edge.
    pub(crate) fn inner_ring(self) -> Vec<BoxShadow> {
        vec![layer(self.accent.into(), 0., 0., 2., true)]
    }

    /// The face of a raised control.
    pub fn raised_face(self) -> Rgba {
        if self.dark { self.subtle } else { self.surface }
    }
}
