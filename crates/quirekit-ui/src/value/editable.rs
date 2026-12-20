use crate::handler::Handler;
use crate::{Controls, IconName, InputLook, tool_button};
use gpui_kit::{
    App, Context, ElementId, Entity, Role, SharedString, Subscription, TestSupportExt, Window,
    base::SelectableText,
    component::{
        Icon, Sizable,
        input::{InputEvent, InputState},
    },
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

/// What an editable text looks like until it is edited.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EditableVariant {
    /// Ordinary text followed by a button with a pen. Only the button edits.
    #[default]
    Plain,
    /// One surface that answers the pointer. A press anywhere edits.
    Block,
}

/// Text that becomes an input where it stands. Enter, or a press elsewhere, keeps
/// what was typed; Escape brings back the text from before.
#[derive(IntoElement)]
pub struct Editable {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    state: Entity<InputState>,
    editing: bool,
    variant: EditableVariant,
    placeholder: SharedString,
    disabled: bool,
    read_only: bool,
    change: Handler<bool>,
}

impl Controls {
    /// The callback asks to start or to end editing. The state then holds the text.
    pub fn editable(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<InputState>,
        editing: bool,
        change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Editable {
        Editable {
            ui: self,
            id: id.into(),
            label: label.into(),
            state: state.clone(),
            editing,
            variant: EditableVariant::default(),
            placeholder: crate::locale().value.not_set.into(),
            disabled: false,
            read_only: false,
            change: Rc::new(change),
        }
    }
}

impl Editable {
    setters! {
        /// How the text looks until it is edited.
        value variant: EditableVariant;
        /// Show it as unavailable and ignore input.
        value disabled: bool;
        /// Show the text only.
        value read_only: bool;
    }

    /// Shown while there is no text.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }
}

/// One round of editing.
struct Draft {
    before: Option<SharedString>,
    change: Handler<bool>,
    _watch: Subscription,
}

impl Draft {
    fn new(
        state: &Entity<InputState>,
        change: Handler<bool>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let watch = cx.subscribe_in(state, window, |draft, input, event, window, cx| {
            let ends = match event {
                InputEvent::PressEnter { .. } => !input.read(cx).is_composing(),
                InputEvent::Blur => true,
                _ => false,
            };
            if ends {
                draft.keep(window, cx);
            }
        });
        Self {
            before: None,
            change,
            _watch: watch,
        }
    }

    /// End the round with the text as it is.
    fn keep(&mut self, window: &mut Window, cx: &mut App) {
        if self.before.take().is_some() {
            let change = self.change.clone();
            window.defer(cx, move |window, cx| change(&false, window, cx));
        }
    }
}

impl RenderOnce for Editable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        let (state, change) = (self.state, self.change);
        let plain = self.variant == EditableVariant::Plain;
        let still = self.disabled || self.read_only;
        let draft = window.use_keyed_state((self.id.clone(), "draft"), cx, |window, cx| {
            Draft::new(&state, change.clone(), window, cx)
        });
        draft.update(cx, |draft, _| draft.change = change.clone());
        let editing = self.editing && !still;
        let value = state.read(cx).value();
        if editing && draft.read(cx).before.is_none() {
            let (draft, state) = (draft.clone(), state.clone());
            draft.update(cx, |draft, _| draft.before = Some(value.clone()));
            window.defer(cx, move |window, cx| {
                state.update(cx, |input, cx| {
                    input.focus(window, cx);
                    input.select_all(window, cx);
                });
            });
        }
        if editing {
            let outwards = ui.inset() + px(1.);
            let field = state.clone();
            let away = draft.clone();
            return div()
                .w_full()
                .min_w_0()
                .on_mouse_down_out(move |_, window, cx| {
                    away.update(cx, |draft, cx| draft.keep(window, cx));
                })
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key != "escape" {
                        return;
                    }
                    cx.stop_propagation();
                    if let Some(before) = draft.update(cx, |draft, _| draft.before.take()) {
                        state.update(cx, |input, cx| input.set_value(before, window, cx));
                    }
                    change(&false, window, cx);
                })
                .child(
                    // The frame of plain text lies outside of it, so the first letter stays.
                    div().when(plain, |s| s.ml(-outwards).mr(-outwards)).child(
                        ui.input(self.id, self.label, &field)
                            .look(InputLook::Outline),
                    ),
                )
                .into_any_element();
        }
        let empty = value.is_empty();
        let text = if empty {
            self.placeholder
        } else {
            value.clone()
        };
        let ink = if self.disabled {
            colors.choice.disabled_text
        } else if empty {
            colors.muted
        } else {
            colors.text
        };
        let row = div()
            .id(self.id)
            .test_support()
            .flex()
            .items_center()
            .w_full()
            .min_w_0()
            .h(ui.height())
            .text_size(ui.font_size())
            .text_color(ink);
        let name: SharedString = (crate::locale().value.edit)(&self.label).into();
        if plain {
            let side = px(if ui.touch { 44. } else { 24. });
            return row
                .role(Role::Group)
                .aria_label(crate::locale().said(&self.label, &text))
                .when(self.disabled, |s| s.cursor_not_allowed())
                .child(
                    div()
                        .id("text")
                        .test_support()
                        .min_w_0()
                        .truncate()
                        .when(!self.disabled, |s| s.cursor_text())
                        .map(|s| {
                            if empty || self.disabled {
                                s.child(text)
                            } else {
                                s.child(SelectableText::new("value", text))
                            }
                        }),
                )
                .when(!self.read_only, |s| {
                    s.child(
                        tool_button("edit", name, IconName::Edit)
                            .size(side)
                            .ml(px(4.))
                            .disabled(self.disabled)
                            .on_click(move |_, window, cx| change(&true, window, cx)),
                    )
                })
                .into_any_element();
        }
        row.group("editable")
            .role(if still { Role::Group } else { Role::Button })
            .aria_label(match still {
                true => crate::locale().said(&self.label, &text),
                false => crate::locale().said(
                    &crate::locale().said(&self.label, &text),
                    crate::locale().value.click_to_edit,
                ),
            })
            .gap(px(6.))
            .px(ui.inset() + px(1.))
            .rounded(ui.radius())
            .when(self.disabled, |s| s.cursor_not_allowed())
            .when(!still, |s| {
                s.tab_index(0)
                    .cursor_text()
                    .hover(|s| s.bg(colors.subtle))
                    .focus_visible(|s| s.shadow(colors.inner_ring()))
                    .on_click(move |_, window, cx| change(&true, window, cx))
            })
            .child(div().min_w_0().truncate().child(text))
            .when(!still, |s| {
                s.child(
                    div()
                        .flex_none()
                        .text_color(colors.aside())
                        .opacity(0.)
                        .group_hover("editable", |s| s.opacity(1.))
                        .child(Icon::new(IconName::Edit).with_size(px(16.))),
                )
            })
            .into_any_element()
    }
}
