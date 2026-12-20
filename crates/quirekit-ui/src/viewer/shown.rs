//! The picture in view, decoded whole for as long as it is.
use super::original::{Original, pixels, roughly, sniff};
use gpui_kit::{
    Context, Image, ImageFormat, Pixels, RenderImage, Size, SvgRenderer, Task, gpui::ParsedSvg, px,
    size,
};
use image::{Frame, imageops};
use std::sync::Arc;

/// The longest side a texture can have.
const LONGEST: u32 = 16384;
/// The longest side and the most pixels a drawing is rendered with.
const LONGEST_DRAWING: f32 = 8192.;
const MOST_PIXELS: f32 = 16_000_000.;

/// What became of a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Progress {
    Waiting,
    Failed,
    Ready,
}

/// A picture as it is drawn. What it decoded goes when it does.
pub(super) struct Shown {
    pub progress: Progress,
    /// The picture, turned by `quarters` clockwise.
    pub image: Option<Arc<RenderImage>>,
    quarters: u8,
    /// The size it is meant to have, before it is turned.
    natural: Size<Pixels>,
    drawing: Option<Drawing>,
    /// What it should become.
    wanted: (u8, f32),
    svg: SvgRenderer,
    task: Option<Task<()>>,
}

/// An SVG, which is rendered again to come closer.
#[derive(Clone)]
struct Drawing {
    parsed: Arc<ParsedSvg>,
    /// The scale of the pixels there are, and the most there can be.
    scale: f32,
    most: f32,
}

struct Decoded {
    image: Arc<RenderImage>,
    natural: Size<Pixels>,
    drawing: Option<Drawing>,
}

impl Shown {
    /// Decodes `original`; without one there is nothing to show.
    pub(crate) fn new(
        original: Option<Original>,
        svg: SvgRenderer,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.on_release(|shown, cx| {
            if let Some(image) = shown.image.take() {
                cx.drop_image(image, None);
            }
        })
        .detach();
        let mut shown = Self {
            progress: Progress::Failed,
            image: None,
            quarters: 0,
            natural: Size::default(),
            drawing: None,
            wanted: (0, 0.),
            svg: svg.clone(),
            task: None,
        };
        if let Some(original) = original {
            shown.progress = Progress::Waiting;
            let work = cx
                .background_executor()
                .spawn(async move { decode(&original, &svg) });
            shown.task = Some(cx.spawn(async move |this, cx| {
                let decoded = work.await;
                let _ = this.update(cx, |this, cx| {
                    this.task = None;
                    match decoded {
                        Some(decoded) => this.accept(decoded, cx),
                        None => this.progress = Progress::Failed,
                    }
                    cx.notify();
                });
            }));
        }
        shown
    }

    /// One that another loads, see [`Shown::take`].
    pub(crate) fn waiting(svg: SvgRenderer, cx: &mut Context<Self>) -> Self {
        Self {
            progress: Progress::Waiting,
            ..Self::new(None, svg, cx)
        }
    }

    /// Takes what another loaded.
    pub(crate) fn take(&mut self, loaded: Result<Arc<RenderImage>, ()>, cx: &mut Context<Self>) {
        if self.progress != Progress::Waiting {
            return;
        }
        match loaded {
            Ok(image) => self.accept(
                Decoded {
                    natural: extent(&image),
                    image,
                    drawing: None,
                },
                cx,
            ),
            Err(()) => self.progress = Progress::Failed,
        }
        cx.notify();
    }

    fn accept(&mut self, decoded: Decoded, cx: &mut Context<Self>) {
        self.progress = Progress::Ready;
        self.natural = decoded.natural;
        self.drawing = decoded.drawing;
        self.image = Some(decoded.image);
        self.follow(cx);
    }

    /// Its size as it is turned; nothing before it is decoded.
    pub(crate) fn size(&self) -> Size<Pixels> {
        match self.quarters % 2 {
            0 => self.natural,
            _ => size(self.natural.height, self.natural.width),
        }
    }

    /// Turns it by `quarters`, clockwise if more than zero.
    pub(crate) fn turn(&mut self, quarters: i8, cx: &mut Context<Self>) {
        self.wanted.0 = (self.wanted.0 as i8 + quarters).rem_euclid(4) as u8;
        self.follow(cx);
    }

    /// Sees to it that it has the pixels to be shown at `scale`, if they can be had.
    pub(crate) fn sharpen(&mut self, scale: f32, cx: &mut Context<Self>) {
        self.wanted.1 = self.wanted.1.max(scale);
        self.follow(cx);
    }

    /// Makes the picture that is wanted from the one there is.
    fn follow(&mut self, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        let Some(image) = self.image.clone() else {
            return;
        };
        let (quarters, scale) = self.wanted;
        // In steps, so that it is not rendered again all along the way.
        let closer = self.drawing.clone().and_then(|drawing| {
            let mut step = drawing.scale;
            while step < scale.min(drawing.most) {
                step = (step * 2.).min(drawing.most);
            }
            (step > drawing.scale).then_some(Drawing {
                scale: step,
                ..drawing
            })
        });
        if closer.is_none() && quarters == self.quarters {
            return;
        }
        let by = (quarters + 4 - self.quarters) % 4;
        let svg = self.svg.clone();
        let again = closer.clone();
        let work = cx.background_executor().spawn(async move {
            match again {
                Some(drawing) => {
                    let image = svg
                        .render_parsed(&drawing.parsed, drawing.scale / 2.)
                        .ok()?;
                    if quarters == 0 {
                        Some(image)
                    } else {
                        turn(&image, quarters)
                    }
                }
                None => turn(&image, by),
            }
        });
        self.task = Some(cx.spawn(async move |this, cx| {
            let made = work.await;
            let _ = this.update(cx, |this, cx| {
                this.task = None;
                let Some(made) = made else {
                    this.wanted = (this.quarters, 0.);
                    return;
                };
                if let Some(old) = this.image.replace(made) {
                    cx.drop_image(old, None);
                }
                this.quarters = quarters;
                if closer.is_some() {
                    this.drawing = closer;
                }
                this.follow(cx);
                cx.notify();
            });
        }));
    }
}

fn extent(image: &RenderImage) -> Size<Pixels> {
    let extent = image.size(0);
    size(px(extent.width.0 as f32), px(extent.height.0 as f32))
}

fn decode(original: &Original, svg: &SvgRenderer) -> Option<Decoded> {
    let bytes = original.bytes()?;
    let format = sniff(&bytes)?;
    if format == ImageFormat::Svg {
        let parsed = svg.parse_svg(&bytes).ok()?;
        let (width, height) = roughly(svg, &parsed);
        let most = (LONGEST_DRAWING / width.max(height)).min((MOST_PIXELS / width / height).sqrt());
        let scale = most.min(2.);
        let image = svg.render_parsed(&parsed, scale / 2.).ok()?;
        return Some(Decoded {
            natural: extent(&image).map(|side| side / scale),
            image,
            drawing: Some(Drawing {
                parsed: Arc::new(parsed),
                scale,
                most,
            }),
        });
    }
    let image = match original {
        Original::Image(image) if image.format() == format => {
            image.to_image_data(svg.clone()).ok()?
        }
        _ => Image::from_bytes(format, bytes.into_owned())
            .to_image_data(svg.clone())
            .ok()?,
    };
    let natural = extent(&image);
    Some(Decoded {
        image: limit(image)?,
        natural,
        drawing: None,
    })
}

/// `image` no larger than a texture can be.
fn limit(image: Arc<RenderImage>) -> Option<Arc<RenderImage>> {
    let size = image.size(0);
    let longest = size.width.0.max(size.height.0) as f32;
    if longest <= LONGEST as f32 {
        return Some(image);
    }
    let side = |length: i32| ((length as f32 * LONGEST as f32 / longest) as u32).max(1);
    let (width, height) = (side(size.width.0), side(size.height.0));
    each(&image, |frame| {
        imageops::resize(&frame, width, height, imageops::FilterType::Triangle)
    })
}

/// The picture turned clockwise by quarters. Elements cannot be rotated, so its pixels are.
fn turn(image: &RenderImage, quarters: u8) -> Option<Arc<RenderImage>> {
    each(image, |frame| match quarters % 4 {
        0 => frame,
        1 => imageops::rotate90(&frame),
        2 => imageops::rotate180(&frame),
        _ => imageops::rotate270(&frame),
    })
}

/// Every frame of `image` as `change` makes it.
fn each(
    image: &RenderImage,
    change: impl Fn(image::RgbaImage) -> image::RgbaImage,
) -> Option<Arc<RenderImage>> {
    let frames: Vec<_> = (0..image.frame_count())
        .map(|at| {
            let frame = change(pixels(image, at)?);
            Some(Frame::from_parts(frame, 0, 0, image.delay(at)))
        })
        .collect::<Option<_>>()?;
    Some(Arc::new(RenderImage::new(frames)))
}

#[cfg(test)]
mod tests {
    use super::{super::original::tests::DRAWING, *};
    use gpui_kit::{AppContext, TestAppContext};

    #[test]
    fn a_quarter_turn_swaps_the_sides_of_every_frame() {
        let frame = |first: u8| {
            let bytes = vec![first, 1, 1, 1, 2, 2, 2, 2];
            Frame::new(image::RgbaImage::from_raw(2, 1, bytes).unwrap())
        };
        let source = RenderImage::new(vec![frame(1), frame(3)]);
        let turned = turn(&source, 1).unwrap();
        assert_eq!(extent(&turned), size(px(1.), px(2.)));
        assert_eq!(turned.frame_count(), 2);
        assert_eq!(turned.as_bytes(1).unwrap()[0], 3);
        let back = turn(&source, 2).unwrap();
        assert_eq!(back.as_bytes(0).unwrap()[0], 2);
    }

    #[gpui_kit::test]
    fn a_drawing_keeps_its_size_and_gets_the_pixels_to_come_closer(cx: &mut TestAppContext) {
        let svg = cx.update(|cx| cx.svg_renderer());
        let original = Original::Bytes(DRAWING.as_bytes().into());
        let shown = cx.new(|cx| Shown::new(Some(original), svg, cx));
        cx.run_until_parked();
        let width = |shown: &Shown| shown.image.as_ref().unwrap().size(0).width.0;
        shown.read_with(cx, |shown, _| {
            assert_eq!(shown.size(), size(px(400.), px(200.)));
            assert_eq!(width(shown), 800);
        });
        shown.update(cx, |shown, cx| {
            shown.sharpen(3., cx);
            shown.turn(-1, cx);
        });
        cx.run_until_parked();
        shown.read_with(cx, |shown, _| {
            assert_eq!(shown.size(), size(px(200.), px(400.)), "its own size stays");
            assert_eq!(width(shown), 800, "four times, on its side");
        });
    }

    #[gpui_kit::test]
    fn what_cannot_be_read_fails(cx: &mut TestAppContext) {
        let svg = cx.update(|cx| cx.svg_renderer());
        let bad = Original::Bytes(b"no picture".as_slice().into());
        let bad = cx.new(|cx| Shown::new(Some(bad), svg.clone(), cx));
        let missing = cx.new(|cx| Shown::new(None, svg, cx));
        assert_eq!(bad.read_with(cx, |s, _| s.progress), Progress::Waiting);
        cx.run_until_parked();
        assert_eq!(bad.read_with(cx, |s, _| s.progress), Progress::Failed);
        assert_eq!(missing.read_with(cx, |s, _| s.progress), Progress::Failed);
    }
}
