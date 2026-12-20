use crate::{ControlSize, Controls};
use gpui_kit::{App, Axis, SharedString, Window, div, prelude::*, px};

/// Names and values of one record. An empty value reads as a dash.
#[derive(IntoElement)]
pub struct Descriptions {
    ui: Controls,
    items: Vec<(SharedString, SharedString)>,
    columns: u16,
    divided: bool,
    stacked: bool,
}

impl Controls {
    /// Pairs of a name and its value.
    pub fn descriptions(
        self,
        items: impl IntoIterator<Item = (impl Into<SharedString>, impl Into<SharedString>)>,
    ) -> Descriptions {
        Descriptions {
            ui: self,
            items: items
                .into_iter()
                .map(|(name, value)| (name.into(), value.into()))
                .collect(),
            columns: 1,
            divided: false,
            stacked: false,
        }
    }

    /// A line between two groups. Add a word to name the group that follows.
    pub fn separator(self, axis: Axis, label: Option<SharedString>) -> impl IntoElement + Styled {
        let colors = self.colors;
        let line = || div().bg(colors.line);
        match axis {
            Axis::Vertical => line().w(px(1.)).h_full(),
            Axis::Horizontal => div()
                .flex()
                .items_center()
                .gap(px(12.))
                .w_full()
                .child(line().flex_1().h(px(1.)))
                .when_some(label, |s, label| {
                    s.child(self.note(label)).child(line().flex_1().h(px(1.)))
                }),
        }
    }
}

impl Descriptions {
    setters! {
        /// How many pairs stand side by side.
        value columns: u16;
        /// Draw a line between the rows.
        flag divided;
        /// Put each name above its value.
        flag stacked;
    }
}

impl RenderOnce for Descriptions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let columns = self.columns.max(1);
        let dense = self.ui.size <= ControlSize::Sm;
        let gap = px(if dense { 6. } else { 12. });
        let count = self.items.len();
        div()
            .grid()
            .grid_cols(columns)
            .w_full()
            .gap_x(px(24.))
            .when(!self.divided, |s| {
                s.gap_y(if dense { gap } else { px(16.) })
            })
            .text_size(px(if dense { 13. } else { 14. }))
            .line_height(px(if dense { 21. } else { 22. }))
            .children(
                self.items
                    .into_iter()
                    .enumerate()
                    .map(|(at, (name, value))| {
                        let last_row = at + usize::from(columns) >= count;
                        div()
                            .flex()
                            .min_w_0()
                            .gap(px(16.))
                            .when(self.stacked, |s| s.flex_col().gap(px(6.)))
                            .when(self.divided, |s| {
                                s.py(gap)
                                    .when(!last_row, |s| s.border_b_1().border_color(colors.rule()))
                            })
                            .child(
                                div()
                                    .flex_none()
                                    .when(!self.stacked, |s| {
                                        s.w(px(if dense { 80. } else { 112. }))
                                    })
                                    .text_color(colors.menu_ink())
                                    .child(name),
                            )
                            .child(div().min_w_0().child(if value.is_empty() {
                                "—".into()
                            } else {
                                value
                            }))
                    }),
            )
    }
}
