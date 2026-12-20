//! The handles at the ends of a selection, drawn over the content and dragged
//! with a finger.
use super::press::{Press, Step};
use crate::{Controls, handler::Handler, overlay::measure};
use gpui_kit::{
    AnyElement, App, Bounds, Context, CursorStyle, DispatchPhase, Div, ElementId, Entity,
    HitboxBehavior, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Rgba,
    Role, Subscription, Task, TestSupportExt, TouchDragEvent, TouchPhase, Window, canvas, div,
    point, prelude::*, px,
};
use std::{rc::Rc, time::Duration};

/// How long a press is held, and how far it may move meanwhile.
pub(super) const HOLD: Duration = Duration::from_millis(450);
pub(super) const TOLERANCE: f32 = 8.;
/// The side of the square that takes the finger, and of the knob in it.
const GRIP: f32 = 44.;
const KNOB: f32 = 16.;

/// One end of a selection: a line as tall as the text, in the coordinates of
/// the element the handles are placed in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CaretLine {
    /// From the left edge.
    pub x: f32,
    /// From the top edge.
    pub y: f32,
    /// As tall as the text.
    pub height: f32,
}

/// What is selected. An end without a line is out of sight and has no handle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SelectionShape {
    /// Nothing is selected; the caret stands here.
    Caret(Option<CaretLine>),
    /// Text is selected.
    Range {
        /// Where the selection began.
        anchor: Option<CaretLine>,
        /// Where it ends.
        focus: Option<CaretLine>,
        /// Whether the focus is before the anchor.
        backward: bool,
    },
}

/// Which end a handle moves. It stays the same when the ends pass each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionEnd {
    /// The caret.
    Caret,
    /// Where the selection began.
    Anchor,
    /// Where it ends.
    Focus,
}

/// Where a dragged handle is, in window coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandleDrag {
    /// The end being moved.
    pub end: SelectionEnd,
    /// The middle of the line that follows the finger: look for the text here.
    pub point: Point<Pixels>,
    /// The finger itself, to decide on scrolling.
    pub pointer: Point<Pixels>,
}

/// How a drag ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleEnd {
    /// Let go after moving.
    Released,
    /// Let go of a held caret that did not move.
    LongPress,
    /// Interrupted by the system.
    Cancelled,
}

/// Which way an arrow key moves an end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nudge {
    /// One step left.
    Left,
    /// One step right.
    Right,
    /// One line up.
    Up,
    /// One line down.
    Down,
}

/// What a handle asks of the host.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HandleEvent {
    /// A handle was taken.
    DragStart(HandleDrag),
    /// The caret was held: dragging it now selects from where it was.
    Held(HandleDrag),
    /// It moved.
    Drag(HandleDrag),
    /// The host keeps the selection it has, also when cancelled.
    DragEnd(HandleDrag, HandleEnd),
    /// An arrow key on a handle; `far` with Shift.
    Nudge {
        /// The end to move.
        end: SelectionEnd,
        /// Which way.
        to: Nudge,
        /// Move by more than one step.
        far: bool,
    },
}

/// Handles for a finger at the ends of a selection. Place it last in a
/// `relative` element; only the handles take the pointer.
#[derive(IntoElement)]
pub struct SelectionHandles {
    ui: Controls,
    id: ElementId,
    shape: SelectionShape,
    on: Handler<HandleEvent>,
    disabled: bool,
    selecting: bool,
}

impl Controls {
    /// Handles at the ends of `shape`. `on` receives what is done with them.
    pub fn selection_handles(
        self,
        id: impl Into<ElementId>,
        shape: SelectionShape,
        on: impl Fn(&HandleEvent, &mut Window, &mut App) + 'static,
    ) -> SelectionHandles {
        SelectionHandles {
            ui: self,
            id: id.into(),
            shape,
            on: Rc::new(on),
            disabled: false,
            selecting: false,
        }
    }
}

impl SelectionHandles {
    setters! {
        /// Show it as unavailable and ignore input.
        value disabled: bool;
        /// Whether a long press on the content is selecting: the ends are marked,
        /// and only the moving one keeps its handle.
        value selecting: bool;
    }
}

/// One handle as it is drawn.
#[derive(Clone, Copy)]
struct Shown {
    end: SelectionEnd,
    line: CaretLine,
    /// Above the line, at the start of a range; below it otherwise.
    above: bool,
    /// The first or last end of a range, or a caret.
    boundary: Option<bool>,
}

impl SelectionShape {
    fn line(&self, end: SelectionEnd) -> Option<CaretLine> {
        let line = match (*self, end) {
            (Self::Caret(line), SelectionEnd::Caret) => line,
            (Self::Range { anchor, .. }, SelectionEnd::Anchor) => anchor,
            (Self::Range { focus, .. }, SelectionEnd::Focus) => focus,
            _ => None,
        };
        line.filter(|line| line.height > 0. && line.x.is_finite() && line.y.is_finite())
    }

    fn shown(&self, end: SelectionEnd, selecting: bool) -> Option<Shown> {
        let line = self.line(end)?;
        let first = match *self {
            Self::Caret(_) => None,
            Self::Range { backward, .. } => Some((end == SelectionEnd::Anchor) != backward),
        };
        Some(Shown {
            end,
            line,
            above: first == Some(true) && !(selecting && end == SelectionEnd::Focus),
            boundary: first,
        })
    }

    /// Whether a drag of `end` that began on `self` goes on over `next`. A
    /// held caret may become a range, whose focus it then is.
    fn goes_on(&self, next: &Self, end: SelectionEnd, selecting: bool) -> bool {
        let caret = |shape: &Self| matches!(shape, Self::Caret(_));
        let promoted = selecting && end == SelectionEnd::Caret && !caret(next);
        if caret(self) != caret(next) && !promoted {
            return false;
        }
        let end = if promoted { SelectionEnd::Focus } else { end };
        next.line(end).is_some()
    }
}

struct Drag {
    press: Press,
    /// Where the overlay is in the window.
    origin: Point<Pixels>,
    /// From the middle of the line to where it was grabbed.
    grab: Point<Pixels>,
    last: Option<HandleDrag>,
    shape: SelectionShape,
    on: Handler<HandleEvent>,
    timer: Option<Task<()>>,
    escape: Option<Subscription>,
    _active: Subscription,
}

type Events = Vec<HandleEvent>;

/// Changes the state, then tells the host, which may draw again.
fn drive(
    state: &Entity<Drag>,
    window: &mut Window,
    cx: &mut App,
    change: impl FnOnce(&mut Drag) -> Events,
) {
    let (events, on) = state.update(cx, |state, cx| {
        let events = change(state);
        if !events.is_empty() {
            cx.notify();
        }
        (events, state.on.clone())
    });
    for event in events {
        on(&event, window, cx);
    }
}

impl Drag {
    fn new(
        shape: SelectionShape,
        on: Handler<HandleEvent>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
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
            origin: Point::default(),
            grab: Point::default(),
            last: None,
            shape,
            on,
            timer: None,
            escape: None,
            _active: active,
        }
    }

    fn finish(&mut self, how: HandleEnd) -> Events {
        self.press = Press::default();
        self.timer = None;
        self.escape = None;
        let last = self.last.take();
        last.map(|last| HandleEvent::DragEnd(last, how))
            .into_iter()
            .collect()
    }

    fn cancel(&mut self) -> Events {
        self.finish(HandleEnd::Cancelled)
    }

    fn begin(&mut self, shown: Shown, pointer: Point<Pixels>) -> Events {
        let line = shown.line;
        let middle = self.origin + point(px(line.x), px(line.y + line.height / 2.));
        self.grab = pointer - middle;
        self.press = match shown.end {
            SelectionEnd::Caret => Press::waiting(pointer, px(TOLERANCE)),
            _ => Press::moving(pointer),
        };
        let drag = HandleDrag {
            end: shown.end,
            point: middle,
            pointer,
        };
        self.last = Some(drag);
        vec![HandleEvent::DragStart(drag)]
    }

    fn hold(&mut self) -> Events {
        self.timer = None;
        match self.last {
            Some(last) if self.press.hold() => vec![HandleEvent::Held(last)],
            _ => Vec::new(),
        }
    }

    fn moved(&mut self, pointer: Point<Pixels>) -> Events {
        let grab = self.grab;
        let Some(last) = &mut self.last else {
            return Vec::new();
        };
        if self.press.step(pointer) == Step::Within || last.pointer == pointer {
            return Vec::new();
        }
        last.pointer = pointer;
        last.point = pointer - grab;
        vec![HandleEvent::Drag(*last)]
    }

    fn release(&mut self, pointer: Point<Pixels>) -> Events {
        let mut events = self.moved(pointer);
        let how = match self.press.held() {
            true => HandleEnd::LongPress,
            false => HandleEnd::Released,
        };
        events.extend(self.finish(how));
        events
    }
}

/// Takes hold of a handle: a caret also waits for a hold, and Escape gives up.
fn grab(state: &Entity<Drag>, shown: Shown, at: Point<Pixels>, window: &mut Window, cx: &mut App) {
    if state.read(cx).press.active() {
        return;
    }
    let running = state.clone();
    let escape = cx.intercept_keystrokes(move |event, window, cx| {
        if event.keystroke.key == "escape" {
            cx.stop_propagation();
            drive(&running, window, cx, Drag::cancel);
        }
    });
    let held = state.clone();
    let timer = (shown.end == SelectionEnd::Caret).then(|| {
        window.spawn(cx, async move |cx| {
            cx.background_executor().timer(HOLD).await;
            _ = cx.update(|window, cx| drive(&held, window, cx, Drag::hold));
        })
    });
    drive(state, window, cx, |state| {
        state.escape = Some(escape);
        state.timer = timer;
        state.begin(shown, at)
    });
}

/// Follows the pointer over the whole window while a handle is held.
fn follow(state: &Entity<Drag>, window: &mut Window, cx: &App) {
    if state.read(cx).press.active() {
        window.set_window_cursor_style(CursorStyle::ClosedHand);
    }
    let running = state.clone();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
        if phase == DispatchPhase::Capture && running.read(cx).press.active() {
            cx.stop_propagation();
            drive(&running, window, cx, |state| state.moved(event.position));
        }
    });
    let running = state.clone();
    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
        if phase == DispatchPhase::Capture && running.read(cx).press.active() {
            cx.stop_propagation();
            drive(&running, window, cx, |state| state.release(event.position));
        }
    });
    let running = state.clone();
    window.on_mouse_event(move |event: &TouchDragEvent, phase, window, cx| {
        if phase != DispatchPhase::Capture || !running.read(cx).press.active() {
            return;
        }
        cx.stop_propagation();
        match event.phase {
            TouchPhase::Started => {}
            TouchPhase::Moved => drive(&running, window, cx, |s| s.moved(event.position)),
            TouchPhase::Ended => drive(&running, window, cx, |s| s.release(event.position)),
            TouchPhase::Cancelled => drive(&running, window, cx, Drag::cancel),
        }
    });
}

/// The two brackets that mark an end while selecting; a range shows the half
/// that faces it.
fn marker(boundary: Option<bool>, ink: Rgba) -> Div {
    let half = || {
        div()
            .absolute()
            .top_0()
            .w(px(4.))
            .h(px(8.))
            .border_color(ink)
    };
    let half = || half().border_t_2().border_b_2();
    div()
        .absolute()
        .top(px(-9.))
        .left(px(-6.))
        .w(px(12.))
        .h(px(8.))
        .when(boundary != Some(false), |s| {
            s.child(half().left_0().border_l_2())
        })
        .when(boundary != Some(true), |s| {
            s.child(half().right_0().border_r_2())
        })
}

impl SelectionHandles {
    fn grip(&self, shown: Shown, state: &Entity<Drag>, ink: Rgba) -> AnyElement {
        let (id, label) = match shown.boundary {
            None => ("caret-handle", crate::locale().selection.caret),
            Some(true) => ("start-handle", crate::locale().selection.start),
            Some(false) => ("end-handle", crate::locale().selection.end),
        };
        // The end, not its side, is what a drag keeps.
        let key = (id, shown.end as usize);
        let top = if shown.above {
            -30.
        } else {
            shown.line.height - 14.
        };
        let grip = div()
            .id(key)
            .test_support()
            .role(Role::Button)
            .aria_label(label)
            .absolute()
            .left(px(-GRIP / 2.))
            .top(px(top))
            .size(px(GRIP))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .child(div().size(px(KNOB)).rounded_full().bg(ink));
        if self.disabled {
            return grip.into_any_element();
        }
        let (on, end) = (self.on.clone(), shown.end);
        let (pressed, touched) = (state.clone(), state.clone());
        grip.occlude()
            .cursor_grab()
            .tab_index(0)
            .focus_visible(|s| s.shadow(self.ui.colors.ring()))
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    // The content keeps the keyboard.
                    window.prevent_default();
                    cx.stop_propagation();
                    grab(&pressed, shown, event.position, window, cx);
                },
            )
            .on_key_down(move |event, window, cx| {
                let keys = event.keystroke.modifiers;
                let to = match event.keystroke.key.as_str() {
                    "left" => Nudge::Left,
                    "right" => Nudge::Right,
                    "up" => Nudge::Up,
                    "down" => Nudge::Down,
                    _ => return,
                };
                if keys.alt || keys.control || keys.platform {
                    return;
                }
                cx.stop_propagation();
                let far = keys.shift;
                on(&HandleEvent::Nudge { end, to, far }, window, cx);
            })
            .child(
                canvas(
                    |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                    move |_, hitbox, window, _| {
                        window.on_mouse_event(move |event: &TouchDragEvent, phase, window, cx| {
                            if phase == DispatchPhase::Bubble
                                && event.phase == TouchPhase::Started
                                && hitbox.is_hovered(window)
                            {
                                window.prevent_default();
                                cx.stop_propagation();
                                grab(&touched, shown, event.start_position, window, cx);
                            }
                        });
                    },
                )
                .absolute()
                .inset_0(),
            )
            .into_any_element()
    }
}

impl RenderOnce for SelectionHandles {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (shape, on) = (self.shape, self.on.clone());
        let state = window.use_keyed_state(self.id.clone(), cx, move |window, cx| {
            Drag::new(shape, on, window, cx)
        });
        let running = state.read(cx);
        let holds = running.press.selecting();
        let lost = running
            .last
            .is_some_and(|last| self.disabled || !running.shape.goes_on(&shape, last.end, holds));
        state.update(cx, |state, _| {
            state.shape = shape;
            state.on = self.on.clone();
        });
        if lost {
            let state = state.clone();
            window.defer(cx, move |window, cx| {
                drive(&state, window, cx, Drag::cancel)
            });
        }
        let selecting = self.selecting || holds;
        let ink = self.ui.colors.primary;
        let ends = [
            SelectionEnd::Caret,
            SelectionEnd::Anchor,
            SelectionEnd::Focus,
        ];
        let ends = ends.map(|end| {
            let shown = shape.shown(end, selecting)?;
            let resting = selecting && end == SelectionEnd::Anchor;
            Some(
                div()
                    .absolute()
                    .left(px(shown.line.x))
                    .top(px(shown.line.y))
                    .w_0()
                    .h(px(shown.line.height))
                    .when(!resting, |s| {
                        s.child(
                            div()
                                .absolute()
                                .top_0()
                                .left(px(-1.))
                                .w(px(2.))
                                .h_full()
                                .bg(ink),
                        )
                        .child(self.grip(shown, &state, ink))
                    })
                    .when(selecting, |s| s.child(marker(shown.boundary, ink))),
            )
        });
        let placed = state.clone();
        div()
            .id(self.id)
            .absolute()
            .inset_0()
            .child(measure(move |bounds: Bounds<Pixels>, cx| {
                placed.update(cx, |state, _| state.origin = bounds.origin);
            }))
            .children(ends.into_iter().flatten())
            .child(
                canvas(
                    |_, _, _| (),
                    move |_, (), window, cx| follow(&state, window, cx),
                )
                .absolute()
                .size_0(),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINE: Option<CaretLine> = Some(CaretLine {
        x: 10.,
        y: 20.,
        height: 18.,
    });

    fn range(backward: bool) -> SelectionShape {
        SelectionShape::Range {
            anchor: LINE,
            focus: LINE,
            backward,
        }
    }

    #[test]
    fn the_first_end_has_its_handle_above() {
        let above = |shape: SelectionShape, end, selecting| {
            shape.shown(end, selecting).map(|shown| shown.above)
        };
        use SelectionEnd::{Anchor, Caret, Focus};
        assert_eq!(above(range(false), Anchor, false), Some(true));
        assert_eq!(above(range(false), Focus, false), Some(false));
        assert_eq!(above(range(true), Focus, false), Some(true));
        // While selecting, the moving end keeps its handle under the finger.
        assert_eq!(above(range(true), Focus, true), Some(false));
        assert_eq!(above(range(false), Caret, false), None);
        assert_eq!(above(SelectionShape::Caret(None), Caret, false), None);
    }

    #[test]
    fn only_a_held_caret_becomes_a_range() {
        let caret = SelectionShape::Caret(LINE);
        assert!(caret.goes_on(&range(false), SelectionEnd::Caret, true));
        assert!(!caret.goes_on(&range(false), SelectionEnd::Caret, false));
        assert!(range(false).goes_on(&range(true), SelectionEnd::Focus, false));
        assert!(!range(false).goes_on(&caret, SelectionEnd::Focus, false));
    }
}
