use gpui_kit::{
    App, ImageSource, Pixels, RenderImage, Size, Window, gpui::ImgResourceLoader, px, size,
};
use std::sync::Arc;

/// The decoded picture. Nothing while it loads, and an error if it cannot be shown.
pub(super) fn load(
    source: &ImageSource,
    window: &mut Window,
    cx: &mut App,
) -> Option<Result<Arc<RenderImage>, ()>> {
    match source {
        ImageSource::Resource(resource) => window
            .use_asset::<ImgResourceLoader>(resource, cx)
            .map(|loaded| loaded.map_err(|_| ())),
        ImageSource::Render(image) => Some(Ok(image.clone())),
        ImageSource::Image(image) => image.clone().use_render_image(window, cx).map(Ok),
        ImageSource::Custom(load) => load(window, cx).map(|loaded| loaded.map_err(|_| ())),
    }
}

pub(super) fn extent(image: &RenderImage) -> Size<Pixels> {
    let extent = image.size(0);
    size(px(extent.width.0 as f32), px(extent.height.0 as f32))
}
