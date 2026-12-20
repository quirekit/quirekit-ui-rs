//! The editor for any color: an area, sliders, the screen and typed values.

use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    AnyElement, App, Bounds, Context, Div, Entity, EntityId, FocusHandle, KeyDownEvent,
    MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, Render, Role, SharedString, Subscription,
    TestSupportExt, Window, canvas,
    component::input::{InputEvent, InputState},
    div,
    prelude::*,
    px,
};

use super::{
    ColorEdit, ColorValue, Extras, eyedropper, next_gesture,
    track::Part,
    value::{Format, Hsb},
};
use crate::{
    ButtonKind, ButtonLook, Choice, Controls, IconName,
    handler::{Handler, Run},
    hold::keep_cursor,
};

/// Width of its content.
pub(super) const WIDTH: f32 = 272.;
const GAP: f32 = 6.;

/// What the host draws the editor with.
pub(crate) struct Host {
    pub ui: Controls,
    pub extras: Extras,
    pub current: Option<ColorValue>,
    pub change: Handler<ColorEdit>,
    pub header: Option<Header>,
}

/// What confirms a color and what leaves without one, for an editor that
/// takes the place of the palette.
#[derive(Clone)]
pub(super) struct Header {
    pub back: Run,
    pub apply: Handler<ColorEdit>,
}

/// The color being adjusted. It changes the host's color as it goes, or only
/// when confirmed with a [`Header`].
pub(super) struct ColorEditor {
    ui: Controls,
    extras: Extras,
    color: Hsb,
    /// The host's color when last drawn.
    seen: Option<ColorValue>,
    format: Format,
    hex: Entity<InputState>,
    channels: [Entity<InputState>; 3],
    alpha: Entity<InputState>,
    /// What the pointer holds.
    held: Option<Part>,
    gesture: u64,
    /// Whether the gesture changed the color without having ended.
    pending: bool,
    places: [Rc<Cell<Bounds<Pixels>>>; 3],
    focus: [FocusHandle; 3],
    /// Whether the list of formats is open.
    listing: Rc<Cell<bool>>,
    change: Option<Handler<ColorEdit>>,
    header: Option<Header>,
    #[cfg(target_os = "macos")]
    sampling: Option<gpui_kit::Task<()>>,
    _events: Vec<Subscription>,
}

impl ColorEditor {
    pub(crate) fn new(
        ui: Controls,
        extras: Extras,
        current: Option<ColorValue>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut number = |most: f64, step: f64| {
            cx.new(|cx| {
                InputState::new(window, cx)
                    .min(0.)
                    .max(most)
                    .step(step)
                    .validate(|text, _| text.chars().all(|c| c.is_ascii_digit() || c == '.'))
            })
        };
        let channels = [(); 3].map(|()| number(255., 1.));
        let alpha = number(1., 0.01);
        let hex = cx.new(|cx| InputState::new(window, cx));
        let inputs = channels.iter().chain([&alpha, &hex]);
        let events = inputs
            .map(|input| {
                cx.subscribe_in(input, window, |this, input, event, window, cx| {
                    this.typed(input, event, window, cx);
                })
            })
            .collect();
        let editor = Self {
            ui,
            extras,
            color: current.unwrap_or(extras.start.into()).into(),
            seen: current,
            format: Format::default(),
            hex,
            channels,
            alpha,
            held: None,
            gesture: next_gesture(),
            pending: false,
            places: Default::default(),
            focus: [(); 3].map(|()| cx.focus_handle()),
            listing: Rc::default(),
            change: None,
            header: None,
            #[cfg(target_os = "macos")]
            sampling: None,
            _events: events,
        };
        editor.write(None, window, cx);
        editor
    }

    /// Takes over what the host drew last.
    pub(crate) fn follow(&mut self, host: Host, window: &mut Window, cx: &mut Context<Self>) {
        self.ui = host.ui;
        self.extras = host.extras;
        self.change = Some(host.change);
        self.header = host.header;
        if host.current == self.seen {
            return;
        }
        self.seen = host.current;
        if let Some(current) = host.current
            && current != self.value()
        {
            self.color = self.color.follow(current);
            self.write(None, window, cx);
        }
    }

    /// Where the keyboard goes when it opens.
    pub(crate) fn area(&self) -> FocusHandle {
        self.focus[Part::Area as usize].clone()
    }

    pub(crate) fn is_listing(&self) -> bool {
        self.listing.get()
    }

    fn value(&self) -> ColorValue {
        let mut value = self.color.value();
        if !self.extras.alpha {
            value.alpha = 255;
        }
        value
    }

    fn set(
        &mut self,
        color: Hsb,
        source: Option<EntityId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if color == self.color {
            return;
        }
        let before = self.value();
        self.color = color;
        self.write(source, window, cx);
        cx.notify();
        if self.value() != before {
            self.pending = true;
            self.report(false, window, cx);
        }
    }

    fn report(&self, done: bool, window: &mut Window, cx: &mut App) {
        if let Some(change) = self.change.as_ref().filter(|_| self.header.is_none()) {
            let edit = ColorEdit {
                color: Some(self.value()),
                gesture: self.gesture,
                done,
                closes: false,
            };
            change(&edit, window, cx);
        }
    }

    /// Ends the gesture, if it changed anything.
    pub(crate) fn finish(&mut self, window: &mut Window, cx: &mut App) {
        self.held = None;
        if std::mem::take(&mut self.pending) {
            self.report(true, window, cx);
        }
    }

    fn begin(&mut self, window: &mut Window, cx: &mut App) {
        self.finish(window, cx);
        self.gesture = next_gesture();
    }

    /// Shows the color in every field but the one it was typed in.
    fn write(&self, source: Option<EntityId>, window: &mut Window, cx: &mut App) {
        let mut put = |input: &Entity<InputState>, text: String| {
            if Some(input.entity_id()) != source && input.read(cx).value() != text.as_str() {
                input.update(cx, |input, cx| input.set_value(text, window, cx));
            }
        };
        put(&self.hex, self.value().code());
        for (input, value) in self.channels.iter().zip(self.color.channels(self.format)) {
            put(input, value.to_string());
        }
        let alpha = (self.color.alpha * 100.).round() / 100.;
        put(&self.alpha, alpha.to_string());
    }

    fn typed(
        &mut self,
        input: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Focus => return self.begin(window, cx),
            InputEvent::Blur | InputEvent::PressEnter { .. } => {
                self.finish(window, cx);
                // A value left unfinished gives way to the color in use.
                return self.write(None, window, cx);
            }
            InputEvent::Change => {}
        }
        let text = input.read(cx).value();
        let next = if *input == self.hex {
            ColorValue::parse(&text).map(|color| self.color.follow(color))
        } else {
            text.parse::<f32>().ok().map(|value| {
                let channel = self.channels.iter().position(|channel| channel == input);
                match channel {
                    Some(index) => self.color.with_channel(self.format, index, value),
                    None => Hsb {
                        alpha: value.clamp(0., 1.),
                        ..self.color
                    },
                }
            })
        };
        if let Some(next) = next {
            self.set(next, Some(input.entity_id()), window, cx);
        }
    }

    fn choose_format(&mut self, format: Format, window: &mut Window, cx: &mut Context<Self>) {
        self.format = format;
        for (input, (_, most)) in self.channels.iter().zip(format.channels()) {
            input.update(cx, |input, cx| {
                input.set_max(Some(f64::from(most)), window, cx);
            });
        }
        self.write(None, window, cx);
        cx.notify();
    }

    fn sample(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        #[cfg(target_os = "macos")]
        {
            let picked = eyedropper::pick();
            self.sampling = Some(cx.spawn_in(window, async move |this, cx| {
                let picked = picked.await;
                let _ = this.update_in(cx, |this, window, cx| {
                    if let Ok(color) = picked {
                        this.begin(window, cx);
                        let alpha = this.color.alpha;
                        let next = this.color.follow(color);
                        this.set(Hsb { alpha, ..next }, None, window, cx);
                        this.finish(window, cx);
                    }
                    this.sampling = None;
                });
            }));
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (window, cx);
    }

    /// A surface to drag on, with its keys.
    fn track(
        &self,
        part: Part,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let index = part as usize;
        let place = self.places[index].clone();
        let focused = self.focus[index].is_focused(window) && window.last_input_was_keyboard();
        part.draw(self.color, focused)
            .id(("track", index))
            .test_support()
            .role(Role::Slider)
            .aria_label(part.label())
            .aria_value(part.words(self.color))
            .track_focus(&self.focus[index])
            .tab_index(0)
            .cursor(part.cursor(false))
            .when(self.held == Some(part), |s| {
                s.child(keep_cursor(part.cursor(true)))
            })
            .child(
                canvas(move |bounds, _, _| place.set(bounds), |_, _, _, _| {})
                    .absolute()
                    .inset_0(),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &gpui_kit::MouseDownEvent, window, cx| {
                    this.focus[index].focus(window, cx);
                    // The page would otherwise take the focus back.
                    window.prevent_default();
                    this.begin(window, cx);
                    this.held = Some(part);
                    let next = part.read(this.color, event.position, this.places[index].get());
                    this.set(next, None, window, cx);
                }),
            )
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                let key = &event.keystroke;
                let Some(next) = part.step(this.color, &key.key, key.modifiers.shift) else {
                    return;
                };
                cx.stop_propagation();
                if !event.is_held {
                    this.begin(window, cx);
                }
                this.set(next, None, window, cx);
            }))
            .on_key_up(cx.listener(|this, _, window, cx| this.finish(window, cx)))
    }

    /// Follows the pointer anywhere in the window while it holds a thumb.
    fn drag(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let editor = cx.entity();
        canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let moved = editor.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if !phase.capture() {
                        return;
                    }
                    let Some(part) = moved.read(cx).held else {
                        return;
                    };
                    cx.stop_propagation();
                    moved.update(cx, |this, cx| {
                        // The button came up outside the window.
                        if event.pressed_button != Some(MouseButton::Left) {
                            return this.finish(window, cx);
                        }
                        let place = this.places[part as usize].get();
                        this.set(
                            part.read(this.color, event.position, place),
                            None,
                            window,
                            cx,
                        );
                    });
                });
                window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
                    if phase.capture() && editor.read(cx).held.is_some() {
                        editor.update(cx, |this, cx| this.finish(window, cx));
                    }
                });
            },
        )
        .absolute()
        .size_0()
    }

    fn header(&self, header: &Header, cx: &Context<Self>) -> Div {
        let (back, apply) = (header.back.clone(), header.apply.clone());
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                self.ui
                    .button("back", crate::locale().color.back, ButtonKind::Ghost)
                    .look(ButtonLook::Text)
                    .icon(IconName::ChevronLeft)
                    .px_0()
                    .on_click(move |_, window, cx| back(window, cx)),
            )
            .child(
                self.ui
                    .button("confirm", crate::locale().color.apply, ButtonKind::Primary)
                    .look(ButtonLook::Text)
                    .px_0()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let edit = ColorEdit::choice(Some(this.value()));
                        apply(&edit, window, cx);
                    })),
            )
    }

    fn inputs(&self, cx: &mut Context<Self>) -> Div {
        let ui = self.ui;
        let named = |label: &'static str, control: AnyElement| {
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .gap(px(4.))
                .child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(20.))
                        .text_color(ui.colors.tool().ink)
                        .child(label),
                )
                .child(control)
        };
        let formats = Format::ALL.map(|format| Choice::new(format.name(), format, format.name()));
        let format = named(
            crate::locale().color.format,
            ui.select(
                "format",
                crate::locale().color.format_label,
                formats,
                &self.format,
                cx.listener(|this, format: &Format, window, cx| {
                    this.choose_format(*format, window, cx);
                }),
            )
            .report_open(self.listing.clone())
            .into_any_element(),
        );
        let alpha = self.extras.alpha.then(|| {
            let field = ui
                .number_input(crate::locale().color.opacity, &self.alpha)
                .plain();
            named("Alpha", field.into_any_element())
                .flex_none()
                .w(px(56.))
        });
        let row = || div().flex().gap(px(GAP));
        if self.format == Format::Hex {
            let field = ui.input("hex", crate::locale().color.hex, &self.hex);
            let value = named(crate::locale().color.value, field.into_any_element()).flex_1();
            let format = format.flex_none().w(px(88.));
            return row().child(format).child(value).children(alpha);
        }
        let names = self.format.channels();
        let channels = self.channels.iter().zip(names).map(|(input, (name, _))| {
            let label = SharedString::from(format!("{} {name}", self.format.name()));
            let field = ui.number_input(label, input).plain();
            named(name, field.into_any_element()).flex_1()
        });
        div()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .child(format)
            .child(row().children(channels).children(alpha))
    }
}

impl Render for ColorEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pipette = (self.extras.eyedropper && eyedropper::AVAILABLE).then(|| {
            self.ui
                .icon_button(
                    "eyedropper",
                    crate::locale().color.eyedropper,
                    IconName::Pipette,
                    ButtonKind::Ghost,
                )
                .look(ButtonLook::Outline)
                .flex_none()
                .on_click(cx.listener(|this, _, window, cx| this.sample(window, cx)))
        });
        let alpha = self
            .extras
            .alpha
            .then(|| self.track(Part::Alpha, window, cx));
        let sliders = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(GAP))
            .child(self.track(Part::Hue, window, cx))
            .children(alpha);
        let header = self.header.as_ref().map(|header| self.header(header, cx));
        div()
            .id("color-editor")
            .test_support()
            .role(Role::Group)
            .aria_label(crate::locale().color.editor)
            .flex()
            .flex_col()
            .gap(px(GAP))
            .w(px(WIDTH))
            .text_size(px(13.))
            .line_height(px(21.))
            .text_color(self.ui.colors.text)
            .children(header)
            .child(self.track(Part::Area, window, cx))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(GAP))
                    .children(pipette)
                    .child(sliders),
            )
            .child(self.inputs(cx))
            .child(self.drag(cx))
    }
}
