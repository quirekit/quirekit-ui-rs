//! What a preview shows, and what its buttons and keys do to it.
use super::{
    PreviewImage,
    shown::{Progress, Shown},
    stage::Stage,
    strip::{self, Strip},
    svg::svg_renderer,
};
use gpui_kit::{
    App, Bounds, Context, Entity, FocusHandle, Pixels, Point, ScrollHandle, SharedString, Size,
    SvgRenderer, Window, point, prelude::*, px, size,
};

/// How much closer or further one step is.
pub(super) const CLOSER: f32 = 1.25;
pub(super) const FURTHER: f32 = 0.8;

/// The space kept free around the picture, both sides together.
const AROUND: (f32, f32) = (32., 48.);

pub(super) struct Look {
    pub began: Option<usize>,
    pub at: usize,
    /// The id of the picture in view.
    id: Option<SharedString>,
    /// Where the keyboard begins.
    pub closer: FocusHandle,
    /// Goes to the current picture in the row, whichever it is.
    pub marked: FocusHandle,
    pub shown: Option<Entity<Shown>>,
    size: Size<Pixels>,
    pub stage: Stage,
    pub area: Bounds<Pixels>,
    /// The pointer and the picture when a drag began.
    pub held: Option<(Point<Pixels>, Point<Pixels>)>,
    pub strip: Entity<Strip>,
    pub scroll: ScrollHandle,
    /// The row is to scroll to the picture in view.
    revealing: bool,
    /// Draws SVG. It holds the fonts their text uses, so it goes on closing.
    svg: Option<SvgRenderer>,
}

impl Look {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        let strip = cx.new(|_| Strip::default());
        cx.observe(&strip, |_, _, cx| cx.notify()).detach();
        Self {
            began: None,
            at: 0,
            id: None,
            closer: cx.focus_handle(),
            marked: cx.focus_handle(),
            shown: None,
            size: Size::default(),
            stage: Stage::default(),
            area: Bounds::default(),
            held: None,
            strip,
            scroll: ScrollHandle::new(),
            revealing: false,
            svg: None,
        }
    }

    /// Begins at `open`, or lets go of everything there is.
    pub(crate) fn begin(&mut self, open: Option<usize>, cx: &mut Context<Self>) {
        self.began = open;
        self.show(open.unwrap_or(0));
        if open.is_none() {
            self.strip.update(cx, |strip, cx| strip.clear(cx));
            self.svg = None;
        }
    }

    fn renderer(&mut self, cx: &App) -> SvgRenderer {
        self.svg.get_or_insert_with(|| svg_renderer(cx)).clone()
    }

    /// Stays with the picture in view when the set changes, or goes to the one that
    /// took its place, and sees to it that it is decoded.
    pub(crate) fn follow(
        &mut self,
        images: &[PreviewImage],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(last) = images.len().checked_sub(1) else {
            self.show(0);
            return;
        };
        let found = self.id.as_ref().map(|id| {
            let mut images = images.iter();
            images.position(|image| image.id.as_ref() == Some(id))
        });
        match found {
            Some(Some(at)) => self.at = at,
            None if self.at <= last => {}
            _ => self.show(self.at.min(last)),
        }
        let image = &images[self.at];
        self.id = image.id.clone();
        let shown = match self.shown.clone() {
            Some(shown) => shown,
            None => {
                let svg = self.renderer(cx);
                let shown = cx.new(|cx| match image.source.is_shared() {
                    true => Shown::waiting(svg, cx),
                    false => Shown::new(image.source.original(cx), svg, cx),
                });
                cx.observe(&shown, |look, shown, cx| {
                    if look.shown.as_ref() == Some(&shown) {
                        look.settle(cx);
                        cx.notify();
                    }
                })
                .detach();
                self.shown = Some(shown.clone());
                shown
            }
        };
        if shown.read(cx).progress == Progress::Waiting
            && image.source.is_shared()
            && let Some(loaded) = image.source.load(window, cx)
        {
            shown.update(cx, |shown, cx| shown.take(loaded, cx));
        }
        self.settle(cx);
        let scale = self.stage.scale * window.scale_factor();
        if self.stage.ready() {
            shown.update(cx, |shown, cx| shown.sharpen(scale, cx));
        }
    }

    /// Puts a picture that is ready, or was turned, on the stage.
    fn settle(&mut self, cx: &App) {
        let size = self
            .shown
            .as_ref()
            .map_or(Size::default(), |shown| shown.read(cx).size());
        if size != self.size {
            self.size = size;
            self.stage.load(size);
        }
    }

    /// Scrolls the row as is called for, and has what is in view of it decoded.
    /// Returns how wide the row is on screen.
    pub(crate) fn row(
        &mut self,
        images: &[PreviewImage],
        room: f32,
        cx: &mut Context<Self>,
    ) -> f32 {
        let width = strip::length(images.len()).min(room);
        if std::mem::take(&mut self.revealing) {
            let to = strip::reveal(self.at, self.scroll.offset().x, width);
            self.scroll.set_offset(point(to, px(0.)));
        }
        let wanted = strip::wanted(self.scroll.offset().x, width, images.len());
        let svg = self.renderer(cx);
        self.strip
            .update(cx, |strip, cx| strip.follow(images, wanted, &svg, cx));
        width
    }

    pub(crate) fn show(&mut self, at: usize) {
        self.at = at;
        self.id = None;
        self.shown = None;
        self.size = Size::default();
        self.stage.load(Size::default());
        self.revealing = true;
    }

    pub(crate) fn progress(&self, cx: &App) -> Progress {
        let shown = self.shown.as_ref();
        shown.map_or(Progress::Waiting, |shown| shown.read(cx).progress)
    }

    /// Takes the place of the stage in the window. Returns whether anything moved.
    pub(crate) fn place(&mut self, area: Bounds<Pixels>) -> bool {
        self.area = area;
        let side = |side: Pixels, around: f32| (side - px(around)).max(px(1.));
        self.stage.resize(size(
            side(area.size.width, AROUND.0),
            side(area.size.height, AROUND.1),
        ))
    }

    /// A place in the window, from the middle of the stage.
    pub(crate) fn offset_of(&self, at: Point<Pixels>) -> Point<Pixels> {
        at - self.area.center()
    }
}

/// What buttons and keys do.
#[derive(Clone, Copy)]
pub(super) enum Act {
    Step(isize),
    Show(usize),
    Scale(f32),
    Actual,
    Fit,
    Turn(i8),
    Again,
}

pub(super) fn act(look: &Entity<Look>, act: Act, count: usize, cx: &mut App) {
    look.update(cx, |look, cx| {
        match act {
            Act::Step(_) | Act::Show(_) => {
                let to = match act {
                    Act::Step(by) => look.at.checked_add_signed(by),
                    Act::Show(at) => Some(at),
                    _ => None,
                };
                let Some(at) = to.filter(|&at| at < count && at != look.at) else {
                    return;
                };
                look.show(at);
            }
            Act::Again => look.show(look.at),
            Act::Scale(by) => look.stage.zoom(look.stage.scale * by, Point::default()),
            Act::Actual => look.stage.zoom(1., Point::default()),
            Act::Fit => look.stage.fit(),
            Act::Turn(by) => {
                if let Some(shown) = &look.shown {
                    shown.update(cx, |shown, cx| shown.turn(by, cx));
                }
            }
        }
        cx.notify();
    });
}
