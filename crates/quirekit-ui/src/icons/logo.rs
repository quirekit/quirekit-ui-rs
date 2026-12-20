use gpui_kit::{
    App, ElementId, IntoElement, Pixels, RenderOnce, Role, Window, component::ActiveTheme, div,
    prelude::*, px, rgb, svg,
};

/// Brand blue stays the same on both themes when it fills the tile.
const BRAND: u32 = 0x4b67f2;
const BRAND_ON_DARK: u32 = 0x9aaaff;

/// The QuireKit mark, alone or on the blue tile used for app icons.
#[derive(IntoElement)]
pub struct Logo {
    tile: bool,
    size: Pixels,
}

impl Logo {
    /// The bare mark. Its blue lightens on a dark page.
    pub fn mark() -> Self {
        Self {
            tile: false,
            size: px(24.),
        }
    }

    /// A white mark on a rounded blue tile.
    pub fn tile() -> Self {
        Self {
            tile: true,
            size: px(32.),
        }
    }

    /// Side length.
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for Logo {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mark = svg().path("quirekit/brand/mark.svg").flex_none();
        let frame = div()
            .id(ElementId::from("quirekit-logo"))
            .role(Role::Image)
            .aria_label("QuireKit")
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(self.size);
        if self.tile {
            frame
                .rounded(self.size * (5.33 / 32.))
                .bg(rgb(BRAND))
                .child(
                    mark.size(self.size * (17.34 / 32.))
                        .text_color(rgb(0xffffff)),
                )
        } else {
            let ink = if cx.theme().is_dark() {
                BRAND_ON_DARK
            } else {
                BRAND
            };
            frame.child(mark.size(self.size).text_color(rgb(ink)))
        }
    }
}
