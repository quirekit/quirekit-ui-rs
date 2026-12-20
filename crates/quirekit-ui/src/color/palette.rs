//! The panel of quick colors.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, Div, ElementId, FocusHandle, Role, SharedString, TestSupportExt, Window,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};

use super::{
    ColorValue,
    swatch::{chip, sample},
};
use crate::{Controls, IconName, Swatch, handler::Run};

/// Side of one color and the space around it.
const CELL: f32 = 20.;
const GAP: f32 = 6.;
/// How far a row of actions reaches past the colors on each side.
const REACH: f32 = 6.;

/// Takes a color, or `None` to clear it.
pub(super) type Choose = Rc<dyn Fn(Option<ColorValue>, &mut Window, &mut App)>;

pub(super) struct Palette {
    pub ui: Controls,
    pub rows: Vec<Vec<Swatch>>,
    pub recent: Vec<u32>,
    /// The name of the row that clears the color, if there is one.
    pub reset: Option<SharedString>,
    pub current: Option<ColorValue>,
    pub choose: Choose,
    /// The row that opens the editor, if any color will do.
    pub more: Option<More>,
}

pub(super) struct More {
    pub focus: FocusHandle,
    pub open: bool,
    pub run: Run,
}

impl Palette {
    /// The room the widest row of colors needs.
    pub(crate) fn width(&self) -> f32 {
        let columns = self.rows.iter().map(Vec::len).max().unwrap_or(0).max(1);
        columns as f32 * (CELL + GAP) - GAP
    }

    fn cell(&self, id: usize, name: SharedString, color: u32) -> impl IntoElement + use<> {
        let colors = self.ui.colors;
        let value = ColorValue::from(color);
        let selected = self.current == Some(value);
        let choose = self.choose.clone();
        div()
            .id(id)
            .test_support()
            .role(Role::Button)
            .aria_label(name)
            .aria_toggled(selected.into())
            .flex_none()
            .size(px(CELL))
            .rounded(px(4.))
            .cursor_pointer()
            .tab_index(0)
            .hover(|s| s.opacity(0.8))
            .focus_visible(|s| s.p(px(1.5)))
            .on_click(move |_, window, cx| choose(Some(value), window, cx))
            .child(chip(colors, color, selected).size_full())
    }

    fn row(
        &self,
        id: impl Into<ElementId>,
        colors: impl IntoIterator<Item = (SharedString, u32)>,
    ) -> AnyElement {
        let cells = colors
            .into_iter()
            .enumerate()
            .map(|(index, (name, color))| self.cell(index, name, color))
            .collect::<Vec<_>>();
        div()
            .id(id)
            .flex()
            .gap(px(GAP))
            .children(cells)
            .into_any_element()
    }

    fn section(&self, title: &'static str, rows: Vec<AnyElement>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .py(px(2.))
            .child(
                div()
                    .text_size(px(12.))
                    .line_height(px(20.))
                    .font_weight(crate::MEDIUM)
                    .text_color(self.ui.colors.tool().ink)
                    .child(title),
            )
            .children(rows)
    }

    fn action(
        &self,
        id: &'static str,
        label: SharedString,
    ) -> impl StatefulInteractiveElement + ParentElement + Styled + IntoElement + use<> {
        let hover = self.ui.colors.overlay_hover;
        div()
            .id(id)
            .test_support()
            .role(Role::Button)
            .aria_label(label)
            .flex()
            .items_center()
            .gap(px(GAP))
            .min_h(px(32.))
            .mx(px(-REACH))
            .px(px(REACH))
            .rounded(px(4.))
            .cursor_pointer()
            .tab_index(0)
            .hover(move |s| s.bg(hover))
            .focus_visible(move |s| s.bg(hover))
    }

    pub(crate) fn draw(self) -> Div {
        let colors = self.ui.colors;
        let current = div()
            .flex()
            .items_center()
            .gap(px(GAP))
            .min_h(px(28.))
            .child(sample(colors, self.current, px(4.)).size(px(CELL)))
            .child(crate::locale().color.current);
        let recent = (!self.recent.is_empty()).then(|| {
            let cells = self.recent.iter().map(|&color| {
                let name = ColorValue::from(color).code();
                (name.into(), color)
            });
            let row = self.row("recent", cells);
            self.section(crate::locale().color.recent, vec![row])
        });
        let rows = self.rows.iter().enumerate().map(|(index, row)| {
            let cells = row.iter().map(|swatch| (swatch.name.into(), swatch.rgb));
            self.row(("colors", index), cells)
        });
        let presets = self.section(crate::locale().color.presets, rows.collect());
        let reset = self.reset.clone().map(|label| {
            let choose = self.choose.clone();
            let none = self.current.is_none();
            self.action("reset", label.clone())
                .aria_toggled(none.into())
                .when(none, |s| s.bg(colors.tool().selected))
                .on_click(move |_, window, cx| choose(None, window, cx))
                .child(sample(colors, None, px(4.)).size(px(CELL)))
                .child(label)
        });
        let more = self.more.as_ref().map(|more| {
            let run = more.run.clone();
            self.action("more", crate::locale().color.more.into())
                .track_focus(&more.focus)
                .aria_expanded(more.open)
                .justify_between()
                .when(more.open, |s| s.bg(colors.overlay_hover))
                .on_click(move |_, window, cx| run(window, cx))
                .child(crate::locale().color.more)
                .child(Icon::new(IconName::ChevronRight).with_size(px(16.)))
        });
        let actions = (reset.is_some() || more.is_some()).then(|| {
            div()
                .flex()
                .flex_col()
                .gap(px(GAP))
                .pt(px(8.))
                .children(reset)
                .children(more)
        });
        div()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .w(px(self.width()))
            .text_size(px(13.))
            .line_height(px(21.))
            .text_color(colors.text)
            .child(current)
            .children(recent)
            .child(presets)
            .children(actions)
    }
}
