//! Images: those contained in the text, and those the host finds.

use std::sync::Arc;

use gpui_kit::{
    App, Context, Image, ImageFormat, ImageSource, ImgResourceLoader, RenderImage, Window,
};

use super::Markdown;

impl Markdown {
    /// Asks for the images of the text that have not arrived, and has the
    /// blocks around those that have laid out again.
    pub(super) fn load_images(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted: Vec<String> = self
            .placed
            .iter()
            .flat_map(|placed| &placed.laid.images)
            .filter(|url| !self.images.contains_key(*url))
            .cloned()
            .collect();
        for url in wanted {
            // `Some(None)` when there will be no image.
            let mut resource = None;
            let arrived = match embedded(&url) {
                Some(image) => Some(image.to_image_data(cx.svg_renderer()).ok()),
                None => match self
                    .find_image
                    .clone()
                    .and_then(|find| find(&url, window, cx))
                {
                    Some(source) => {
                        if let ImageSource::Resource(from) = &source {
                            resource = Some(from.clone());
                        }
                        load(&source, window, cx)
                    }
                    None => Some(None),
                },
            };
            let Some(image) = arrived else {
                continue;
            };
            if image.is_some() {
                for placed in &mut self.placed {
                    placed.stale |= placed.laid.images.contains(&url);
                }
            }
            self.images.insert(url, image);
            self.resources.extend(resource);
        }
    }

    /// Gives back the images, which would otherwise stay in memory with the app. One that is
    /// also shown elsewhere is loaded there again.
    pub(super) fn drop_images(&mut self, cx: &mut App) {
        for image in self.images.drain().filter_map(|(_, image)| image) {
            cx.drop_image(image, None);
        }
        for resource in self.resources.drain(..) {
            cx.remove_asset::<ImgResourceLoader>(&resource);
        }
    }
}

/// The image of `source`, or `None` while it is on its way; the view is drawn
/// again when it arrives.
fn load(
    source: &ImageSource,
    window: &mut Window,
    cx: &mut Context<Markdown>,
) -> Option<Option<Arc<RenderImage>>> {
    match source {
        ImageSource::Resource(resource) => {
            let loaded = window.use_asset::<ImgResourceLoader>(resource, cx)?;
            Some(loaded.ok())
        }
        ImageSource::Custom(load) => Some(load(window, cx)?.ok()),
        ImageSource::Render(image) => Some(Some(image.clone())),
        ImageSource::Image(image) => Some(image.to_image_data(cx.svg_renderer()).ok()),
    }
}

/// The image in a `data:` address.
fn embedded(url: &str) -> Option<Image> {
    let (kind, data) = url.strip_prefix("data:image/")?.split_once(";base64,")?;
    let format = match kind.to_ascii_lowercase().as_str() {
        "png" => ImageFormat::Png,
        "jpeg" | "jpg" => ImageFormat::Jpeg,
        "gif" => ImageFormat::Gif,
        "webp" => ImageFormat::Webp,
        _ => return None,
    };
    Some(Image::from_bytes(format, base64(data)?))
}

fn base64(data: &str) -> Option<Vec<u8>> {
    let (mut result, mut bits, mut count) = (Vec::with_capacity(data.len() * 3 / 4), 0u32, 0);
    for byte in data.trim_end_matches('=').bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        bits = bits << 6 | u32::from(value);
        count += 6;
        if count >= 8 {
            count -= 8;
            result.push((bits >> count) as u8);
        }
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64() {
        assert_eq!(super::base64("UXVpcmU="), Some(b"Quire".to_vec()));
        assert_eq!(super::base64("UXVp"), Some(b"Qui".to_vec()));
        assert_eq!(super::base64("U%"), None);
    }
}
