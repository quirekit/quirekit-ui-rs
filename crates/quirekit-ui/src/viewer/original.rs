//! The bytes pictures are decoded from, whole or small.
use gpui_kit::{Image, ImageFormat, RenderImage, SvgRenderer};
use image::{DynamicImage, Frame, ImageDecoder, ImageReader, RgbaImage, imageops::FilterType};
use std::{borrow::Cow, io::Cursor, path::Path, sync::Arc};

/// How far into a file the start of a drawing is looked for, past a prolog and comments.
const PROLOG: usize = 4096;

/// What a picture is decoded from, away from the main thread.
pub(crate) enum Original {
    Image(Arc<Image>),
    Bytes(Arc<[u8]>),
    File(Arc<Path>),
}

impl Original {
    pub(crate) fn bytes(&self) -> Option<Cow<'_, [u8]>> {
        match self {
            Self::Image(image) => Some(Cow::Borrowed(image.bytes())),
            Self::Bytes(bytes) => Some(Cow::Borrowed(bytes)),
            Self::File(path) => std::fs::read(path).ok().map(Cow::Owned),
        }
    }

    /// The smallest copy that still covers `cover`, in device pixels. One that is
    /// smaller keeps its size.
    pub(crate) fn small(&self, cover: (u32, u32), svg: &SvgRenderer) -> Option<Arc<RenderImage>> {
        let bytes = self.bytes()?;
        let covering =
            |width: f32, height: f32| (cover.0 as f32 / width).max(cover.1 as f32 / height);
        if sniff(&bytes)? == ImageFormat::Svg {
            let drawing = svg.parse_svg(&bytes).ok()?;
            let (width, height) = roughly(svg, &drawing);
            let scale = covering(width, height).min(2.);
            return svg.render_parsed(&drawing, scale / 2.).ok();
        }
        let mut decoder = ImageReader::new(Cursor::new(&bytes))
            .with_guessed_format()
            .ok()?
            .into_decoder()
            .ok()?;
        let turn = decoder.orientation().ok();
        let mut picture = DynamicImage::from_decoder(decoder).ok()?;
        if let Some(turn) = turn {
            picture.apply_orientation(turn);
        }
        let scale = covering(picture.width() as f32, picture.height() as f32);
        if scale < 1. {
            let side = |length: u32| ((length as f32 * scale).round() as u32).max(1);
            let (width, height) = (side(picture.width()), side(picture.height()));
            picture = picture.resize_exact(width, height, FilterType::Triangle);
        }
        let mut pixels = picture.into_rgba8();
        // GPUI paints blue first.
        for pixel in pixels.pixels_mut() {
            pixel.0.swap(0, 2);
        }
        Some(Arc::new(RenderImage::new(vec![Frame::new(pixels)])))
    }
}

/// The width and height of a drawing to within a few pixels.
pub(super) fn roughly(svg: &SvgRenderer, drawing: &gpui_kit::gpui::ParsedSvg) -> (f32, f32) {
    const PART: f32 = 8.;
    // Rendered at twice the scale asked for.
    match svg.render_parsed(drawing, 1. / PART / 2.) {
        Ok(small) => {
            let size = small.size(0);
            (size.width.0 as f32 * PART, size.height.0 as f32 * PART)
        }
        // Less than a pixel across.
        Err(_) => (PART, PART),
    }
}

/// The kind of picture `bytes` are, by how they begin.
pub(super) fn sniff(bytes: &[u8]) -> Option<ImageFormat> {
    use image::ImageFormat as Kind;
    Some(match image::guess_format(bytes) {
        Ok(Kind::Png) => ImageFormat::Png,
        Ok(Kind::Jpeg) => ImageFormat::Jpeg,
        Ok(Kind::Gif) => ImageFormat::Gif,
        Ok(Kind::WebP) => ImageFormat::Webp,
        Ok(Kind::Bmp) => ImageFormat::Bmp,
        Ok(Kind::Tiff) => ImageFormat::Tiff,
        Ok(Kind::Ico) => ImageFormat::Ico,
        Ok(Kind::Pnm) => ImageFormat::Pnm,
        _ => {
            let start = &bytes[..bytes.len().min(PROLOG)];
            let drawn = start.windows(4).any(|part| part == b"<svg");
            return drawn.then_some(ImageFormat::Svg);
        }
    })
}

/// The pixels of one frame, to work on.
pub(super) fn pixels(image: &RenderImage, frame: usize) -> Option<RgbaImage> {
    let size = image.size(frame);
    RgbaImage::from_raw(
        u32::try_from(size.width.0).ok()?,
        u32::try_from(size.height.0).ok()?,
        image.as_bytes(frame)?.to_vec(),
    )
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use gpui_kit::TestAppContext;

    pub(crate) const DRAWING: &str = r#"<?xml version="1.0"?><svg xmlns="http://www.w3.org/2000/svg" width="400" height="200"><rect width="400" height="200" fill="red"/></svg>"#;

    pub(crate) fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        DynamicImage::new_rgb8(width, height)
            .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)
            .unwrap();
        bytes
    }

    fn small(bytes: &[u8], cover: (u32, u32), cx: &TestAppContext) -> (i32, i32) {
        let svg = cx.read(|cx| cx.svg_renderer());
        let size = Original::Bytes(bytes.into())
            .small(cover, &svg)
            .unwrap()
            .size(0);
        (size.width.0, size.height.0)
    }

    #[gpui_kit::test]
    fn pictures_are_kept_small(cx: &mut TestAppContext) {
        assert_eq!(small(&png(4000, 3000), (656, 224), cx), (656, 492));
        assert_eq!(small(&png(40, 30), (656, 224), cx), (40, 30));
        assert_eq!(small(DRAWING.as_bytes(), (128, 96), cx), (192, 96));
    }

    #[test]
    fn what_is_no_picture_is_told_apart() {
        assert_eq!(sniff(DRAWING.as_bytes()), Some(ImageFormat::Svg));
        assert_eq!(sniff(&png(1, 1)), Some(ImageFormat::Png));
        assert_eq!(sniff(b"plain text"), None);
        assert_eq!(sniff(b""), None);
    }
}
