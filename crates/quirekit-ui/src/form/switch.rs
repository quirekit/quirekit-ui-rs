use super::Controls;
use crate::ControlSize;
use gpui_kit::{
    App, ElementId, FontWeight, SharedString, TestSupportExt, Window,
    base::{self, motion::transition},
    div,
    prelude::*,
    px, rgb,
};
use std::rc::Rc;

type Change = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// One label and track, backed by a single native activation and focus target.
#[derive(IntoElement)]
pub struct Switch {
    base: base::Switch,
    ui: Controls,
    id: ElementId,
    label: SharedString,
    checked: bool,
    disabled: bool,
    read_only: bool,
    compact: bool,
    description: Option<SharedString>,
    change: Change,
}

impl Controls {
    /// A setting that applies at once.
    pub fn switch(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        checked: bool,
        change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Switch {
        let id = id.into();
        Switch {
            base: base::Switch::new(id.clone()).checked(checked),
            change: Rc::new(move |on, window, cx| change(&on, window, cx)),
            ui: self,
            id,
            label: label.into(),
            checked,
            disabled: false,
            read_only: false,
            compact: false,
            description: None,
        }
    }
}

impl Switch {
    /// Show it as unavailable and ignore input.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Show the current value without accepting a change.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Paint only the track. The label is still read by assistive technology.
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    /// Supporting text below the label.
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }
}

#[cfg(target_os = "macos")]
fn increased_contrast() -> bool {
    objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldIncreaseContrast()
}

#[cfg(not(target_os = "macos"))]
fn increased_contrast() -> bool {
    false
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let palette = ui.colors.choice;
        let disabled = self.disabled;
        let still = disabled || self.read_only;
        let (rest, hover) = palette.switch_track(
            self.checked,
            disabled,
            !self.checked && !disabled && increased_contrast(),
        );
        let diameter = if ui.touch || ui.size >= ControlSize::Lg {
            14.
        } else {
            12.
        };
        // Both endpoints keep a 2px inset. GPUI finishes this transition immediately
        // under reduced motion, and retargets it on rapid toggles.
        let progress = transition(
            (self.id, "position"),
            if self.checked { 1f32 } else { 0. },
            crate::motion::transition(crate::motion::CONTROL),
            window,
            cx,
        );
        let track = div()
            .id("track")
            .test_support()
            .flex_none()
            .flex()
            .items_center()
            .w(px(diameter * 2. + 4.))
            .h(px(diameter + 4.))
            .p(px(2.))
            .rounded_full()
            .bg(rest)
            .when(!still, |s| s.group_hover("switch", move |s| s.bg(hover)))
            .child(
                div()
                    .id("thumb")
                    .test_support()
                    .flex_none()
                    .size(px(diameter))
                    .ml(px(progress * diameter))
                    .bg(rgb(0xffffff))
                    .rounded_full()
                    .when(!disabled, |s| s.shadow(ui.colors.raised())),
            );
        let change = self.change;
        let name = match &self.description {
            Some(text) => crate::locale().said(&self.label, text).into(),
            None => self.label.clone(),
        };
        let text = div()
            .min_w_0()
            .child(self.label)
            .when_some(self.description, |s, text| {
                s.py(px(4.)).child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(20.))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(if disabled {
                            palette.disabled_text
                        } else {
                            ui.colors.aside()
                        })
                        .child(text),
                )
            });
        self.base
            .when(!self.read_only, |s| {
                s.on_change(move |on, _, window, cx| change(on, window, cx))
            })
            .accessibility_label(name)
            .disabled(disabled)
            .group("switch")
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .map(|s| {
                if self.compact {
                    s.flex_none()
                } else {
                    s.w_full()
                }
            })
            .min_h(ui.height())
            // Room for the focus ring, taken from the gap around the control.
            .mx(px(-4.))
            .px(px(4.))
            .text_size(ui.font_size())
            .font_weight(crate::MEDIUM)
            .text_color(if disabled {
                palette.disabled_text
            } else {
                ui.colors.text
            })
            .rounded(ui.radius())
            .when(disabled, |s| s.cursor_not_allowed())
            .when(!disabled, |s| {
                s.when(!still, |s| s.cursor_pointer())
                    .focus_visible(|s| s.shadow(ui.colors.inner_ring()))
            })
            .when(!self.compact, |s| s.child(text))
            .child(track)
    }
}
