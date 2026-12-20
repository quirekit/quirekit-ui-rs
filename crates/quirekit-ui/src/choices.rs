use crate::{AccentIcon, IconName, color::swatch::chip};
use crate::{ToolStyle, Tooltip, toggle_button};
use gpui_kit::{
    App, ElementId, SharedString, Window,
    component::button::{Button, ButtonVariants},
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

/// A labeled toolbar choice whose value is defined by the consumer.
#[derive(Clone, Copy)]
pub struct IconChoice<T> {
    /// Semantic value sent to the host.
    pub value: T,
    /// Accessible name and tooltip.
    pub label: &'static str,
    /// The icon of the option.
    pub icon: IconName,
}

/// An exclusive choice group. Clicking the selected option keeps it selected.
pub fn icon_choices<T: Copy + PartialEq + 'static>(
    id: impl Into<ElementId>,
    options: &[IconChoice<T>],
    current: T,
    style: impl Into<ToolStyle>,
    on_change: impl Fn(&T, &mut Window, &mut App) + 'static,
) -> impl IntoElement + Styled {
    let style = style.into();
    let change = Rc::new(on_change);
    div()
        .id(id)
        .flex()
        .gap(px(2.))
        .flex_none()
        .children(options.iter().copied().enumerate().map(|(index, item)| {
            let change = change.clone();
            toggle_button(index, item.label, item.icon, item.value == current, style).on_click(
                move |_, w, cx| {
                    if item.value != current {
                        change(&item.value, w, cx);
                    }
                },
            )
        }))
}

/// A toolbar button whose icon shows the color it will apply, such as `IconName::TextColor`. Pair it with a popover of swatches.
pub fn ink_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon: IconName,
    color: u32,
    style: impl Into<ToolStyle>,
) -> crate::Button {
    let style = style.into();
    let symbol = AccentIcon::document(icon, color, style);
    crate::Button::ink(id.into(), label.into(), symbol).size(style.target)
}

/// A named document color, independent of the current UI theme.
#[derive(Clone, Copy)]
pub struct Swatch {
    /// Accessible color name.
    pub name: &'static str,
    /// Opaque sRGB color, encoded as 0xRRGGBB.
    pub rgb: u32,
}

/// Select an ink color. The chosen one has a ring, as in the color panel.
pub fn swatches<I, S, F>(
    id: I,
    palette: &[Swatch],
    current: u32,
    style: S,
    on_change: F,
) -> impl IntoElement + Styled + use<I, S, F>
where
    I: Into<ElementId>,
    S: Into<ToolStyle>,
    F: Fn(&u32, &mut Window, &mut App) + 'static,
{
    let style = style.into();
    let change = Rc::new(on_change);
    div()
        .id(id)
        .flex()
        .flex_none()
        .children(palette.iter().copied().enumerate().map(|(index, swatch)| {
            let change = change.clone();
            let selected = current == swatch.rgb;
            let mut button = Button::new(index);
            button
                .interactivity()
                .tooltip(Tooltip::new(swatch.name).build());
            button
                .ghost()
                .cursor_pointer()
                .tab_stop(true)
                .toggled(selected)
                .accessibility_label(swatch.name)
                .size(style.target)
                .px_0()
                .child(chip(style.colors, swatch.rgb, selected).size(px(20.)))
                .on_click(move |_, w, cx| {
                    if !selected {
                        change(&swatch.rgb, w, cx);
                    }
                })
        }))
}
