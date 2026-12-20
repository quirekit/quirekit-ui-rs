//! A palette, and an editor beside it, opened from a button, a settings row
//! or inside a menu.

use std::rc::Rc;

use gpui_kit::{
    Anchor, AnyElement, App, Bounds, ElementId, Entity, FocusHandle, MouseDownEvent, Pixels,
    SharedString, TestSupportExt, Window,
    base::{
        self, DeferredPopover, GlobalState, POPUP_PRIORITY, Placement, Positioner, actions::Cancel,
    },
    deferred, div,
    prelude::*,
    px,
};

use super::{
    ColorEdit, ColorValue, Extras,
    editor::{self, ColorEditor, Header, Host},
    palette::{Choose, More, Palette},
    swatch::sample,
};
use crate::{
    Button, Controls, Swatch,
    handler::{Handler, Run},
    overlay::{appear, measure},
};

/// Distance between the button and the palette.
const GAP: f32 = 6.;
const PAD: f32 = 16.;

/// Where the picker shows.
enum Place {
    /// Behind a button that shows the color.
    Button,
    /// Behind the button of a settings row, which says the color in words.
    Field(SharedString),
    /// In a panel the host opened.
    Panel,
}

/// Chooses a color. The host keeps the color and the recent ones.
#[derive(IntoElement)]
pub struct ColorPicker {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    place: Place,
    current: Option<ColorValue>,
    palette: Vec<Vec<Swatch>>,
    recent: Vec<u32>,
    reset: Option<SharedString>,
    extras: Extras,
    disabled: bool,
    trigger: Option<Button>,
    change: Handler<ColorEdit>,
}

impl Controls {
    /// A button that shows the color and opens the palette.
    pub fn color_picker(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        current: Option<impl Into<ColorValue>>,
        palette: impl IntoIterator<Item = Vec<Swatch>>,
        change: impl Fn(&ColorEdit, &mut Window, &mut App) + 'static,
    ) -> ColorPicker {
        ColorPicker {
            ui: self,
            id: id.into(),
            label: label.into(),
            place: Place::Button,
            current: current.map(Into::into),
            palette: palette.into_iter().collect(),
            recent: Vec::new(),
            reset: Some(crate::locale().color.none.into()),
            extras: Extras {
                more: true,
                alpha: false,
                eyedropper: true,
                start: 0x111827,
            },
            disabled: false,
            trigger: None,
            change: Rc::new(change),
        }
    }

    /// A settings row. `value` says what the color is in words, for text of
    /// several colors too.
    pub fn color_field(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
        current: Option<impl Into<ColorValue>>,
        palette: impl IntoIterator<Item = Vec<Swatch>>,
        change: impl Fn(&ColorEdit, &mut Window, &mut App) + 'static,
    ) -> ColorPicker {
        ColorPicker {
            place: Place::Field(value.into()),
            reset: Some(crate::locale().color.automatic.into()),
            ..self.color_picker(id, label, current, palette, change)
        }
    }

    /// The palette itself, for a panel of a menu. The editor takes its place,
    /// and its color counts once it is confirmed.
    pub fn color_panel(
        self,
        id: impl Into<ElementId>,
        current: Option<impl Into<ColorValue>>,
        palette: impl IntoIterator<Item = Vec<Swatch>>,
        change: impl Fn(&ColorEdit, &mut Window, &mut App) + 'static,
    ) -> ColorPicker {
        ColorPicker {
            place: Place::Panel,
            ..self.color_picker(id, crate::locale().color.label, current, palette, change)
        }
    }
}

impl ColorPicker {
    setters! {
        /// Show it as unavailable and ignore input.
        value disabled: bool;
        /// Name the row that clears the color, such as 自动 or 无填充.
        maybe reset: SharedString;
    }

    /// Always keep a color.
    pub fn required(mut self) -> Self {
        self.reset = None;
        self
    }

    /// The colors used last, newest first.
    pub fn recent(mut self, colors: impl IntoIterator<Item = u32>) -> Self {
        self.recent = colors.into_iter().collect();
        self
    }

    /// Offer the colors of the palette only.
    pub fn palette_only(mut self) -> Self {
        self.extras.more = false;
        self
    }

    /// Let the editor change the opacity.
    pub fn alpha(mut self) -> Self {
        self.extras.alpha = true;
        self
    }

    /// Whether to pick colors from the screen, where the system can.
    pub fn eyedropper(mut self, offered: bool) -> Self {
        self.extras.eyedropper = offered;
        self
    }

    /// Where the editor starts without a current color.
    pub fn start(mut self, rgb: u32) -> Self {
        self.extras.start = rgb;
        self
    }

    /// Open the palette from `trigger`, such as the arrow of a split button.
    pub fn trigger(mut self, trigger: Button) -> Self {
        self.trigger = Some(trigger);
        self
    }

    fn face(&self) -> Button {
        let ui = self.ui;
        let colors = ui.colors;
        let choice = colors.choice;
        let (face, edge) = match self.disabled {
            true => (choice.disabled_surface, choice.disabled_edge),
            false => (choice.page, colors.outline),
        };
        let label = match &self.place {
            Place::Field(value) => crate::locale().said(&self.label, value),
            _ => match self.current {
                Some(color) => crate::locale().said(&self.label, &color.code()),
                None => self.label.to_string(),
            },
        };
        let paint = [face.into(), face.into(), face.into(), colors.text.into()];
        let radius = px(if self.current.is_some() { 3. } else { 4. });
        let inside = ui.height() - px(8.);
        Button::painted(
            (self.id.clone(), "trigger").into(),
            label.into(),
            paint,
            sample(colors, self.current, radius)
                .size(inside)
                .when(self.disabled, |s| s.opacity(0.45)),
        )
        .size(ui.height())
        .border_1()
        .border_color(edge)
    }
}

/// What is open.
struct Open {
    shown: bool,
    editor: Option<Entity<ColorEditor>>,
    /// Keeps the palette open under the editor.
    nested: Option<DeferredPopover>,
    /// Where the palette shows.
    palette: Bounds<Pixels>,
    more: FocusHandle,
}

impl Open {
    fn leave_editor(state: &Entity<Self>, window: &mut Window, cx: &mut App) {
        let editor = state.update(cx, |state, cx| {
            state.nested = None;
            cx.notify();
            state.editor.take()
        });
        if let Some(editor) = editor {
            editor.update(cx, |editor, cx| editor.finish(window, cx));
        }
    }

    fn show(state: &Entity<Self>, shown: bool, window: &mut Window, cx: &mut App) {
        Self::leave_editor(state, window, cx);
        state.update(cx, |state, _| state.shown = shown);
    }
}

impl RenderOnce for ColorPicker {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state((self.id.clone(), "open"), cx, |_, cx| Open {
            shown: false,
            editor: None,
            nested: None,
            palette: Bounds::default(),
            more: cx.focus_handle(),
        });
        let trigger = match self.trigger.take() {
            Some(trigger) => trigger,
            None => self.face(),
        }
        .disabled(self.disabled);
        let ui = self.ui;
        let embedded = matches!(self.place, Place::Panel);
        let open = embedded || (state.read(cx).shown && !self.disabled);
        let panel = open.then(|| self.content(embedded, &state, window, cx));
        if embedded {
            return div().children(panel).into_any_element();
        }
        let popover = |anchor: Anchor| {
            let changed = state.clone();
            base::Popover::new((self.id.clone(), "popup"))
                .anchor(anchor)
                .offset(px(GAP))
                .trigger(trigger.quiet(open))
                .open(open)
                .on_open_change(move |&next, window, cx| Open::show(&changed, next, window, cx))
                .when_some(panel, |s, panel| s.content(move |_, _, _| panel))
        };
        let value = match self.place {
            Place::Button | Place::Panel => return popover(Anchor::TopLeft).into_any_element(),
            Place::Field(value) => value,
        };
        let ink = match self.disabled {
            true => ui.colors.choice.disabled_text,
            false => ui.colors.text,
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .w_full()
            .text_size(px(12.))
            .text_color(ink)
            .child(div().flex_none().child(self.label))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .min_w_0()
                    .child(div().min_w_0().truncate().child(value))
                    .child(popover(Anchor::TopRight)),
            )
            .into_any_element()
    }
}

impl ColorPicker {
    /// The palette, with the editor beside it or in its place.
    fn content(
        &mut self,
        embedded: bool,
        state: &Entity<Open>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (ui, extras, current) = (self.ui, self.extras, self.current);
        let report: Handler<ColorEdit> = {
            let (state, change) = (state.clone(), self.change.clone());
            Rc::new(move |edit, window, cx| {
                if edit.closes {
                    Open::show(&state, false, window, cx);
                }
                change(edit, window, cx);
            })
        };
        let editor = state.read(cx).editor.clone();
        if let Some(editor) = &editor {
            let header = embedded.then(|| Header {
                back: leave(state),
                apply: report.clone(),
            });
            editor.update(cx, |editor, cx| {
                let host = Host {
                    ui,
                    extras,
                    current,
                    change: report.clone(),
                    header,
                };
                editor.follow(host, window, cx);
            });
        }
        if embedded && let Some(editor) = editor {
            return editor.into_any_element();
        }
        let choose: Choose =
            Rc::new(move |color, window, cx| report(&ColorEdit::choice(color), window, cx));
        let palette = Palette {
            ui,
            rows: std::mem::take(&mut self.palette),
            recent: std::mem::take(&mut self.recent),
            reset: self.reset.clone(),
            current,
            choose,
            more: extras.more.then(|| More {
                focus: state.read(cx).more.clone(),
                open: editor.is_some(),
                run: enter(state, ui, extras, current, embedded),
            }),
        };
        if embedded {
            return palette.draw().into_any_element();
        }
        let width = palette.width() + PAD * 2.;
        let placed = state.clone();
        let panel = ui
            .overlay()
            .id("color-panel")
            .test_support()
            .relative()
            .w(px(width))
            .px(px(PAD))
            .py(px(12.))
            .child(palette.draw())
            .child(measure(move |bounds, cx| {
                placed.update(cx, |state, _| state.palette = bounds);
            }));
        let beside = editor.map(|editor| beside(state, ui, editor, cx));
        let escaped = state.clone();
        div()
            .on_action(move |_: &Cancel, window, cx| {
                if escaped.read(cx).editor.is_none() {
                    return cx.propagate();
                }
                leave(&escaped)(window, cx);
            })
            .child(appear(panel, "color-enter", cx))
            .children(beside)
            .into_any_element()
    }
}

/// Opens the editor, or closes the one that is open.
fn enter(
    state: &Entity<Open>,
    ui: Controls,
    extras: Extras,
    current: Option<ColorValue>,
    embedded: bool,
) -> Run {
    let state = state.clone();
    Rc::new(move |window, cx| {
        if state.read(cx).editor.is_some() {
            return Open::leave_editor(&state, window, cx);
        }
        let editor = cx.new(|cx| ColorEditor::new(ui, extras, current, window, cx));
        state.update(cx, |state, cx| {
            state.editor = Some(editor.clone());
            state.nested = (!embedded).then(|| GlobalState::register_deferred_popover(cx));
            cx.notify();
        });
        let area = editor.read(cx).area();
        window.defer(cx, move |window, cx| area.focus(window, cx));
    })
}

/// Goes back from the editor to the palette.
fn leave(state: &Entity<Open>) -> Run {
    let state = state.clone();
    Rc::new(move |window, cx| {
        Open::leave_editor(&state, window, cx);
        let more = state.read(cx).more.clone();
        more.focus(window, cx);
    })
}

/// The editor on the right of the palette, or the left where there is no room.
fn beside(
    state: &Entity<Open>,
    ui: Controls,
    editor: Entity<ColorEditor>,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let palette = state.read(cx).palette;
    let (state, shown) = (state.clone(), editor.clone());
    let panel = ui
        .overlay()
        .id("color-editor-panel")
        .test_support()
        .w(px(editor::WIDTH + PAD * 2.))
        .px(px(PAD))
        .py(px(12.))
        .child(editor)
        .on_mouse_down_out(move |event: &MouseDownEvent, window, cx| {
            // A press on the list of formats belongs to the editor, and one on
            // the palette to the palette.
            let inside =
                shown.read(cx).is_listing() || state.read(cx).palette.contains(&event.position);
            if !inside {
                Open::leave_editor(&state, window, cx);
            }
        });
    deferred(
        Positioner::side(palette)
            .placement(Placement::Right)
            .align(base::Align::Start)
            .offset(px(2.))
            .margin(px(8.))
            .occlude()
            .child(appear(panel, "color-editor-enter", cx)),
    )
    .with_priority(POPUP_PRIORITY + 1)
}
