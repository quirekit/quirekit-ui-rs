//! Samples of line styles, and a grid of them to choose one from.

use std::rc::Rc;

use gpui_kit::{
    App, Bounds, ElementId, Hsla, PathBuilder, Pixels, Role, SharedString, TestSupportExt, Window,
    canvas, div, point, prelude::*, px,
};

use crate::{ToolStyle, Tooltip};

/// How a sample line is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineSample {
    /// Lengths of the strokes and the gaps between them; empty for a whole
    /// line.
    pub dashes: &'static [f32],
    /// Twice as thick.
    pub heavy: bool,
    /// Two lines.
    pub double: bool,
    /// A wavy line.
    pub wave: bool,
    /// No line: a short mark stands for it.
    pub none: bool,
}

/// The box a sample is drawn in; the line keeps to its width.
const SAMPLE: (f32, f32) = (72., 20.);
/// Where the line starts and ends in the box, and its height there.
const SPAN: (f32, f32) = (4., 68.);
const LEVEL: f32 = 8.;
/// Half the width of the mark for no line, in pixels.
const MARK: f32 = 3.;
/// Half a wave's length, and how far its curve is pulled off the line.
const WAVE: (f32, f32) = (8., 4.);

impl LineSample {
    fn paint(self, bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
        let scale = f32::from(bounds.size.width) / SAMPLE.0;
        let top = (f32::from(bounds.size.height) - SAMPLE.1 * scale) / 2.;
        let width = if self.heavy { 2. } else { 1. };
        let device = window.scale_factor();
        // Straight lines lie on whole device pixels, like the text's own.
        if self.none {
            let center = bounds.center();
            let mut path = PathBuilder::stroke(px(1.));
            path.move_to(point(center.x - px(MARK), center.y));
            path.line_to(point(center.x + px(MARK), center.y));
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
            return;
        }
        let snap = |y: f32| ((y - width / 2.) * device).round() / device + width / 2.;
        for line in 0..if self.double { 2 } else { 1 } {
            let y = f32::from(bounds.top()) + top + (LEVEL + line as f32 * 5.) * scale;
            let x = |x: f32| bounds.left() + px(x * scale);
            let mut path = PathBuilder::stroke(px(width));
            if self.wave {
                path.move_to(point(x(SPAN.0), px(y)));
                let steps = ((SPAN.1 - SPAN.0) / WAVE.0) as usize;
                for step in 0..steps {
                    let from = SPAN.0 + step as f32 * WAVE.0;
                    let pull = if step % 2 == 0 { -WAVE.1 } else { WAVE.1 };
                    path.curve_to(
                        point(x(from + WAVE.0), px(y)),
                        point(x(from + WAVE.0 / 2.), px(y + pull * scale)),
                    );
                }
            } else {
                if !self.dashes.is_empty() {
                    let dashes: Vec<_> = self.dashes.iter().map(|dash| px(*dash)).collect();
                    path = path.dash_array(&dashes);
                }
                let y = px(snap(y));
                path.move_to(point(x(SPAN.0), y));
                path.line_to(point(x(SPAN.1), y));
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        }
    }
}

/// One line style to choose, named for its tooltip and assistive technology.
#[derive(Clone, Debug)]
pub struct LineChoice<T> {
    /// What the host receives.
    pub value: T,
    /// The name for screen readers.
    pub label: SharedString,
    /// How it is drawn.
    pub sample: LineSample,
}

/// A grid of line styles, four to a row, for a popover 288 wide.
pub fn line_choices<T: Copy + PartialEq + 'static>(
    id: impl Into<ElementId>,
    options: impl IntoIterator<Item = LineChoice<T>>,
    current: Option<T>,
    style: impl Into<ToolStyle>,
    on_change: impl Fn(&T, &mut Window, &mut App) + 'static,
) -> impl IntoElement + Styled {
    let colors = style.into().colors;
    let tool = colors.tool();
    let change = Rc::new(on_change);
    div()
        .id(id)
        .test_support()
        .role(Role::ListBox)
        .grid()
        .p(px(4.))
        .grid_cols(4)
        .gap(px(4.))
        .children(options.into_iter().enumerate().map(|(index, option)| {
            let LineChoice {
                value,
                label,
                sample,
            } = option;
            let selected = current == Some(value);
            let ink: Hsla = colors.text.into();
            let change = change.clone();
            div()
                .id(index)
                .test_support()
                .role(Role::ListBoxOption)
                .aria_label(label.clone())
                .aria_selected(selected)
                .h(px(34.))
                .px(px(8.))
                .flex()
                .items_center()
                .rounded(px(4.))
                .cursor_pointer()
                .when(selected, |s| s.bg(tool.selected))
                .when(!selected, |s| s.hover(|s| s.bg(tool.hover)))
                .tooltip(Tooltip::new(label).build())
                .on_click(move |_, window, cx| change(&value, window, cx))
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| sample.paint(bounds, ink, window),
                    )
                    .w_full()
                    .h(px(20.)),
                )
        }))
}
