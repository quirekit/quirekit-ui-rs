//! Columns of hours, minutes and seconds.
use std::rc::Rc;

use gpui_kit::{
    App, FocusHandle, IntoElement, KeyDownEvent, Role, ScrollStrategy, TestSupportExt,
    UniformListScrollHandle, Window, div, prelude::*, px, uniform_list,
};

use crate::{Controls, Tone, locale};

const COUNTS: [i8; 3] = [24, 60, 60];
const ROWS: f32 = 7.;

/// Where each column stands and takes the keyboard.
#[derive(Clone)]
pub(super) struct Clock {
    scroll: [UniformListScrollHandle; 3],
    pub focus: [FocusHandle; 3],
}

pub(super) type Choose = Rc<dyn Fn(usize, i8, &mut Window, &mut App)>;

impl Clock {
    pub(crate) fn new(cx: &mut App) -> Self {
        Self {
            scroll: std::array::from_fn(|_| UniformListScrollHandle::new()),
            focus: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
        }
    }

    /// Bring the chosen rows to the middle.
    pub(crate) fn reveal(&self, time: [Option<i8>; 3]) {
        for (scroll, value) in self.scroll.iter().zip(time) {
            let row = usize::try_from(value.unwrap_or(0)).unwrap_or(0);
            scroll.scroll_to_item(row, ScrollStrategy::Center);
        }
    }

    pub(crate) fn draw(
        &self,
        ui: Controls,
        units: usize,
        time: [Option<i8>; 3],
        choose: Choose,
    ) -> impl IntoElement + use<> {
        let columns: Vec<_> = (0..units)
            .map(|unit| self.column(ui, unit, units, time[unit], &choose))
            .collect();
        div().flex().flex_none().gap(px(4.)).children(columns)
    }

    fn column(
        &self,
        ui: Controls,
        unit: usize,
        units: usize,
        value: Option<i8>,
        choose: &Choose,
    ) -> impl IntoElement + use<> {
        let colors = ui.colors;
        let row = if ui.touch { 44. } else { 32. };
        let (pick, typed) = (choose.clone(), choose.clone());
        let clock = self.clone();
        let words = locale().date;
        let name = [words.hour, words.minute, words.second][unit];
        let list = uniform_list("rows", COUNTS[unit] as usize, move |rows, _, _| {
            rows.map(|at| {
                let this = i8::try_from(at).unwrap_or(0);
                let chosen = value == Some(this);
                let pick = pick.clone();
                div()
                    .id(at)
                    .test_support()
                    .role(Role::ListBoxOption)
                    .aria_label(name(at))
                    .aria_selected(chosen)
                    .flex()
                    .items_center()
                    .justify_center()
                    .w_full()
                    .h(px(row))
                    .rounded(px(4.))
                    .cursor_pointer()
                    .map(|s| {
                        if chosen {
                            s.bg(colors.tone(Tone::Neutral).soft_hover)
                        } else {
                            s.hover(move |s| s.bg(colors.overlay_hover))
                        }
                    })
                    .on_click(move |_, window, cx| pick(unit, this, window, cx))
                    .child(format!("{at:02}"))
            })
            .collect()
        })
        .track_scroll(&self.scroll[unit])
        .w_full()
        .h(px(row * ROWS));
        div()
            .id(("unit", unit))
            .test_support()
            .role(Role::ListBox)
            .aria_label(locale().date.units[unit])
            .track_focus(&self.focus[unit])
            .w(px(64.))
            .rounded(px(4.))
            .focus_visible(move |s| s.shadow(colors.inner_ring()))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let count = COUNTS[unit];
                let next = match event.keystroke.key.as_str() {
                    "up" => value.map_or(count - 1, |v| (v + count - 1) % count),
                    "down" => value.map_or(0, |v| (v + 1) % count),
                    "home" => 0,
                    "end" => count - 1,
                    "left" if unit > 0 => {
                        clock.focus[unit - 1].focus(window, cx);
                        return cx.stop_propagation();
                    }
                    "right" if unit + 1 < units => {
                        clock.focus[unit + 1].focus(window, cx);
                        return cx.stop_propagation();
                    }
                    _ => return,
                };
                let row = usize::try_from(next).unwrap_or(0);
                clock.scroll[unit].scroll_to_item(row, ScrollStrategy::Center);
                typed(unit, next, window, cx);
                cx.stop_propagation();
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(row))
                    .text_size(px(12.))
                    .text_color(colors.menu_ink())
                    .child(locale().date.units[unit]),
            )
            .child(list)
    }
}
