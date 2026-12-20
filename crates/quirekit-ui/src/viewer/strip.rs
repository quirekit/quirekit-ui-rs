//! Small copies of the pictures in the row, made only for those in view.
use super::{PreviewImage, Source};
use gpui_kit::{App, Context, ImageSource, Pixels, RenderImage, SvgRenderer, Task, px};
use std::{collections::HashMap, ops::Range, sync::Arc};

/// The size of one, and the space between two and around them all.
pub(super) const WIDTH: f32 = 64.;
pub(super) const HEIGHT: f32 = 48.;
pub(super) const GAP: f32 = 8.;
pub(super) const EDGE: f32 = 4.;

/// What covers one on a screen of twice the density.
const COVER: (u32, u32) = (2 * WIDTH as u32, 2 * HEIGHT as u32);
/// How many are decoded at a time. Each takes the memory of the whole picture.
const AT_ONCE: usize = 2;
/// How many beyond either end of the view are made ready.
const BEYOND: usize = 3;

/// Where the picture at `at` begins in the row.
pub(super) fn start(at: usize) -> f32 {
    EDGE + at as f32 * (WIDTH + GAP)
}

/// How wide a row of `count` is.
pub(super) fn length(count: usize) -> f32 {
    start(count) - GAP + EDGE
}

/// The pictures to have when the row is scrolled by `offset` in a view of `width`.
pub(super) fn wanted(offset: Pixels, width: f32, count: usize) -> Range<usize> {
    let from = (-f32::from(offset)).max(0.);
    let first = (from / (WIDTH + GAP)) as usize;
    let last = ((from + width) / (WIDTH + GAP)).ceil() as usize;
    first.saturating_sub(BEYOND).min(count)..(last + BEYOND).min(count)
}

/// How far to scroll, at least, for the picture at `at` to be in view.
pub(super) fn reveal(at: usize, offset: Pixels, width: f32) -> Pixels {
    let (from, to) = (start(at) - EDGE, start(at) + WIDTH + EDGE);
    px(f32::from(offset).min(width - to).max(-from).min(0.))
}

#[derive(Default)]
pub(super) struct Strip {
    cells: HashMap<usize, Cell>,
    running: usize,
}

struct Cell {
    source: Source,
    state: State,
}

enum State {
    Waiting,
    Working(#[allow(dead_code, reason = "dropping it stops the work")] Task<()>),
    Done(Option<Arc<RenderImage>>),
}

impl Strip {
    /// Lets go of all of them.
    pub(crate) fn clear(&mut self, cx: &mut App) {
        self.keep(|_, _| false, cx);
        self.running = 0;
    }

    fn keep(&mut self, keep: impl Fn(usize, &Cell) -> bool, cx: &mut App) {
        let mut stopped = 0;
        self.cells.retain(|at, cell| {
            let stays = keep(*at, cell);
            if !stays {
                match &mut cell.state {
                    State::Done(image) => {
                        if let Some(image) = image.take() {
                            cx.drop_image(image, None);
                        }
                    }
                    State::Working(_) => stopped += 1,
                    State::Waiting => {}
                }
            }
            stays
        });
        self.running -= stopped;
    }

    /// Makes the copies of the pictures in `wanted`, and lets go of the others.
    pub(crate) fn follow(
        &mut self,
        images: &[PreviewImage],
        wanted: Range<usize>,
        svg: &SvgRenderer,
        cx: &mut Context<Self>,
    ) {
        let kept = |at: usize, cell: &Cell| {
            wanted.contains(&at)
                && images
                    .get(at)
                    .is_some_and(|it| it.small().same(&cell.source))
        };
        self.keep(kept, cx);
        for at in wanted.clone() {
            if self.cells.contains_key(&at) {
                continue;
            }
            let source = images[at].small().clone();
            if source.is_shared() {
                continue;
            }
            let state = State::Waiting;
            self.cells.insert(at, Cell { source, state });
        }
        self.work(svg.clone(), cx);
    }

    fn work(&mut self, svg: SvgRenderer, cx: &mut Context<Self>) {
        while self.running < AT_ONCE {
            let waiting = self.cells.iter_mut();
            let waiting = waiting.filter(|(_, cell)| matches!(cell.state, State::Waiting));
            let Some((&at, cell)) = waiting.min_by_key(|(at, _)| **at) else {
                return;
            };
            let Some(original) = cell.source.original(cx) else {
                cell.state = State::Done(None);
                continue;
            };
            let renderer = svg.clone();
            let small = cx
                .background_executor()
                .spawn(async move { original.small(COVER, &renderer) });
            let svg = svg.clone();
            self.running += 1;
            cell.state = State::Working(cx.spawn(async move |this, cx| {
                let image = small.await;
                let _ = this.update(cx, |this, cx| {
                    this.running -= 1;
                    if let Some(cell) = this.cells.get_mut(&at) {
                        cell.state = State::Done(image);
                    }
                    this.work(svg, cx);
                    cx.notify();
                });
            }));
        }
    }

    /// What to draw for the picture at `at`, once there is something.
    pub(crate) fn get(&self, at: usize, image: &PreviewImage) -> Option<ImageSource> {
        match (self.cells.get(&at), image.small()) {
            (Some(cell), _) => match &cell.state {
                State::Done(small) => small.clone().map(ImageSource::Render),
                _ => None,
            },
            (None, Source::Own(source)) if image.small().is_shared() => Some(source.clone()),
            _ => None,
        }
    }

    #[cfg(test)]
    pub(crate) fn made(&self) -> Vec<usize> {
        let done = self.cells.iter();
        let done = done.filter(|(_, cell)| matches!(cell.state, State::Done(Some(_))));
        let mut made: Vec<_> = done.map(|(at, _)| *at).collect();
        made.sort_unstable();
        made
    }
}

#[cfg(test)]
mod tests {
    use super::{super::original::tests::png, *};
    use gpui_kit::{AppContext, TestAppContext};

    #[test]
    fn the_row_scrolls_no_further_than_needed() {
        assert_eq!(reveal(0, px(0.), 300.), px(0.));
        assert_eq!(reveal(3, px(0.), 300.), px(0.), "in view");
        assert_eq!(reveal(4, px(0.), 300.), px(300. - start(4) - WIDTH - EDGE));
        assert_eq!(reveal(1, px(-500.), 300.), px(-72.));
        assert_eq!(wanted(px(-720.), 288., 40), 7..17);
        assert_eq!(wanted(px(0.), 1376., 5), 0..5);
    }

    #[gpui_kit::test]
    fn only_those_in_view_are_kept(cx: &mut TestAppContext) {
        let bytes: Arc<[u8]> = png(300, 200).into();
        let images: Vec<_> = (0..40)
            .map(|at| {
                let bytes = bytes.clone();
                PreviewImage::read(move |_| Some(bytes.clone()), format!("{at}"))
            })
            .collect();
        let svg = cx.update(|cx| cx.svg_renderer());
        let strip = cx.new(|_| Strip::default());
        strip.update(cx, |strip, cx| strip.follow(&images, 0..8, &svg, cx));
        cx.run_until_parked();
        let made = |cx: &mut TestAppContext| strip.read_with(cx, |strip, _| strip.made());
        assert_eq!(made(cx), (0..8).collect::<Vec<_>>());
        strip.update(cx, |strip, cx| strip.follow(&images, 6..12, &svg, cx));
        cx.run_until_parked();
        assert_eq!(made(cx), (6..12).collect::<Vec<_>>());
        // Some under way are no longer wanted.
        strip.update(cx, |strip, cx| {
            strip.follow(&images, 20..24, &svg, cx);
            strip.follow(&images, 30..34, &svg, cx);
        });
        cx.run_until_parked();
        assert_eq!(made(cx), (30..34).collect::<Vec<_>>());
        strip.update(cx, |strip, cx| strip.clear(cx));
        assert!(made(cx).is_empty());
    }
}
