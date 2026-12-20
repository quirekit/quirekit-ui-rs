use super::IconName;
use crate::ToolStyle;
use gpui_kit::{
    App, IntoElement, Pixels, RenderOnce, Rgba, Window, div, prelude::*, px, relative, rgb, svg,
};

/// An icon whose color layer shows the document color it applies, such as text color or highlight.
#[derive(IntoElement)]
pub struct AccentIcon {
    icon: IconName,
    accent: Rgba,
    edge: Option<Rgba>,
    size: Pixels,
}

impl AccentIcon {
    /// Icons without a color layer are drawn in the text color only.
    pub fn new(icon: IconName, accent: Rgba) -> Self {
        Self {
            icon,
            accent,
            edge: None,
            size: px(16.),
        }
    }

    /// The icon on a toolbar, where a dark document color needs an edge to
    /// stay visible on a dark surface.
    pub(crate) fn document(icon: IconName, color: u32, style: ToolStyle) -> Self {
        let edge = style.colors.dark.then(|| style.colors.text.opacity(0.4));
        Self::new(icon, rgb(color)).edge(edge)
    }

    /// Side length.
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    /// Outline the color bar so a dark color stays visible on a dark toolbar.
    pub(crate) fn edge(mut self, edge: Option<Rgba>) -> Self {
        self.edge = edge;
        self
    }
}

impl RenderOnce for AccentIcon {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let ink = window.text_style().color;
        let layer = |path| svg().path(path).absolute().inset_0().size(self.size);
        let base = div().relative().flex_none().size(self.size);
        if !self.icon.has_accent() {
            return base.child(layer(self.icon.asset().into()).text_color(ink));
        }
        base.child(layer(self.icon.layer("glyph")).text_color(ink))
            .when_some(self.edge, |icon, edge| {
                // One pixel around the bar at x 3.75..20.25, y 19.25..21.75 of the 24 grid.
                icon.child(
                    div()
                        .absolute()
                        .left(relative(3.75 / 24.))
                        .top(relative(19.25 / 24.))
                        .w(relative(16.5 / 24.))
                        .h(relative(2.5 / 24.))
                        .child(div().absolute().inset(px(-1.)).rounded(px(2.)).bg(edge)),
                )
            })
            .child(layer(self.icon.layer("accent")).text_color(self.accent))
    }
}
