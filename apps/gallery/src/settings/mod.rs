//! A draft owns edits until the host applies them. The controls never write the original.
mod fields;
mod panel;
#[cfg(test)]
mod tests;

use crate::words::t;
use crate::{Gallery, TitleStyle};
use gpui_kit::{
    App, Context, Entity, FocusHandle, KeyDownEvent, SharedString, Subscription, Window,
    component::input::{InputEvent, InputState},
    prelude::*,
};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub(super) enum Spacing {
    Tight,
    #[default]
    Normal,
    Loose,
}

impl Spacing {
    pub(super) fn line_height(self) -> f32 {
        match self {
            Self::Tight => 24.,
            Self::Normal => 30.,
            Self::Loose => 36.,
        }
    }
}

pub(super) struct Draft {
    title: Entity<InputState>,
    style: TitleStyle,
    live: bool,
    focus: FocusHandle,
    _change: Subscription,
    _composition: Subscription,
}

impl Draft {
    pub(super) fn key_handler(
        &self,
        cx: &Context<Gallery>,
    ) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static {
        // By the time key-down bubbles the input may already have cleared the marked range.
        // Use its pre-event state to leave the first Escape with the input method.
        let composing = self.title.read(cx).is_composing();
        cx.listener(move |gallery, event: &KeyDownEvent, window, cx| {
            if event.keystroke.key == "escape" && !composing {
                gallery.finish_settings(false, window, cx);
                cx.stop_propagation();
            }
        })
    }

    fn problem(&self, cx: &App) -> Option<&'static str> {
        self.title
            .read(cx)
            .value()
            .trim()
            .is_empty()
            .then_some(t("请输入文档标题"))
    }

    fn can_apply(&self, gallery: &Gallery, cx: &App) -> bool {
        self.problem(cx).is_none()
            && !self.title.read(cx).is_composing()
            && (self.style != gallery.style
                || self.title.read(cx).value() != gallery.title.read(cx).value())
    }
}

impl Gallery {
    pub(super) fn start_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.title.read(cx).value();
        let title = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t("输入标题"))
                .default_value(name)
        });
        let change = cx.subscribe(&title, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });
        // GPUI reports committed text via Change. Repaint at the two composition
        // boundaries as well, without redrawing the paper on every caret movement.
        let mut composing = false;
        let composition = cx.observe(&title, move |_, title, cx| {
            let active = title.read(cx).is_composing();
            if active != composing {
                composing = active;
                cx.notify();
            }
        });
        // Give Escape a target without summoning the software keyboard.
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        self.draft = Some(Draft {
            focus,
            title,
            style: self.style,
            live: true,
            _change: change,
            _composition: composition,
        });
        cx.notify();
    }

    pub(super) fn preview_values(&self, cx: &App) -> (SharedString, TitleStyle) {
        if let Some(draft) = &self.draft
            && draft.live
        {
            (draft.title.read(cx).value(), draft.style)
        } else {
            (self.title.read(cx).value(), self.style)
        }
    }

    fn edit_draft(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Draft)) {
        if let Some(draft) = self.draft.as_mut() {
            change(draft);
            cx.notify();
        }
    }

    fn finish_settings(&mut self, apply: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(draft) = self.draft.as_ref() else {
            return;
        };
        if apply {
            if !draft.can_apply(self, cx) {
                return;
            }
            let title = draft.title.read(cx).value();
            // A style-only change keeps the original input's selection and undo history.
            if title != self.title.read(cx).value() {
                self.title
                    .update(cx, |state, cx| state.set_value(title, window, cx));
            }
            let applied = draft.style;
            self.restyle(cx, |style| *style = applied);
        }
        self.draft = None;
        self.settings_focus.focus(window, cx);
        cx.notify();
    }
}
