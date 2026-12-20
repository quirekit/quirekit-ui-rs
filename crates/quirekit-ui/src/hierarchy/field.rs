//! The closed field and the panel with a search box, shared by both ways to choose.
use crate::{
    ButtonKind, ButtonLook, Choice, Controls,
    handler::{Handler, Run},
    overlay::{apart, appear, measure},
};
use gpui_kit::{
    AnyElement, App, Bounds, Context, ElementId, Entity, FocusHandle, Pixels, SharedString,
    TestSupportExt, Window,
    base::{DeferredPopover, GlobalState, actions::Cancel},
    component::input::InputState,
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

/// The narrowest panel that shows one list, so that names have room under a short field.
pub(super) const PANEL: f32 = 288.;
/// Space kept to the edge of the window.
pub(super) const EDGE: f32 = 8.;
/// Space between the field and its panel.
const GAP: f32 = 6.;
/// Tallest list below the search box.
pub(super) const HEIGHT: f32 = 260.;

type Opened = Rc<dyn Fn(bool, &mut App)>;

pub(super) struct Field {
    pub ui: Controls,
    pub id: ElementId,
    pub label: SharedString,
    pub text: String,
    pub placeholder: SharedString,
    pub width: f32,
    pub disabled: bool,
    /// Empties the field. Without it there is nothing to clear.
    pub clear: Option<Run>,
    /// Told when the panel opens and closes.
    pub opened: Opened,
}

struct State {
    open: bool,
    focus: FocusHandle,
    query: Entity<InputState>,
    /// Where the field was painted.
    bounds: Bounds<Pixels>,
    /// The left side of the panel. While it is open it moves only to the left, so
    /// that a level that closes does not pull the rows away from the pointer.
    left: Pixels,
    nested: Option<DeferredPopover>,
}

impl State {
    fn show(&mut self, open: bool, cx: &mut Context<Self>) {
        self.open = open;
        self.left = self.bounds.left();
        self.nested = open.then(|| GlobalState::register_deferred_popover(cx));
        cx.notify();
    }

    /// Moves a panel of this width into the window.
    fn place(&mut self, width: Pixels, window: Pixels) -> Bounds<Pixels> {
        self.left = self.left.min(window - width - px(EDGE)).max(px(EDGE));
        let mut opener = self.bounds;
        opener.origin.x = self.left;
        opener
    }
}

/// What the open panel offers.
pub(super) struct Panel {
    /// Shown until something is typed.
    pub browse: AnyElement,
    pub width: Pixels,
    /// Width of the results of a search.
    pub results: Pixels,
    /// Tallest list of results.
    pub height: f32,
    /// Where the down arrow goes from the search box.
    pub focus: FocusHandle,
    pub found: Vec<Choice<SharedString>>,
    pub selected: Vec<SharedString>,
    pub choose: Handler<SharedString>,
}

/// Closes the panel and gives the keyboard back to the field.
pub(super) type Close = Run;

impl Field {
    /// `panel` is called only while the field is open.
    pub(crate) fn draw(
        self,
        panel: impl FnOnce(Close, &mut Window, &mut App) -> Panel,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let ui = self.ui;
        let state = window.use_keyed_state((self.id.clone(), "field"), cx, |window, cx| State {
            open: false,
            focus: cx.focus_handle(),
            query: cx.new(|cx| crate::locale::field(|words| words.hierarchy.search, window, cx)),
            bounds: Bounds::default(),
            left: px(0.),
            nested: None,
        });
        let (open, focus, query) = {
            let state = state.read(cx);
            (
                state.open && !self.disabled,
                state.focus.clone(),
                state.query.clone(),
            )
        };
        let empty = self.text.is_empty();
        let text: SharedString = match empty {
            true => self.placeholder,
            false => self.text.into(),
        };
        let trigger = ui
            .button(
                (self.id.clone(), "trigger"),
                text.clone(),
                ButtonKind::Neutral,
            )
            .look(ButtonLook::Outline)
            .disabled(self.disabled)
            .track_focus(&focus)
            .field(
                crate::locale().said(&self.label, &text),
                px(self.width),
                self.clear.as_ref().map_or(px(0.), |_| ui.inset_room()),
                empty,
            );
        let opened = self.opened;
        let trigger = trigger.on_click({
            let (state, opened) = (state.clone(), opened.clone());
            move |_, window, cx| {
                let next = !state.read(cx).open;
                opened(next, cx);
                state.update(cx, |state, cx| state.show(next, cx));
                if next {
                    let query = state.read(cx).query.clone();
                    query.update(cx, |query, cx| query.set_value("", window, cx));
                    // The search box is on screen from the next frame on.
                    window.defer(cx, move |window, cx| {
                        query.update(cx, |query, cx| query.focus(window, cx));
                    });
                }
            }
        });
        let popup = open.then(|| {
            let close: Close = {
                let (state, focus) = (state.clone(), focus.clone());
                let opened = opened.clone();
                Rc::new(move |window, cx| {
                    opened(false, cx);
                    state.update(cx, |state, cx| state.show(false, cx));
                    focus.focus(window, cx);
                })
            };
            let panel = panel(close.clone(), window, cx);
            let choose = panel.choose;
            let view = window.viewport_size().width;
            let width = match query.read(cx).value().trim() {
                "" => panel.width,
                _ => panel.results,
            }
            .min(view - px(EDGE * 2.));
            let finder = ui
                .finder(
                    (self.id.clone(), "finder"),
                    self.label.clone(),
                    &query,
                    panel.found,
                    &panel.selected,
                    move |key, window, cx| choose(key, window, cx),
                )
                .height(panel.height)
                .browse(panel.browse, &panel.focus);
            let away = state.clone();
            let surface = ui
                .overlay()
                .id("list")
                .test_support()
                .w(width)
                .overflow_hidden()
                .key_context("PopoverContent")
                .on_action(move |_: &Cancel, window, cx| close(window, cx))
                .on_mouse_down_out(move |event, _, cx| {
                    // A press on the field closes the panel by itself.
                    if !away.read(cx).bounds.contains(&event.position) {
                        opened(false, cx);
                        away.update(cx, |state, cx| state.show(false, cx));
                    }
                })
                .child(finder);
            let opener = state.update(cx, |state, _| state.place(width, view));
            apart(opener, GAP, appear(surface, "hierarchy-enter", cx))
        });
        let clear = self
            .clear
            .filter(|_| !empty && !self.disabled)
            .map(|clear| {
                let button = ui.clear_button(
                    (crate::locale().common.clear)(&self.label),
                    Some(move |window: &mut Window, cx: &mut App| {
                        clear(window, cx);
                        focus.focus(window, cx);
                    }),
                );
                // Before the arrow, which is 16 wide and 8 from the edge.
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right(px(28.))
                    .flex()
                    .items_center()
                    .child(button)
            });
        div()
            .id(self.id)
            .relative()
            .flex_none()
            .w(px(self.width))
            .child(trigger)
            .children(clear)
            .child(measure(move |bounds, cx| {
                state.update(cx, |state, _| state.bounds = bounds);
            }))
            .children(popup)
            .into_any_element()
    }
}
