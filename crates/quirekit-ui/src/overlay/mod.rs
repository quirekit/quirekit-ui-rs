//! Surfaces above the page. Depth comes from brightness and a soft shadow, not an outline.
mod combobox;
mod confirm;
mod context;
mod dialog;
mod floating;
mod focus;
mod grid;
mod hover;
mod menu;
mod popover;
mod pull;
mod select;
mod split;
mod toast;
mod tooltip;

pub use combobox::Combobox;
pub use confirm::Confirm;
pub use context::ContextMenu;
pub(crate) use dialog::bind;
pub use dialog::{Dialog, DialogSize, Side};
pub use floating::FloatingPanel;
pub(crate) use focus::hold_focus;
pub use grid::GridPicker;
pub use hover::HoverCard;
pub(crate) use menu::measure;
pub use menu::{Menu, MenuHandle, MenuItem};
pub use popover::Popover;
pub use select::Select;
pub use split::SplitButton;
pub use toast::Toast;
pub use tooltip::Tooltip;

use crate::{Colors, Controls};
use gpui_kit::{
    Animation, AnimationExt, AnyElement, App, Bounds, BoxShadow, Div, ElementId, Pixels,
    base::{Align, POPUP_PRIORITY, Placement, Positioner},
    deferred, div, hsla, point,
    prelude::*,
    px,
};
use std::time::Duration;

/// Distance between a trigger and the surface it opens.
pub(crate) const GAP: f32 = 4.;

pub(crate) fn shadows(colors: Colors, modal: bool) -> Vec<BoxShadow> {
    let layer = |y: f32, blur: f32, alpha: f32| BoxShadow {
        color: if colors.dark {
            hsla(0., 0., 0., alpha)
        } else {
            hsla(222. / 360., 0.47, 0.11, alpha)
        },
        offset: point(px(0.), px(y)),
        blur_radius: px(blur),
        spread_radius: px(0.),
        inset: false,
    };
    // A dark shadow hardly shows on a dark page, so light catches the upper edge instead.
    let edge = |alpha: f32| BoxShadow {
        color: hsla(0., 0., 1., alpha),
        offset: point(px(0.), px(2.)),
        blur_radius: px(6.),
        spread_radius: px(-3.),
        inset: true,
    };
    match (colors.dark, modal) {
        (false, false) => vec![layer(12., 32., 0.12), layer(2., 8., 0.08)],
        (false, true) => vec![layer(24., 64., 0.18), layer(8., 24., 0.1)],
        (true, false) => vec![layer(16., 40., 0.48), edge(0.08)],
        (true, true) => vec![layer(28., 72., 0.6), edge(0.1)],
    }
}

impl Controls {
    /// The shared face of a menu, a list and a popover.
    pub fn overlay(self) -> Div {
        div()
            .bg(self.colors.overlay)
            .text_color(self.colors.text)
            .text_size(self.font_size())
            .rounded(px(8.))
            .shadow(shadows(self.colors, false))
    }
}

/// Fade a surface in once when it mounts. Closing stays immediate.
pub(crate) fn appear<E: IntoElement + Styled + 'static>(
    surface: E,
    id: impl Into<ElementId>,
    cx: &App,
) -> AnyElement {
    fade(surface, id, crate::motion::FEEDBACK, cx)
}

/// Place a surface below what opens it, or above where there is no room below.
/// It never covers the opener, which stays usable.
pub(crate) fn beside(opener: Bounds<Pixels>, surface: impl IntoElement) -> impl IntoElement {
    apart(opener, GAP, surface)
}

/// [`beside`] at another distance.
pub(crate) fn apart(
    opener: Bounds<Pixels>,
    gap: f32,
    surface: impl IntoElement,
) -> impl IntoElement {
    deferred(
        Positioner::side(opener)
            .placement(Placement::Bottom)
            .align(Align::Start)
            .offset(px(gap))
            .margin(px(8.))
            .occlude()
            .child(surface),
    )
    .with_priority(POPUP_PRIORITY)
}

/// Run a short entrance on the view that renders the surface; it ends after `duration`.
pub(crate) fn fade<E: IntoElement + Styled + 'static>(
    surface: E,
    id: impl Into<ElementId>,
    duration: Duration,
    cx: &App,
) -> AnyElement {
    if cx.reduce_motion() {
        return surface.into_any_element();
    }
    let easing = crate::motion::enter();
    surface
        .with_animation(
            id,
            Animation::new(duration).with_easing(move |t| easing.sample(t)),
            |surface, progress| surface.opacity(progress),
        )
        .into_any_element()
}

/// Move a highlight through a list of rows, skipping the ones that cannot be chosen.
/// Without a highlight, forward starts at the first row and backward at the last.
pub fn step(enabled: &[bool], from: Option<usize>, forward: bool) -> Option<usize> {
    let count = enabled.len();
    (1..=count)
        .map(|offset| match (from, forward) {
            (Some(at), true) => (at + offset) % count,
            (Some(at), false) => (at + count - offset) % count,
            (None, true) => offset - 1,
            (None, false) => count - offset,
        })
        .find(|&index| enabled[index])
}

#[cfg(test)]
mod tests {
    use super::step;

    #[test]
    fn stepping_wraps_and_skips_unavailable_rows() {
        let rows = [false, true, false, true];
        assert_eq!(step(&rows, None, true), Some(1));
        assert_eq!(step(&rows, None, false), Some(3));
        assert_eq!(step(&rows, Some(1), true), Some(3));
        assert_eq!(step(&rows, Some(3), true), Some(1));
        assert_eq!(step(&rows, Some(1), false), Some(3));
        assert_eq!(step(&[false, false], Some(0), true), None);
        assert_eq!(step(&[], None, true), None);
    }
}
