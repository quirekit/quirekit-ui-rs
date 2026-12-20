use crate::{Choice, Controls, IconName};
use gpui_kit::{
    App, Axis, Bounds, ElementId, Pixels, SharedString, Window,
    base::{self, motion::transition},
    canvas,
    component::{Icon, Sizable},
    fill, point,
    prelude::*,
    px, size,
};
use std::{cell::Cell, rc::Rc};

type Change = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Switch between views of one page. The panel below belongs to the host.
#[derive(IntoElement)]
pub struct Tabs {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    tabs: Vec<TabItem>,
    change: Change,
    axis: Axis,
    keeps_focus: bool,
}

struct TabItem {
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    selected: bool,
    disabled: bool,
}

impl Controls {
    /// Arrow keys move focus and Enter or Space opens the focused tab.
    pub fn tabs<T: PartialEq + 'static>(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        choices: impl IntoIterator<Item = Choice<T>>,
        current: &T,
        change: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> Tabs {
        let (tabs, values): (Vec<_>, Vec<_>) = choices
            .into_iter()
            .map(|choice| {
                let tab = TabItem {
                    id: choice.id,
                    label: choice.label,
                    icon: choice.icon,
                    selected: &choice.value == current,
                    disabled: choice.disabled,
                };
                (tab, choice.value)
            })
            .unzip();
        Tabs {
            ui: self,
            id: id.into(),
            label: label.into(),
            tabs,
            change: Rc::new(move |index, window, cx| change(&values[index], window, cx)),
            axis: Axis::Horizontal,
            keeps_focus: false,
        }
    }
}

impl Tabs {
    /// Stack the tabs beside their panel. The indicator moves to the trailing edge.
    pub fn vertical(mut self) -> Self {
        self.axis = Axis::Vertical;
        self
    }

    /// Leave the keyboard where it is when a tab is pressed, as the tabs of a
    /// toolbar do for the document they work on.
    #[doc(hidden)]
    pub fn keeps_focus(mut self) -> Self {
        self.keeps_focus = true;
        self
    }
}

impl RenderOnce for Tabs {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        let vertical = self.axis == Axis::Vertical;
        let count = self.tabs.len();
        let chosen = Rc::new(Cell::new(None::<Bounds<Pixels>>));
        let target = chosen.clone();
        let tabs = self.tabs.into_iter().enumerate().map(|(index, tab)| {
            let change = self.change.clone();
            let selected = tab.selected;
            let chosen = chosen.clone();
            base::Tab::new(tab.id)
                .selected(selected)
                .disabled(tab.disabled)
                .when(self.keeps_focus, |s| {
                    s.capture_any_mouse_down(|_, window, _| window.prevent_default())
                })
                .accessibility_label(tab.label.clone())
                .set_position(index + 1, count)
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .h(ui.height())
                .when(vertical, |s| s.justify_start())
                .when(ui.touch && !vertical, |s| {
                    s.min_w(ui.height()).justify_center()
                })
                .px(px(12.))
                .rounded(ui.radius())
                .text_size(ui.font_size())
                .font_weight(crate::MEDIUM)
                .whitespace_nowrap()
                .text_color(if tab.disabled {
                    colors.choice.disabled_text
                } else if selected {
                    colors.accent
                } else {
                    colors.menu_ink()
                })
                .when(tab.disabled, |s| s.cursor_not_allowed())
                .when(!tab.disabled, |s| {
                    s.cursor_pointer()
                        .hover(move |s| {
                            s.bg(colors.subtle).text_color(if selected {
                                colors.accent
                            } else {
                                colors.text
                            })
                        })
                        .focus_visible(|s| s.shadow(colors.inner_ring()))
                        .on_click(move |_, window, cx| {
                            if !selected {
                                change(index, window, cx);
                            }
                        })
                })
                .gap(px(6.))
                .children(
                    tab.icon
                        .map(|icon| Icon::new(icon).with_size(px(16.)).flex_none()),
                )
                .child(tab.label)
                .when(selected, |s| {
                    s.child(
                        canvas(
                            move |bounds, _, _| chosen.set(Some(bounds)),
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    )
                })
        });
        let channel = self.id.clone();
        // Tabs report their bounds first, so the line is placed within the same frame.
        let indicator = canvas(
            move |list, window, cx| {
                let tab = target.get()?;
                let (start, length) = if vertical {
                    (tab.top() - list.top(), tab.size.height)
                } else {
                    (tab.left() - list.left(), tab.size.width)
                };
                let motion = || crate::motion::transition(crate::motion::CONTROL);
                let start = transition((channel.clone(), "start"), start, motion(), window, cx);
                let length = transition((channel, "length"), length, motion(), window, cx);
                Some(if vertical {
                    Bounds::new(
                        point(list.right() - px(2.), list.top() + start + px(6.)),
                        size(px(2.), length - px(12.)),
                    )
                } else {
                    Bounds::new(
                        point(list.left() + start, list.bottom() - px(2.)),
                        size(length, px(2.)),
                    )
                })
            },
            move |_, line, window, _| {
                if let Some(line) = line {
                    window.paint_quad(fill(line, colors.primary).corner_radii(px(1.)));
                }
            },
        )
        .absolute()
        .inset_0();
        base::Tabs::new(self.id)
            .axis(self.axis)
            .tab_stop(true)
            .aria_label(self.label)
            .relative()
            .flex()
            .flex_none()
            .gap(px(4.))
            .when(vertical, |s| s.flex_col().items_stretch().min_w(px(120.)))
            .when(!vertical, |s| s.items_end().max_w_full())
            .children(tabs)
            .child(indicator)
    }
}
