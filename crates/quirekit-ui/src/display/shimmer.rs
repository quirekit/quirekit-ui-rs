use crate::{Colors, Controls, theme::mix};
use gpui_kit::{
    Animation, AnimationExt, App, ElementId, HighlightStyle, SharedString, StyledText, Window, div,
    prelude::*,
};
use std::time::Duration;

/// One sweep, and how many steps a second it is drawn in.
const SWEEP: Duration = Duration::from_millis(1920);
const STEPS: f32 = 15.;
/// Half the width of the light, in characters.
const REACH: f32 = 4.;

/// A label for work in progress, with light moving across it. It inherits the font and stays
/// still when the system asks for reduced motion.
#[derive(IntoElement)]
pub struct Shimmer {
    id: ElementId,
    text: SharedString,
    colors: Colors,
}

impl Controls {
    /// The id must differ from other labels in the same parent.
    pub fn shimmer(self, id: impl Into<ElementId>, text: impl Into<SharedString>) -> Shimmer {
        Shimmer {
            id: id.into(),
            text: text.into(),
            colors: self.colors,
        }
    }
}

impl RenderOnce for Shimmer {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, text, colors } = self;
        let line = div().min_w_0().truncate();
        if cx.reduce_motion() {
            return line
                .text_color(colors.menu_ink())
                .child(text)
                .into_any_element();
        }
        let count = text.chars().count() as f32;
        let sweep = Animation::new(SWEEP).repeat_synced().with_max_fps(STEPS);
        line.text_color(colors.muted)
            .with_animation(id, sweep, move |line, phase| {
                let center = phase * (count + REACH * 2.) - REACH;
                let lit = text
                    .char_indices()
                    .enumerate()
                    .filter_map(|(at, (byte, c))| {
                        let near = 1. - (at as f32 + 0.5 - center).abs() / REACH;
                        let style = HighlightStyle {
                            color: Some(mix(colors.muted, colors.text, near).into()),
                            ..HighlightStyle::default()
                        };
                        (near > 0.).then_some((byte..byte + c.len_utf8(), style))
                    });
                let lit: Vec<_> = lit.collect();
                line.child(StyledText::new(text.clone()).with_highlights(lit))
            })
            .into_any_element()
    }
}
