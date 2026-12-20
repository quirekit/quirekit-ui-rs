//! Choosing one of several looks in a panel of its own, with a chance to
//! compare before it counts.
use crate::{
    ButtonKind, Choice, Controls,
    handler::Pick,
    task::{Draft, TaskPanel},
};
use gpui_kit::{AnyElement, App, ElementId, SharedString, Window, div, prelude::*, px};
use std::rc::Rc;

/// The widest panel on a desktop, and the space around its content.
const WIDTH: f32 = 640.;
const PAD: f32 = 16.;
/// The narrowest preset.
const ITEM: f32 = 144.;

/// A button that opens presets: a popover on a desktop, a drawer from the
/// bottom for a finger. The choice counts with 完成.
#[derive(IntoElement)]
pub struct PresetPicker {
    ui: Controls,
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    items: Vec<(Choice<usize>, AnyElement)>,
    /// The place of the value the host has, none if no preset has it.
    current: Option<usize>,
    submit: Pick,
    immediate: bool,
    busy: bool,
    error: Option<SharedString>,
    columns: u16,
}

impl Controls {
    /// Each choice comes with the drawing that stands for it. `submit` gets
    /// the one chosen.
    pub fn preset_picker<T: PartialEq + 'static>(
        self,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        choices: impl IntoIterator<Item = (Choice<T>, AnyElement)>,
        current: &T,
        submit: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> PresetPicker {
        let mut values = Vec::new();
        let items = choices
            .into_iter()
            .enumerate()
            .map(|(at, (choice, drawing))| {
                values.push(choice.value);
                let choice = Choice {
                    id: choice.id,
                    value: at,
                    label: choice.label,
                    description: choice.description,
                    icon: choice.icon,
                    font: choice.font,
                    disabled: choice.disabled,
                };
                (choice, drawing)
            });
        let items = items.collect();
        PresetPicker {
            ui: self,
            id: id.into(),
            title: title.into(),
            description: None,
            items,
            current: values.iter().position(|value| value == current),
            submit: Rc::new(move |at, window, cx| submit(&values[at], window, cx)),
            immediate: false,
            busy: false,
            error: None,
            columns: 4,
        }
    }
}

impl PresetPicker {
    setters! {
        /// Supporting text below the label.
        maybe description: SharedString;
        /// Take a preset as soon as it is pressed, without a button for it.
        flag immediate;
        /// Whether a choice is being applied. The panel waits, then closes.
        value busy: bool;
        /// Say why the last choice did not take. The panel stays open to try again.
        value error: Option<SharedString>;
        /// The most that share a row.
        value columns: u16;
    }
}

impl RenderOnce for PresetPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (ui, busy, current) = (self.ui, self.busy, self.current);
        let submit = self.submit;
        let draft = Draft::new(
            &self.id,
            &current,
            busy,
            self.error.is_some(),
            Rc::new(move |at: &Option<usize>, window, cx| {
                if let Some(at) = *at {
                    submit(at, window, cx);
                }
            }),
            window,
            cx,
        );
        let chosen = *draft.get(cx);
        let summary = current.map(|at| self.items[at].0.label.clone());
        let trigger = ui.button(
            (self.id.clone(), "trigger"),
            summary.unwrap_or_else(|| self.title.clone()),
            ButtonKind::Neutral,
        );
        let view = f32::from(window.viewport_size().width);
        let width = if ui.touch {
            view
        } else {
            WIDTH.min(view - 16.)
        };
        let fit = ((width - 2. * PAD + 8.) / (ITEM + 8.)).floor().max(1.) as u16;
        let (immediate, gallery) = (self.immediate, draft.clone());
        let presets = ui
            .preset_gallery(
                (self.id.clone(), "presets"),
                self.title.clone(),
                self.items.into_iter().map(|(choice, drawing)| {
                    let locked = choice.disabled || busy;
                    (choice.disabled(locked), drawing)
                }),
                &chosen.unwrap_or(usize::MAX),
                move |&at, window, cx| {
                    gallery.set(Some(at), cx);
                    if immediate {
                        gallery.send(window, cx);
                    }
                },
            )
            .columns(self.columns.min(fit))
            .framed();
        // The drawings line up with the title, not the space around them.
        let presets = div().mx(px(-6.)).child(presets).into_any_element();
        let status = if busy {
            (crate::locale().common.submitting.into(), false)
        } else if draft.failed(cx) {
            let error = self.error.clone();
            (
                error.unwrap_or_else(|| crate::locale().common.failed.into()),
                true,
            )
        } else if chosen.is_some() {
            (crate::locale().choice.preset.into(), false)
        } else {
            (crate::locale().choice.no_preset.into(), false)
        };
        TaskPanel {
            ui,
            id: self.id,
            title: self.title,
            description: self.description,
            width: WIDTH,
            current,
            draft,
            busy,
            status,
            ready: chosen.is_some(),
            explicit: !immediate,
            on_open: None,
        }
        .show(trigger, vec![presets], cx)
    }
}
