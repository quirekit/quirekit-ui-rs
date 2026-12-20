//! A long press on the content that starts a selection, and the drag that
//! extends it.
use super::press::{Press, Step};
use crate::handler::Handler;
use gpui_kit::{
    App, Bounds, Context, DispatchPhase, ElementId, Entity, Hitbox, HitboxBehavior, LongPressEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, ScrollEvent,
    Subscription, Task, TouchPhase, Window, canvas, prelude::*, px,
};
use std::time::Duration;

/// Where a gesture began and where it is, in window coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GestureSample {
    /// Where it began.
    pub origin: Point<Pixels>,
    /// Where it is.
    pub point: Point<Pixels>,
}

/// A step of a press that may become a selection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GestureEvent {
    /// Held long enough: show that a selection can begin here.
    Held(GestureSample),
    /// Let go without moving: offer what can be done here.
    LongPress(GestureSample),
    /// The first move after the hold.
    Start(GestureSample),
    /// A further move.
    Change(GestureSample),
    /// Let go after moving.
    Complete(GestureSample),
    /// Given up after the hold. What was selected so far stays up to the host.
    Cancel(GestureSample),
}

/// Listens for long presses over the element it is placed in, without
/// covering it. Make that element `relative`. Taps and scrolling stay as they
/// are. A finger is recognized by the system; see `mouse` for the mouse.
#[derive(IntoElement)]
pub struct SelectionGesture {
    id: ElementId,
    on: Handler<GestureEvent>,
    disabled: bool,
    mouse: bool,
    delay: Duration,
    tolerance: f32,
}

/// Listen for long presses over the parent element.
pub fn selection_gesture(
    id: impl Into<ElementId>,
    on: impl Fn(&GestureEvent, &mut Window, &mut App) + 'static,
) -> SelectionGesture {
    SelectionGesture {
        id: id.into(),
        on: std::rc::Rc::new(on),
        disabled: false,
        mouse: false,
        delay: super::handles::HOLD,
        tolerance: super::handles::TOLERANCE,
    }
}

impl SelectionGesture {
    setters! {
        /// Give up a gesture and start no other.
        value disabled: bool;
        /// Take a held mouse button as a finger, as a preview on a desktop does.
        flag mouse;
        /// How long the mouse is held.
        value delay: Duration;
        /// How far the mouse may move while it is held, in logical pixels.
        value tolerance: f32;
    }
}

struct Running {
    press: Press,
    sample: GestureSample,
    on: Handler<GestureEvent>,
    /// Runs until the mouse is held long enough.
    timer: Option<Task<()>>,
    /// Takes Escape while a gesture is accepted.
    escape: Option<Subscription>,
    _active: Subscription,
}

type Events = Vec<GestureEvent>;

/// Changes the state, then tells the host, which may draw again.
fn drive(
    state: &Entity<Running>,
    window: &mut Window,
    cx: &mut App,
    change: impl FnOnce(&mut Running) -> Events,
) {
    let (events, on) = state.update(cx, |state, _| (change(state), state.on.clone()));
    for event in events {
        on(&event, window, cx);
    }
}

impl Running {
    fn new(on: Handler<GestureEvent>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let active = cx.observe_window_activation(window, |_, window, cx| {
            if !window.is_window_active() {
                let state = cx.entity();
                window.defer(cx, move |window, cx| {
                    drive(&state, window, cx, Self::cancel)
                });
            }
        });
        Self {
            press: Press::default(),
            sample: GestureSample::default(),
            on,
            timer: None,
            escape: None,
            _active: active,
        }
    }

    fn finish(&mut self) {
        self.press = Press::default();
        self.timer = None;
        self.escape = None;
    }

    fn cancel(&mut self) -> Events {
        let accepted = self.press.selecting();
        self.finish();
        accepted
            .then_some(GestureEvent::Cancel(self.sample))
            .into_iter()
            .collect()
    }

    fn hold(&mut self) -> Events {
        self.timer = None;
        let held = self.press.hold();
        held.then_some(GestureEvent::Held(self.sample))
            .into_iter()
            .collect()
    }

    fn moved(&mut self, point: Point<Pixels>) -> Events {
        if !self.press.active() {
            return Vec::new();
        }
        let step = self.press.step(point);
        match step {
            Step::Within => return Vec::new(),
            Step::Early => return self.cancel(),
            Step::Begun | Step::On => {}
        }
        self.sample.point = point;
        match step {
            Step::Begun => vec![
                GestureEvent::Start(self.sample),
                GestureEvent::Change(self.sample),
            ],
            _ => vec![GestureEvent::Change(self.sample)],
        }
    }

    fn release(&mut self, point: Point<Pixels>) -> Events {
        let mut events = match point == self.sample.point {
            true => Vec::new(),
            false => self.moved(point),
        };
        self.sample.point = point;
        if self.press.held() {
            events.push(GestureEvent::LongPress(self.sample));
        } else if self.press.selecting() {
            events.push(GestureEvent::Complete(self.sample));
        }
        self.finish();
        events
    }
}

/// Gives up on Escape for as long as the gesture is accepted.
fn watch_escape(state: &Entity<Running>, cx: &mut App) {
    let running = state.clone();
    let escape = cx.intercept_keystrokes(move |event, window, cx| {
        if event.keystroke.key == "escape" {
            cx.stop_propagation();
            drive(&running, window, cx, Running::cancel);
        }
    });
    state.update(cx, |state, _| state.escape = Some(escape));
}

/// The finger, whose hold the window recognizes. Taking the start of it keeps
/// the rest from scrolling.
fn touched(state: &Entity<Running>, event: &LongPressEvent, window: &mut Window, cx: &mut App) {
    match event.phase {
        TouchPhase::Started => {
            window.prevent_default();
            watch_escape(state, cx);
            let sample = GestureSample {
                origin: event.start_position,
                point: event.start_position,
            };
            drive(state, window, cx, |state| {
                state.sample = sample;
                state.press = Press::waiting(sample.origin, px(super::handles::TOLERANCE));
                state.hold()
            });
        }
        TouchPhase::Moved => drive(state, window, cx, |state| state.moved(event.position)),
        TouchPhase::Ended => drive(state, window, cx, |state| state.release(event.position)),
        TouchPhase::Cancelled => drive(state, window, cx, Running::cancel),
    }
    cx.stop_propagation();
}

/// The mouse, held down. Once it is a gesture, what it goes over hears nothing
/// of it, so no click follows.
fn listen_to_mouse(
    state: &Entity<Running>,
    hitbox: Hitbox,
    delay: Duration,
    tolerance: Pixels,
    window: &mut Window,
) {
    let running = state.clone();
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
        let free = !running.read(cx).press.active();
        if phase != DispatchPhase::Bubble
            || event.button != MouseButton::Left
            || !free
            || !hitbox.is_hovered(window)
        {
            return;
        }
        let held = running.clone();
        let timer = window.spawn(cx, async move |cx| {
            cx.background_executor().timer(delay).await;
            _ = cx.update(|window, cx| {
                watch_escape(&held, cx);
                drive(&held, window, cx, Running::hold);
            });
        });
        let origin = event.position;
        running.update(cx, |state, _| {
            state.press = Press::waiting(origin, tolerance);
            state.sample = GestureSample {
                origin,
                point: origin,
            };
            state.timer = Some(timer);
        });
    });
    let running = state.clone();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
        if phase == DispatchPhase::Capture && running.read(cx).press.active() {
            drive(&running, window, cx, |state| state.moved(event.position));
            if running.read(cx).press.selecting() {
                cx.stop_propagation();
            }
        }
    });
    let running = state.clone();
    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
        if phase == DispatchPhase::Capture && running.read(cx).press.active() {
            if running.read(cx).press.selecting() {
                cx.stop_propagation();
            }
            drive(&running, window, cx, |state| state.release(event.position));
        }
    });
    let running = state.clone();
    window.on_mouse_event(move |_: &ScrollEvent, phase, window, cx| {
        if phase == DispatchPhase::Capture && running.read(cx).press.active() {
            drive(&running, window, cx, Running::cancel);
        }
    });
}

impl RenderOnce for SelectionGesture {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let on = self.on.clone();
        let state =
            window.use_keyed_state(self.id, cx, move |window, cx| Running::new(on, window, cx));
        state.update(cx, |state, _| state.on = self.on);
        if self.disabled {
            if state.read(cx).press.active() {
                let state = state.clone();
                window.defer(cx, move |window, cx| {
                    drive(&state, window, cx, Running::cancel);
                });
            }
            return gpui_kit::div().into_any_element();
        }
        let (mouse, delay, tolerance) = (self.mouse, self.delay, px(self.tolerance));
        canvas(
            |bounds: Bounds<Pixels>, window, _| {
                window.insert_hitbox(bounds, HitboxBehavior::Normal)
            },
            move |_, hitbox, window, _| {
                if mouse {
                    listen_to_mouse(&state, hitbox.clone(), delay, tolerance, window);
                }
                let running = state.clone();
                window.on_mouse_event(move |event: &LongPressEvent, phase, window, cx| {
                    let taken = running.read(cx).press.active();
                    let starts = event.phase == TouchPhase::Started && hitbox.is_hovered(window);
                    if phase == DispatchPhase::Bubble && (taken || starts) {
                        touched(&running, event, window, cx);
                    }
                });
            },
        )
        .absolute()
        .inset_0()
        .into_any_element()
    }
}
