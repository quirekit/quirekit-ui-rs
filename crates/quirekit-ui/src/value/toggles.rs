use crate::handler::Pick;
use crate::{Choice, Controls, Tone};
use gpui_kit::{
    App, ElementId, Role, SharedString, TestSupportExt, Window,
    accesskit::Toggled,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

/// Independent on and off states on one track, such as bold together with italic.
#[derive(IntoElement)]
pub struct ToggleGroup {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    items: Vec<(Choice<usize>, bool)>,
    icons_only: bool,
    change: Pick,
}

impl Controls {
    /// The callback receives the value whose state should flip.
    pub fn toggle_group<T: PartialEq + 'static>(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        choices: impl IntoIterator<Item = Choice<T>>,
        pressed: &[T],
        change: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> ToggleGroup {
        let mut values = Vec::new();
        let items = choices
            .into_iter()
            .enumerate()
            .map(|(at, choice)| {
                let on = pressed.contains(&choice.value);
                values.push(choice.value);
                let item = Choice {
                    id: choice.id,
                    value: at,
                    label: choice.label,
                    description: choice.description,
                    icon: choice.icon,
                    font: choice.font,
                    disabled: choice.disabled,
                };
                (item, on)
            })
            .collect();
        ToggleGroup {
            ui: self,
            id: id.into(),
            label: label.into(),
            items,
            icons_only: false,
            change: Rc::new(move |at, window, cx| change(&values[at], window, cx)),
        }
    }
}

impl ToggleGroup {
    setters! {
        /// Paint only the icons. Labels become tooltips and stay accessible.
        flag icons_only;
    }
}

impl RenderOnce for ToggleGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        let tone = colors.tone(Tone::Neutral);
        div()
            .id(self.id)
            .role(Role::Group)
            .aria_label(self.label)
            .flex()
            .flex_initial()
            .min_w_0()
            .max_w_full()
            .self_start()
            .flex_wrap()
            .gap(px(4.))
            .children(self.items.into_iter().map(|(item, on)| {
                let change = self.change.clone();
                let at = item.value;
                div()
                    .id(item.id)
                    .test_support()
                    .role(Role::Button)
                    .aria_label(item.label.clone())
                    .aria_toggled(if on { Toggled::True } else { Toggled::False })
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(4.))
                    .h(ui.height())
                    .min_w(ui.height())
                    .px(if self.icons_only {
                        px(0.)
                    } else {
                        ui.padding()
                    })
                    .rounded(ui.radius())
                    .text_size(ui.font_size())
                    .text_color(if item.disabled {
                        colors.choice.disabled_text
                    } else {
                        tone.text
                    })
                    .when(on, |s| {
                        s.bg(if item.disabled {
                            colors.choice.disabled_surface
                        } else {
                            tone.soft
                        })
                    })
                    .when(item.disabled, |s| s.cursor_not_allowed())
                    .when(!item.disabled, |s| {
                        s.tab_index(0)
                            .cursor_pointer()
                            .hover(|s| s.bg(if on { tone.soft_hover } else { tone.soft }))
                            .active(|s| s.bg(tone.soft_pressed))
                            .focus_visible(|s| s.shadow(colors.inner_ring()))
                            .on_click(move |_, window, cx| change(at, window, cx))
                    })
                    .when(self.icons_only, |s| {
                        s.tooltip(crate::Tooltip::new(item.label.clone()).build())
                    })
                    .children(
                        item.icon
                            .map(|icon| Icon::new(icon).with_size(ui.size.icon()).flex_none()),
                    )
                    .when(!self.icons_only, |s| s.child(item.label))
            }))
    }
}
