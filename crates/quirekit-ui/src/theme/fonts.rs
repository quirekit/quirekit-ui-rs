//! The weight of labels, and the font Chinese text of the interface is set in.

use gpui_kit::base::{Root, RootPlugin};
use gpui_kit::{
    App, Context, Div, Empty, FontFallbacks, FontWeight, IntoElement, Render, Stateful, Styled,
    Window,
};

/// The weight of labels and small headings, between regular and semibold. Use
/// this in place of `FontWeight::MEDIUM`: Apple's fonts report their medium face
/// to GPUI as 530, and asking for 500 finds the regular one.
pub const MEDIUM: FontWeight = FontWeight(if APPLE { 530. } else { 500. });

const APPLE: bool = cfg!(any(target_os = "macos", target_os = "ios"));

/// The cut of PingFang that browsers use. Apple's system font hands Chinese text
/// to another one.
const CHINESE: &str = "PingFang SC";

struct Fonts;

/// Sets the fonts of every window opened from now on.
pub(super) fn register(cx: &mut App) {
    if APPLE {
        Root::register_plugin(cx, |_, _| Fonts);
    }
}

impl RootPlugin for Fonts {
    fn style(&self, surface: &mut Stateful<Div>, _: &mut Window, _: &mut App) {
        surface.style().text.font_fallbacks = Some(FontFallbacks::from_fonts(vec![CHINESE.into()]));
    }

    fn has_open_layers(&self, _: &App) -> bool {
        false
    }
}

impl Render for Fonts {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}
