//! Where a picture is on the stage. Positions are measured from the middle of the stage.
use gpui_kit::{Pixels, Point, Size, point, px, size};

/// The largest scale.
const MOST: f32 = 8.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Stage {
    /// The size of the picture as it is turned.
    picture: Size<Pixels>,
    view: Size<Pixels>,
    pub scale: f32,
    pub offset: Point<Pixels>,
    /// Follows the size of the view until the reader chooses a scale.
    fitted: bool,
}

impl Default for Stage {
    fn default() -> Self {
        Self {
            picture: Size::default(),
            view: Size::default(),
            scale: 1.,
            offset: Point::default(),
            fitted: true,
        }
    }
}

impl Stage {
    pub(crate) fn ready(&self) -> bool {
        self.picture.width > px(0.) && self.view.width > px(0.)
    }

    /// Takes a picture, and shows all of it.
    pub(crate) fn load(&mut self, picture: Size<Pixels>) {
        self.picture = picture;
        self.fit();
    }

    /// Returns whether anything moved.
    pub(crate) fn resize(&mut self, view: Size<Pixels>) -> bool {
        let before = *self;
        self.view = view;
        if self.fitted {
            self.fit();
        } else {
            self.pan(self.offset);
        }
        *self != before
    }

    /// The scale that shows the whole picture. A small one is not made larger.
    fn whole(&self) -> f32 {
        if !self.ready() {
            return 1.;
        }
        (self.view.width / self.picture.width)
            .min(self.view.height / self.picture.height)
            .min(1.)
    }

    pub(crate) fn least(&self) -> f32 {
        (self.whole() / 4.).min(0.1)
    }

    pub(crate) fn most(&self) -> f32 {
        MOST
    }

    pub(crate) fn is_enlarged(&self) -> bool {
        self.scale > self.whole() + 0.001
    }

    pub(crate) fn fit(&mut self) {
        self.fitted = true;
        self.scale = self.whole();
        self.offset = Point::default();
    }

    /// Scales around `anchor`, which keeps its place on the stage.
    pub(crate) fn zoom(&mut self, scale: f32, anchor: Point<Pixels>) {
        if !self.ready() {
            return;
        }
        self.fitted = false;
        let next = scale.clamp(self.least(), MOST);
        let ratio = next / self.scale;
        self.scale = next;
        self.pan(point(
            anchor.x - (anchor.x - self.offset.x) * ratio,
            anchor.y - (anchor.y - self.offset.y) * ratio,
        ));
    }

    /// Moves the picture, but never past its own edge. One that fits stays in the middle.
    pub(crate) fn pan(&mut self, to: Point<Pixels>) {
        let shown = self.shown();
        let room = |shown: Pixels, view: Pixels| ((shown - view) / 2.).max(px(0.));
        let (x, y) = (
            room(shown.width, self.view.width),
            room(shown.height, self.view.height),
        );
        self.offset = point(to.x.clamp(-x, x), to.y.clamp(-y, y));
    }

    /// Between the whole picture and a closer look.
    pub(crate) fn toggle(&mut self, anchor: Point<Pixels>) {
        if (self.scale - self.whole()).abs() > 0.001 {
            self.fit();
        } else {
            self.zoom((self.whole() * 2.).max(1.), anchor);
        }
    }

    /// The size of the picture on the screen.
    pub(crate) fn shown(&self) -> Size<Pixels> {
        size(
            self.picture.width * self.scale,
            self.picture.height * self.scale,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stage(width: f32, height: f32) -> Stage {
        let mut stage = Stage::default();
        stage.resize(size(px(800.), px(600.)));
        stage.load(size(px(width), px(height)));
        stage
    }

    #[test]
    fn a_picture_fits_and_a_small_one_keeps_its_size() {
        assert_eq!(stage(1600., 600.).scale, 0.5);
        assert_eq!(stage(100., 100.).scale, 1.);
    }

    #[test]
    fn zooming_keeps_the_point_under_the_pointer() {
        let mut stage = stage(1600., 1200.);
        stage.zoom(1., point(px(100.), px(50.)));
        assert_eq!(stage.offset, point(px(-100.), px(-50.)));
        stage.zoom(100., Point::default());
        assert_eq!(stage.scale, MOST);
    }

    #[test]
    fn panning_stops_at_the_edges() {
        let mut stage = stage(1600., 1200.);
        stage.pan(point(px(50.), px(50.)));
        assert_eq!(stage.offset, Point::default(), "all of it is in view");
        stage.zoom(1., Point::default());
        stage.pan(point(px(9000.), px(-9000.)));
        assert_eq!(stage.offset, point(px(400.), px(-300.)));
    }

    #[test]
    fn a_new_size_fits_again_until_a_scale_is_chosen() {
        let mut stage = stage(1600., 1200.);
        assert!(stage.resize(size(px(400.), px(300.))));
        assert_eq!(stage.scale, 0.25);
        stage.zoom(0.5, Point::default());
        stage.resize(size(px(800.), px(600.)));
        assert_eq!(stage.scale, 0.5);
        stage.toggle(Point::default());
        assert_eq!(stage.scale, 1., "twice the fitting scale");
    }
}
