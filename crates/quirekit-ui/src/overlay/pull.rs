//! Pulling a sheet down by its grip to close it.
use crate::handler::Run;
use gpui_kit::{
    App, CursorStyle, DispatchPhase, Entity, HitboxBehavior, IntoElement, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, TestSupportExt, TouchDragEvent,
    TouchPhase, Window, canvas, div, prelude::*, px,
};
use web_time::{Duration, Instant};

/// How far back the speed of the hand is measured.
const RECENT: Duration = Duration::from_millis(100);
/// Pixels a second from which a flick counts, and how far it carries.
const FLICK: f32 = 400.;
const FASTEST: f32 = 4000.;
const CARRY: f32 = 0.4;
/// A flick against a pull longer than this does not count.
const TRUSTED: f32 = 24.;

#[derive(Default)]
pub(super) struct Pull {
    height: f32,
    /// Where the hand took the grip.
    from: Option<Pixels>,
    /// How far down the sheet is.
    offset: f32,
    path: Vec<(Instant, Pixels)>,
    /// When the hand let go, and how far down the sheet was.
    back: Option<(Instant, f32)>,
}

impl Pull {
    fn take(&mut self, at: Pixels, now: Instant) {
        self.from = Some(at - px(self.offset));
        self.back = None;
        self.path = vec![(now, at)];
    }

    fn follow(&mut self, at: Pixels, now: Instant) {
        let Some(from) = self.from else {
            return;
        };
        let down = f32::from(at - from);
        // It gives way a little when pulled up.
        self.offset = if down < 0. { -(-down).sqrt() } else { down };
        self.path.push((now, at));
        self.path.retain(|(then, _)| now - *then <= RECENT);
    }

    /// Pixels a second, downwards.
    fn speed(&self, now: Instant) -> f32 {
        let mut recent = self.path.iter().filter(|(then, _)| now - *then <= RECENT);
        let (Some((then, start)), Some((last, end))) = (recent.next(), recent.next_back()) else {
            return 0.;
        };
        let time = (*last - *then).as_secs_f32();
        if time == 0. {
            return 0.;
        }
        f32::from(*end - *start) / time
    }

    /// Let go. Whether the sheet is nearer to closed than to open.
    fn release(&mut self, now: Instant) -> bool {
        let speed = self.speed(now);
        self.from = None;
        self.back = Some((now, self.offset));
        let against = self.offset.abs() >= TRUSTED && speed.signum() != self.offset.signum();
        let carried = if speed.abs() >= FLICK && !against {
            speed.clamp(-FASTEST, FASTEST) * CARRY
        } else {
            0.
        };
        self.offset > 0. && self.offset + carried > self.height / 2.
    }

    /// How far down to draw the sheet, and whether it is still on its way back.
    fn place(&mut self, now: Instant, still: bool) -> (f32, bool) {
        let Some((then, from)) = self.back else {
            return (self.offset, false);
        };
        let gone = (now - then).as_secs_f32() / crate::motion::CONTROL.as_secs_f32();
        if still || gone >= 1. {
            self.back = None;
            self.offset = 0.;
            return (0., false);
        }
        self.offset = from * (1. - crate::motion::standard().sample(gone));
        (self.offset, true)
    }

    /// How much of the sheet is gone, from 0 to 1.
    pub(crate) fn gone(&self) -> f32 {
        if self.height > 0. {
            (self.offset / self.height).clamp(0., 1.)
        } else {
            0.
        }
    }
}

/// How far down the sheet is in this frame.
pub(super) fn offset(pull: &Entity<Pull>, window: &mut Window, cx: &mut App) -> f32 {
    let (now, still) = (cx.background_executor().now(), cx.reduce_motion());
    let (offset, moving) = pull.update(cx, |pull, _| pull.place(now, still));
    if moving {
        window.request_animation_frame();
    }
    offset
}

fn end(pull: &Entity<Pull>, close: &Run, window: &mut Window, cx: &mut App) {
    let now = cx.background_executor().now();
    let closes = pull.update(cx, |pull, cx| {
        cx.notify();
        pull.release(now)
    });
    if closes {
        close(window, cx);
    }
}

fn pulled(pull: &Entity<Pull>, at: Pixels, cx: &mut App) {
    let now = cx.background_executor().now();
    pull.update(cx, |pull, cx| {
        pull.follow(at, now);
        cx.notify();
    });
}

/// The part of the grip that takes the hand, 44 pixels each way.
pub(super) fn handle(pull: &Entity<Pull>, close: Run) -> impl IntoElement {
    let pull = pull.clone();
    let held = pull.clone();
    div()
        .id("sheet-grip")
        .test_support()
        .size(px(44.))
        .cursor_grab()
        .on_mouse_down(
            MouseButton::Left,
            move |event: &MouseDownEvent, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
                let now = cx.background_executor().now();
                held.update(cx, |pull, cx| {
                    pull.take(event.position.y, now);
                    cx.notify();
                });
            },
        )
        .child(
            canvas(
                |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                move |_, hitbox, window, cx| {
                    if pull.read(cx).from.is_some() {
                        window.set_window_cursor_style(CursorStyle::ClosedHand);
                    }
                    let (state, shut) = (pull.clone(), close.clone());
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        if phase != DispatchPhase::Capture || state.read(cx).from.is_none() {
                            return;
                        }
                        cx.stop_propagation();
                        // The button came up outside the window.
                        if event.pressed_button == Some(MouseButton::Left) {
                            pulled(&state, event.position.y, cx);
                        } else {
                            end(&state, &shut, window, cx);
                        }
                    });
                    let (state, shut) = (pull.clone(), close.clone());
                    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                        if phase == DispatchPhase::Capture && state.read(cx).from.is_some() {
                            cx.stop_propagation();
                            pulled(&state, event.position.y, cx);
                            end(&state, &shut, window, cx);
                        }
                    });
                    window.on_mouse_event(move |event: &TouchDragEvent, phase, window, cx| {
                        let at = event.position.y;
                        if event.phase == TouchPhase::Started {
                            if phase == DispatchPhase::Bubble && hitbox.is_hovered(window) {
                                window.prevent_default();
                                cx.stop_propagation();
                                let now = cx.background_executor().now();
                                pull.update(cx, |pull, _| pull.take(event.start_position.y, now));
                            }
                            return;
                        }
                        if phase != DispatchPhase::Capture || pull.read(cx).from.is_none() {
                            return;
                        }
                        cx.stop_propagation();
                        match event.phase {
                            TouchPhase::Ended => end(&pull, &close, window, cx),
                            TouchPhase::Cancelled => {
                                let now = cx.background_executor().now();
                                pull.update(cx, |pull, cx| {
                                    pull.release(now);
                                    cx.notify();
                                });
                            }
                            _ => pulled(&pull, at, cx),
                        }
                    });
                },
            )
            .size_full(),
        )
}

/// Reads how tall the sheet is, which decides when a pull closes it.
pub(super) fn ruler(pull: &Entity<Pull>) -> impl IntoElement {
    let pull = pull.clone();
    super::measure(move |bounds, cx| {
        pull.update(cx, |pull, _| pull.height = bounds.size.height.into());
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pull by `steps`, one every 20 milliseconds, and let go after `rest`.
    fn pulled_by(steps: &[f32], rest: u64) -> (Pull, bool) {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut pull = Pull {
            height: 300.,
            ..Pull::default()
        };
        pull.take(px(100.), at(0));
        let mut ms = 0;
        for step in steps {
            ms += 20;
            pull.follow(px(100. + step), at(ms));
        }
        let closes = pull.release(at(ms + rest));
        (pull, closes)
    }

    #[test]
    fn a_long_pull_or_a_flick_closes() {
        assert!(pulled_by(&[60., 120., 160.], 500).1, "past the middle");
        assert!(!pulled_by(&[60., 120., 140.], 500).1, "not far enough");
        assert!(pulled_by(&[20., 40., 60.], 0).1, "a flick carries it");
        assert!(
            !pulled_by(&[200., 200., 200., 200., 200., 160., 100.], 0).1,
            "the hand went back"
        );
        assert!(!pulled_by(&[-40., -80.], 0).1);
    }

    #[test]
    fn a_sheet_goes_back_to_its_place() {
        let (mut pull, _) = pulled_by(&[-81.], 500);
        assert_eq!(pull.offset, -9., "it hardly moves up");
        let (then, _) = pull.back.unwrap();
        assert!(pull.place(then + crate::motion::CONTROL / 2, false).1);
        assert_eq!(
            pull.place(then + crate::motion::CONTROL, false),
            (0., false)
        );
        let (mut pull, _) = pulled_by(&[50.], 500);
        assert_eq!(pull.place(Instant::now(), true), (0., false), "at once");
    }
}
