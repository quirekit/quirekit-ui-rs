use super::Controls;
use crate::{IconName, Tone, mix, steady};
use gpui_kit::{
    App, Div, ElementId, Entity, Rgba, SharedString, TestSupportExt as _, Window,
    component::{
        Icon, Sizable,
        input::{InlineTokenContext, Input, InputState, Textarea, TextareaState},
    },
    div,
    prelude::*,
    px, transparent_black,
};

/// One message at a time keeps a validation error in the same slot as the hint.
pub enum Feedback {
    /// Nothing to say.
    None,
    /// Help for filling it in.
    Hint(SharedString),
    /// Why the value cannot be used.
    Error(SharedString),
}

/// The surface of an input. A field in a panel uses its own recessed face.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputLook {
    /// A line around the page color.
    #[default]
    Outline,
    /// A filled surface without an edge.
    Soft,
    /// No surface until focus, for editing text in place.
    Plain,
}

/// One line and several lines use different GPUI state types.
enum Source {
    Line(Entity<InputState>),
    Area(Entity<TextareaState>, f32),
}

/// An input bound to a persistent GPUI input entity owned by the host.
#[derive(IntoElement)]
pub struct TextInput {
    controls: Controls,
    id: ElementId,
    label: SharedString,
    state: Source,
    clearable: bool,
    disabled: bool,
    read_only: bool,
    field: Option<Feedback>,
    look: InputLook,
    icon: Option<IconName>,
    prefix: Option<SharedString>,
    suffix: Option<SharedString>,
    password: bool,
    invalid: bool,
    required: bool,
    limit: Option<usize>,
    grow: Option<u16>,
}

impl Controls {
    /// A name or a reference inside a text being written, moved over and
    /// removed as one piece.
    #[doc(hidden)]
    pub fn token_chip(self, token: &InlineTokenContext) -> Div {
        let colors = self.colors;
        let face = match colors.dark {
            true => mix(colors.surface, colors.accent, 0.16),
            false => colors.selected,
        };
        div()
            .px(px(4.))
            .rounded(px(4.))
            .bg(if token.is_selected() {
                mix(face, colors.primary, 0.2)
            } else {
                face
            })
            .text_color(colors.tone(Tone::Primary).text)
            .child(token.token().label().clone())
    }

    /// The label names the input even when a visible field label is unnecessary.
    pub fn input(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<InputState>,
    ) -> TextInput {
        self.text_field(id.into(), label.into(), Source::Line(state.clone()))
    }

    /// Several lines of text. Longer text scrolls inside the given number of visible rows.
    pub fn textarea(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<TextareaState>,
        rows: u16,
    ) -> TextInput {
        let source = Source::Area(state.clone(), f32::from(rows.max(1)));
        self.text_field(id.into(), label.into(), source)
    }

    fn text_field(self, id: ElementId, label: SharedString, state: Source) -> TextInput {
        TextInput {
            controls: self,
            id,
            label,
            state,
            clearable: false,
            disabled: false,
            read_only: false,
            field: None,
            look: InputLook::default(),
            icon: None,
            prefix: None,
            suffix: None,
            password: false,
            invalid: false,
            required: false,
            limit: None,
            grow: None,
        }
    }
}

impl TextInput {
    /// Let a text area be taller with its text, up to this many rows.
    pub fn grow(mut self, rows: u16) -> Self {
        self.grow = Some(rows);
        self
    }

    /// Show a button that empties it.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Show it as unavailable and ignore input.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Let the text be selected but not changed.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// The surface it is drawn with.
    pub fn look(mut self, look: InputLook) -> Self {
        self.look = look;
        self
    }

    /// A decorative symbol inside the leading edge.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Fixed text before the value, such as a protocol or a currency.
    pub fn prefix(mut self, text: impl Into<SharedString>) -> Self {
        self.prefix = Some(text.into());
        self
    }

    /// Fixed text after the value, such as a unit.
    pub fn suffix(mut self, text: impl Into<SharedString>) -> Self {
        self.suffix = Some(text.into());
        self
    }

    /// Add a button that reveals the value. Create the state with `masked(true)`.
    pub fn password(mut self) -> Self {
        self.password = true;
        self
    }

    /// Mark the edge without a message, for an input whose error is shown elsewhere.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Mark the field label. The host still validates the value.
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Count characters below the input. The host decides whether to accept longer text.
    pub fn limit(mut self, characters: usize) -> Self {
        self.limit = Some(characters);
        self
    }

    /// Add a focusable label relationship and optional hint or error to the input.
    pub fn field(mut self, feedback: Feedback) -> Self {
        self.field = Some(feedback);
        self
    }
}

impl RenderOnce for TextInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let controls = self.controls;
        let colors = controls.colors;
        let error = colors.error;
        let choice = colors.choice;
        let used = match &self.state {
            Source::Line(state) => state.read(cx).value().chars().count(),
            Source::Area(state, _) => state.read(cx).value().chars().count(),
        };
        let over = self.limit.is_some_and(|limit| used > limit);
        let invalid = self.invalid || over || matches!(&self.field, Some(Feedback::Error(_)));
        let label = self.label;
        let mut name = label.clone();
        if let Some(Feedback::Hint(message) | Feedback::Error(message)) = &self.field {
            name = crate::locale().said(&label, message).into();
        }
        let clear = Rgba::from(transparent_black());
        let (surface, border) = match self.look {
            InputLook::Plain => (clear, clear),
            InputLook::Soft => (colors.subtle, colors.subtle),
            InputLook::Outline => (colors.choice.page, colors.outline),
        };
        let ink = if self.disabled {
            choice.disabled_input()
        } else {
            colors.aside()
        };
        let aside = |text: SharedString| div().flex_none().text_color(ink).child(text);
        let has_lead = self.icon.is_some() || self.prefix.is_some();
        let lead = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(6.))
            .text_color(ink)
            .children(self.icon.map(|icon| Icon::new(icon).with_size(px(16.))))
            .children(self.prefix.map(aside));
        // Both kinds share one surface, edge, text size and pointer.
        let (disabled, touch) = (self.disabled, controls.touch);
        let (surface, edge) = match self.look {
            InputLook::Outline | InputLook::Soft if disabled => {
                (choice.disabled_surface, choice.disabled_edge)
            }
            _ if invalid => (surface, colors.tone(Tone::Danger).edge),
            _ => (surface, border),
        };
        let still = disabled || self.read_only;
        let tail = match &self.state {
            Source::Line(state) if self.suffix.is_some() || self.clearable || self.password => {
                let now = state.read(cx);
                let (filled, masked) = (!now.value().is_empty(), now.presentation().is_masked());
                let (empty, shown) = (state.clone(), state.clone());
                let clear =
                    (filled && !still).then_some(move |window: &mut Window, cx: &mut App| {
                        empty.update(cx, |input, cx| {
                            input.clean(window, cx);
                            input.focus(window, cx);
                        });
                    });
                let (says, eye) = match masked {
                    true => (crate::locale().form.show_password, IconName::Eye),
                    false => (crate::locale().form.hide_password, IconName::EyeOff),
                };
                let reveal = controls.inset_button("reveal", says, eye, 16., move |window, cx| {
                    shown.update(cx, |input, cx| input.toggle_masked(window, cx));
                });
                Some(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(px(4.))
                        .when(self.clearable, |s| {
                            s.child(
                                controls
                                    .clear_button((crate::locale().common.clear)(&label), clear),
                            )
                        })
                        .when(self.password && !disabled, |s| s.child(reveal))
                        .children(self.suffix.clone().map(aside)),
                )
            }
            _ => None,
        };
        let input = match &self.state {
            Source::Line(state) => dress(Input::new(state), controls, disabled, surface, edge)
                .id(self.id.clone())
                .aria_label(name)
                .readonly(self.read_only)
                .disabled(disabled)
                .map(|s| Styled::h(s, controls.height()))
                .when(has_lead, |s| s.prefix(lead))
                .when_some(tail, |s, tail| s.suffix(tail))
                .focus_bordered(!invalid)
                .into_any_element(),
            Source::Area(state, rows) => {
                let line = if touch { 24. } else { 21. };
                let area = dress(Textarea::new(state), controls, disabled, surface, edge)
                    // The text keeps its own distance to the sides.
                    .px_0()
                    .when(!touch, |s| s.py(px(4.)))
                    .aria_label(name)
                    .token(move |token, _, _| controls.token_chip(token))
                    .readonly(self.read_only)
                    .disabled(disabled)
                    .when(self.grow.is_none(), |s| s.h(px(rows * line + 14.)));
                if let Some(most) = self.grow {
                    let id = state.entity_id();
                    let set = window.use_keyed_state((self.id.clone(), "grow"), cx, |_, _| None);
                    if *set.read(cx) != Some(id) {
                        set.update(cx, |set, _| *set = Some(id));
                        state.update(cx, |state, cx| {
                            state.set_auto_grow(*rows as usize, most.into(), cx);
                        });
                    }
                }
                div()
                    .id(self.id.clone())
                    .test_support()
                    .w_full()
                    .child(area)
                    .into_any_element()
            }
        };
        let count = self.limit.map(|limit| {
            steady(format!("{used} / {limit}"), [format!("{limit} / {limit}")])
                .ml_auto()
                .text_right()
                .text_size(px(12.))
                .line_height(px(20.))
                .text_color(if over { error } else { colors.aside() })
        });
        let Some(feedback) = self.field else {
            return match count {
                Some(count) => div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(input)
                    .child(count)
                    .into_any_element(),
                None => input.into_any_element(),
            };
        };
        let state = self.state;
        let label = div()
            .id((self.id, "field-label"))
            .font_weight(crate::MEDIUM)
            .text_size(controls.font_size())
            .line_height(px(21.))
            .text_color(if self.disabled {
                choice.disabled_text
            } else {
                colors.menu_ink()
            })
            .when(self.disabled, |v| v.cursor_not_allowed())
            .when(!self.disabled, |v| {
                v.cursor_pointer()
                    .on_click(move |_, window, cx| match &state {
                        Source::Line(state) => {
                            state.update(cx, |input, cx| input.focus(window, cx));
                        }
                        Source::Area(state, _) => {
                            state.update(cx, |input, cx| input.focus(window, cx));
                        }
                    })
            })
            .flex()
            .gap(px(3.))
            .child(label)
            .when(self.required, |s| {
                s.child(div().text_color(error).child("*"))
            });
        let row = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(label)
            .child(input);
        let message = match feedback {
            Feedback::None => None,
            Feedback::Hint(message) => Some((message, colors.aside())),
            Feedback::Error(message) => Some((message, error)),
        };
        if message.is_none() && count.is_none() {
            return row.into_any_element();
        }
        let message = message.map(|(text, color)| {
            div()
                .min_w_0()
                .text_size(px(12.))
                .line_height(px(20.))
                .text_color(color)
                .child(text)
        });
        row.child(div().flex().gap(px(12.)).children(message).children(count))
            .into_any_element()
    }
}

fn dress<E: Styled + Sizable + FluentBuilder>(
    input: E,
    controls: Controls,
    disabled: bool,
    surface: Rgba,
    edge: Rgba,
) -> E {
    input
        .map(|s| {
            if controls.touch {
                s.large()
            } else {
                // Touch keeps GPUI's own text metrics for caret placement and selection handles.
                s.small().text_size(controls.font_size())
            }
        })
        .map(|s| {
            if disabled {
                s.cursor_not_allowed()
                    .text_color(controls.colors.choice.disabled_input())
            } else {
                s.cursor_text()
            }
        })
        .px(controls.inset())
        .rounded(controls.radius())
        .bg(surface)
        .border_color(edge)
}
