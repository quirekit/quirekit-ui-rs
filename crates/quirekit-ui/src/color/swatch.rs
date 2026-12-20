//! Small samples of a color.

use gpui_kit::{
    Div, Hsla, PathBuilder, Pixels, Rgba, canvas, checkerboard, div, point, prelude::*, px, rgb,
};

use super::ColorValue;
use crate::Colors;

/// Squares that show through a color that is not solid.
pub(super) fn checks(radius: Pixels) -> Div {
    let squares = checkerboard(rgb(0xc8ccd4), 4.);
    div()
        .absolute()
        .inset_0()
        .rounded(radius)
        .bg(rgb(0xffffff))
        .child(div().size_full().rounded(radius).bg(squares))
}

/// A sample of `color`, or a red stroke for none.
pub(super) fn sample(colors: Colors, color: Option<ColorValue>, radius: Pixels) -> Div {
    let chip = div()
        .relative()
        .flex_none()
        .overflow_hidden()
        .rounded(radius);
    let Some(color) = color else {
        return chip
            .rounded(px(4.))
            .bg(colors.choice.page)
            .border_1()
            .border_color(colors.choice.disabled_edge)
            .child(slash(colors.choice.danger).size_full());
    };
    let face = div()
        .absolute()
        .inset_0()
        .rounded(radius)
        .bg(Hsla::from(color));
    chip.when(color.alpha < 255, |s| s.child(checks(radius)))
        .child(face)
        // Pale colors stay plain on paper, as a row of them reads well without outlines.
        .when(
            color.rgb == 0xffffff || colors.dark && vanishes(colors, color.rgb),
            |s| s.border_1().border_color(colors.choice.disabled_edge),
        )
}

/// Whether a thin line of this color can hardly be seen on the page.
fn vanishes(colors: Colors, color: u32) -> bool {
    let light = |color: Rgba| {
        let part = |part: f32| part.powf(2.2);
        0.2126 * part(color.r) + 0.7152 * part(color.g) + 0.0722 * part(color.b) + 0.05
    };
    let (line, page) = (light(rgb(color)), light(colors.choice.page));
    line.max(page) / line.min(page) < 1.5
}

/// One color to choose, with a ring around the chosen one.
pub(crate) fn chip(colors: Colors, color: u32, selected: bool) -> Div {
    let ring: Hsla = match vanishes(colors, color) {
        true => colors.outline.into(),
        false => rgb(color).into(),
    };
    let radius = px(if selected { 3. } else { 4. });
    div()
        .when(selected, |s| {
            s.rounded(px(4.)).border_1().border_color(ring).p(px(2.))
        })
        .child(sample(colors, Some(color.into()), radius).size_full())
}

fn slash(ink: Rgba) -> impl IntoElement + Styled {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let mut path = PathBuilder::stroke(px(2.));
            path.move_to(point(bounds.left() + px(1.), bounds.bottom() - px(1.)));
            path.line_to(point(bounds.right() - px(1.), bounds.top() + px(1.)));
            if let Ok(path) = path.build() {
                window.paint_path(path, ink);
            }
        },
    )
}
