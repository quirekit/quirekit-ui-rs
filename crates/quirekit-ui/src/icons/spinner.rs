use crate::Colors;
use gpui_kit::{
    App, ElementId, IntoElement, Pixels, RenderOnce, Rgba, Role, SharedString, TimedTransformation,
    Transformation, Window, div, prelude::*, px, svg,
};
use std::time::Duration;

/// Side length of a [`Spinner`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SpinnerSize {
    /// 12 pixels, beside a note.
    Tiny,
    /// 16 pixels, beside compact text.
    Small,
    /// 20 pixels.
    #[default]
    Medium,
    /// 24 pixels.
    Large,
}

impl SpinnerSize {
    fn side(self) -> Pixels {
        px(match self {
            Self::Tiny => 12.,
            Self::Small => 16.,
            Self::Medium => 20.,
            Self::Large => 24.,
        })
    }
}

/// Progress without a known end. It stays still when the system asks for reduced motion.
#[derive(IntoElement)]
pub struct Spinner {
    label: SharedString,
    colors: Colors,
    size: SpinnerSize,
    ink: Option<Rgba>,
    show_label: bool,
}

impl Spinner {
    /// `label` says what is in progress and is always read by assistive technology.
    pub fn new(label: impl Into<SharedString>, colors: Colors) -> Self {
        Self {
            label: label.into(),
            colors,
            size: SpinnerSize::default(),
            ink: None,
            show_label: false,
        }
    }

    /// Choose another size.
    pub fn size(mut self, size: SpinnerSize) -> Self {
        self.size = size;
        self
    }

    /// Replace the action color of the moving arc.
    pub fn color(mut self, color: Rgba) -> Self {
        self.ink = Some(color);
        self
    }

    /// Show the label beside the ring.
    pub fn show_label(mut self) -> Self {
        self.show_label = true;
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let side = self.size.side();
        let ring = |path: &'static str| svg().path(path).absolute().inset_0().size(side);
        let arc = ring("quirekit/progress/arc.svg")
            .text_color(self.ink.unwrap_or(self.colors.primary))
            .with_timed_transformation(TimedTransformation::rotation(
                Duration::from_millis(900),
                Transformation::default(),
            ));
        div()
            .id(ElementId::from(self.label.clone()))
            .role(Role::ProgressIndicator)
            .aria_label(self.label.clone())
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .relative()
                    .flex_none()
                    .size(side)
                    .child(ring("quirekit/progress/track.svg").text_color(self.colors.line))
                    .child(arc),
            )
            .when(self.show_label, |row| {
                row.child(div().text_size(px(13.)).child(self.label))
            })
    }
}
