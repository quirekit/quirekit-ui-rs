use crate::handler::Pick;
use crate::{Choice, Controls, IconName, overlay::step};
use gpui_kit::{
    App, ElementId, Pixels, Role, SharedString, TestSupportExt, Window,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

/// A visible list with one or several selected rows.
#[derive(IntoElement)]
pub struct ListBox {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    rows: Vec<Row>,
    height: Option<f32>,
    change: Pick,
}

pub(crate) struct Row {
    pub id: ElementId,
    pub label: SharedString,
    pub description: Option<SharedString>,
    pub icon: Option<IconName>,
    pub font: Option<SharedString>,
    /// Whether the description is on the line of the label.
    pub beside: bool,
    pub selected: bool,
    pub disabled: bool,
}

impl Controls {
    /// The callback receives the chosen value. The host replaces or toggles its selection.
    pub fn listbox<T: PartialEq + 'static>(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        choices: impl IntoIterator<Item = Choice<T>>,
        selected: &[T],
        change: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> ListBox {
        let (rows, values) = split(choices, selected);
        ListBox {
            ui: self,
            id: id.into(),
            label: label.into(),
            rows,
            height: None,
            change: Rc::new(move |at, window, cx| change(&values[at], window, cx)),
        }
    }

    /// How tall `list_row` makes a row.
    pub(crate) fn row_height(self, row: &Row) -> Pixels {
        let below = row.description.is_some() && !row.beside;
        let lines = if below { 40. } else { 20. };
        self.height().max(px(8. + lines))
    }

    /// One row of a listbox or of a search result.
    pub(crate) fn list_row(
        self,
        row: Row,
        active: bool,
    ) -> impl StatefulInteractiveElement + Styled + IntoElement + use<> {
        let colors = self.colors;
        let ink = if row.disabled {
            colors.choice.disabled_text
        } else {
            colors.text
        };
        let name = match &row.description {
            Some(text) => crate::locale().said(&row.label, text).into(),
            None => row.label.clone(),
        };
        div()
            .id(row.id)
            .test_support()
            .role(Role::ListBoxOption)
            .aria_label(name)
            .aria_selected(row.selected)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .min_h(self.height())
            .px(px(8.))
            .py(px(4.))
            .rounded(px(4.))
            .text_size(self.font_size())
            .line_height(px(20.))
            .text_color(ink)
            .when(row.selected, |s| s.bg(colors.rule()))
            .when(active, |s| s.bg(colors.overlay_hover))
            .when(row.disabled, |s| s.cursor_not_allowed())
            .when(!row.disabled, |s| s.cursor_pointer())
            .children(
                row.icon
                    .map(|icon| Icon::new(icon).with_size(px(16.)).flex_none()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .when(row.beside, |s| s.flex().items_center().gap(px(8.)))
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .when_some(row.font, |s, family| s.font_family(family))
                            .child(row.label),
                    )
                    .children(
                        row.description
                            .map(|text| self.note(text).min_w_0().truncate()),
                    ),
            )
            .child(div().size(px(16.)).flex_none().when(row.selected, |s| {
                s.text_color(colors.aside())
                    .child(Icon::new(IconName::Check).with_size(px(16.)))
            }))
    }
}

pub(crate) fn split<T: PartialEq>(
    choices: impl IntoIterator<Item = Choice<T>>,
    selected: &[T],
) -> (Vec<Row>, Vec<T>) {
    choices
        .into_iter()
        .map(|choice| {
            let row = Row {
                id: choice.id,
                label: choice.label,
                description: choice.description,
                icon: choice.icon,
                font: choice.font,
                beside: false,
                selected: selected.contains(&choice.value),
                disabled: choice.disabled,
            };
            (row, choice.value)
        })
        .unzip()
}

impl ListBox {
    setters! {
        /// Scroll longer lists inside this height.
        some height: f32;
    }
}

impl RenderOnce for ListBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let active = window.use_keyed_state((self.id.clone(), "active"), cx, |_, _| None::<usize>);
        let at = *active.read(cx);
        let enabled: Vec<_> = self.rows.iter().map(|row| !row.disabled).collect();
        let first = self.rows.iter().position(|row| row.selected);
        let change = self.change;
        let rows = self.rows.into_iter().enumerate().map(|(index, row)| {
            let disabled = row.disabled;
            let (active, change) = (active.clone(), change.clone());
            let item = self.ui.list_row(row, at == Some(index));
            if disabled {
                return item;
            }
            item.hover(|s| s.bg(colors.overlay_hover))
                .on_click(move |_, window, cx| {
                    active.update(cx, |active, _| *active = None);
                    change(index, window, cx);
                })
        });
        let keys = change.clone();
        let active = active.clone();
        div()
            .id(self.id)
            .test_support()
            .role(Role::ListBox)
            .aria_label(self.label)
            .tab_index(0)
            .w_full()
            .flex()
            .flex_col()
            .gap(px(4.))
            .p(px(4.))
            .when_some(self.height, |s, height| {
                s.max_h(px(height)).overflow_y_scroll()
            })
            .on_key_down(move |event, window, cx| {
                let from = active.read(cx).or(first);
                let next = match event.keystroke.key.as_str() {
                    "down" => step(&enabled, from, true),
                    "up" => step(&enabled, from, false),
                    "home" => step(&enabled, None, true),
                    "end" => step(&enabled, None, false),
                    "enter" | "space" => {
                        if let Some(at) = from {
                            cx.stop_propagation();
                            keys(at, window, cx);
                        }
                        return;
                    }
                    _ => return,
                };
                cx.stop_propagation();
                active.update(cx, |active, cx| {
                    *active = next;
                    cx.notify();
                });
            })
            .children(rows)
    }
}
