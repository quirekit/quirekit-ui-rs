use super::Controls;
use crate::IconName;
use gpui_kit::{
    App, Axis, ElementId, FontWeight, SharedString, StyleRefinement, Window,
    base::{Radio, RadioGroup},
    component::{Icon, Sizable},
    div,
    prelude::*,
    px, transparent_black,
};
use std::rc::Rc;

/// A stable element id keeps keyboard focus independent of position and translated text.
pub struct Choice<T> {
    pub(crate) id: ElementId,
    pub(crate) value: T,
    pub(crate) label: SharedString,
    pub(crate) description: Option<SharedString>,
    pub(crate) icon: Option<IconName>,
    pub(crate) font: Option<SharedString>,
    pub(crate) disabled: bool,
}

impl<T> Choice<T> {
    /// A choice that stands for `value`.
    pub fn new(id: impl Into<ElementId>, value: T, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value,
            label: label.into(),
            description: None,
            icon: None,
            font: None,
            disabled: false,
        }
    }

    /// Show it as unavailable and ignore input.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Show a symbol before the label in segments, tabs and lists.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Show the label of a list row in this font family. The description
    /// keeps the font of the interface.
    pub fn font(mut self, family: impl Into<SharedString>) -> Self {
        self.font = Some(family.into());
        self
    }

    /// Explain a radio option or a list row below its label, or beside it in a
    /// combobox.
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }
}

/// Corners of a segmented track and its selected face.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SegmentShape {
    /// The corners of other controls.
    #[default]
    Rounded,
    /// Fully round ends.
    Pill,
}

type Change = Rc<dyn Fn(usize, &mut Window, &mut App)>;

struct Row {
    id: ElementId,
    label: SharedString,
    description: Option<SharedString>,
    icon: Option<IconName>,
    selected: bool,
    disabled: bool,
}

/// One required value, drawn as radio marks or as segments of a shared track.
#[derive(IntoElement)]
pub struct ChoiceGroup {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    rows: Vec<Row>,
    change: Change,
    segmented: bool,
    axis: Axis,
    shape: SegmentShape,
    fit: bool,
    icons_only: bool,
    read_only: bool,
    invalid: bool,
    style: StyleRefinement,
}

impl Controls {
    /// One required selection. Direction keys move past disabled items.
    pub fn radio_group<T: PartialEq + 'static>(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        choices: impl IntoIterator<Item = Choice<T>>,
        current: &T,
        change: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> ChoiceGroup {
        self.group(id.into(), label.into(), choices, current, false, change)
    }

    /// Equal segments fit the widest label. Use `.w_full()` for a full-width group.
    pub fn segmented<T: PartialEq + 'static>(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        choices: impl IntoIterator<Item = Choice<T>>,
        current: &T,
        change: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> ChoiceGroup {
        self.group(id.into(), label.into(), choices, current, true, change)
    }

    fn group<T: PartialEq + 'static>(
        self,
        id: ElementId,
        label: SharedString,
        choices: impl IntoIterator<Item = Choice<T>>,
        current: &T,
        segmented: bool,
        change: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> ChoiceGroup {
        let (rows, values): (Vec<_>, Vec<_>) = choices
            .into_iter()
            .map(|choice| {
                let row = Row {
                    id: choice.id,
                    label: choice.label,
                    description: choice.description,
                    icon: choice.icon,
                    selected: &choice.value == current,
                    disabled: choice.disabled,
                };
                (row, choice.value)
            })
            .unzip();
        ChoiceGroup {
            ui: self,
            id,
            label,
            rows,
            change: Rc::new(move |at, window, cx| change(&values[at], window, cx)),
            segmented,
            axis: Axis::Horizontal,
            shape: SegmentShape::default(),
            fit: false,
            icons_only: false,
            read_only: false,
            invalid: false,
            style: StyleRefinement::default(),
        }
    }
}

impl ChoiceGroup {
    /// Stack the options. Up and down arrows then move the selection.
    pub fn vertical(mut self) -> Self {
        self.axis = Axis::Vertical;
        self
    }

    /// Corners of the segmented track. Radio marks are always round.
    pub fn shape(mut self, shape: SegmentShape) -> Self {
        self.shape = shape;
        self
    }

    /// Let each segment follow its own label instead of the widest one.
    pub fn fit(mut self) -> Self {
        self.fit = true;
        self
    }

    /// Paint only the icons of a segmented group. Labels remain accessible.
    pub fn icons_only(mut self) -> Self {
        self.icons_only = true;
        self
    }

    /// Keep the value visible and focusable without accepting a change.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Mark a required radio group that has no value yet.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

impl Styled for ChoiceGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ChoiceGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        let segmented = self.segmented;
        let vertical = self.axis == Axis::Vertical;
        let count = self.rows.len();
        let (track_radius, face_radius) = match self.shape {
            SegmentShape::Rounded => (px(6.), px(4.)),
            SegmentShape::Pill => (px(999.), px(999.)),
        };
        let mut group = RadioGroup::new(self.id)
            .axis(self.axis)
            .aria_label(self.label)
            .items_center()
            .when(!segmented && !vertical, |s| {
                s.flex().w_full().flex_wrap().gap_x(px(12.))
            })
            .when(!segmented && vertical, |s| {
                s.flex().flex_col().w_full().items_start().gap(px(12.))
            })
            .when(segmented, |s| {
                // Intrinsic grid sizing gives every segment the widest label's width.
                // Opt out of the column parent's default cross-axis stretch.
                s.map(|s| match (self.fit, vertical) {
                    (_, true) => s.flex().flex_col().items_stretch(),
                    (true, false) => s.flex(),
                    (false, false) => s.grid().grid_cols(count.max(1) as u16),
                })
                .self_start()
                .max_w_full()
                .px(px(2.))
                .when(!ui.touch || vertical, |s| {
                    s.py(px(2.)).bg(colors.track).rounded(track_radius)
                })
                .when(ui.touch && !vertical, |s| {
                    // Keep the touch target 44 high while painting a 36 high track.
                    s.relative().child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .top(px(4.))
                            .bottom(px(4.))
                            .rounded(track_radius + px(1.))
                            .bg(colors.track),
                    )
                })
            });
        // GPUI registers the radio peers during layout, including disabled and selected state.
        for (at, item) in self.rows.into_iter().enumerate() {
            let change = self.change.clone();
            let (selected, disabled) = (item.selected, item.disabled);
            let still = disabled || self.read_only;
            let name = match &item.description {
                Some(text) => crate::locale().said(&item.label, text).into(),
                None => item.label.clone(),
            };
            let radio = Radio::new(item.id)
                .accessibility_label(name)
                .set_position(at + 1, count)
                .checked(selected)
                .disabled(disabled)
                .when(!self.read_only, |s| {
                    s.on_change(move |_, _, window, cx| change(at, window, cx))
                })
                .flex()
                .items_center()
                .text_size(ui.font_size())
                .text_color(if disabled {
                    colors.choice.disabled_text
                } else if segmented && !selected {
                    colors.menu_ink()
                } else {
                    colors.text
                })
                .rounded(face_radius)
                .when(disabled, |s| s.cursor_not_allowed())
                .when(!still, |s| s.cursor_pointer());
            let icon = item
                .icon
                .map(|icon| Icon::new(icon).with_size(px(16.)).flex_none());
            let radio = if segmented {
                let content = div()
                    .flex()
                    .min_w_0()
                    .items_center()
                    .justify_center()
                    .gap(px(5.))
                    .children(icon)
                    .when(!self.icons_only, |s| {
                        s.child(div().min_w_0().truncate().child(item.label))
                    });
                let radio = radio
                    .justify_center()
                    .line_height(px(18.))
                    .border_1()
                    .border_color(transparent_black())
                    .focus_visible(move |s| match self.icons_only {
                        true => s.border_color(colors.accent),
                        false => s.underline(),
                    });
                if ui.touch {
                    radio.h(ui.height()).min_w(ui.height()).child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w_full()
                            .px(px(10.))
                            .h(px(32.))
                            .rounded(face_radius + px(1.))
                            .when(selected, |s| {
                                s.bg(colors.selection_face).shadow(colors.raised())
                            })
                            .when(!selected && !still, |s| {
                                s.hover(move |s| s.bg(colors.segment_hover))
                            })
                            .child(content),
                    )
                } else {
                    let face = ui.height() - px(4.);
                    radio
                        .min_w(face)
                        .px(if self.icons_only {
                            px(3.)
                        } else {
                            ui.size.padding()
                        })
                        .h(face)
                        .when(selected, |s| {
                            s.bg(colors.selection_face).shadow(colors.raised())
                        })
                        .when(!selected && !still, |s| {
                            s.hover(move |s| s.bg(colors.segment_hover))
                        })
                        .child(content)
                }
            } else {
                let palette = colors.choice;
                let side = px(16.);
                let text = div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .min_w_0()
                            .line_height(px(22.))
                            .children(icon)
                            .child(div().min_w_0().truncate().child(item.label)),
                    )
                    .when_some(item.description, |s, text| {
                        s.child(
                            div()
                                .text_size(px(12.))
                                .line_height(px(20.))
                                .font_weight(FontWeight::NORMAL)
                                .text_color(if disabled {
                                    palette.disabled_text
                                } else {
                                    colors.aside()
                                })
                                .child(text),
                        )
                    });
                let pad = (ui.height() - px(22.)) / 2.;
                radio
                    .group("choice")
                    .items_start()
                    .gap(px(8.))
                    .py(pad)
                    // Room for the focus ring, taken from the gap around the control.
                    .mx(px(-4.))
                    .px(px(4.))
                    .rounded(px(4.))
                    .font_weight(crate::MEDIUM)
                    .min_h(ui.height())
                    .when(ui.touch, |s| s.min_w(ui.height()))
                    .when(disabled, |s| s.text_color(palette.disabled_text))
                    .when(self.invalid && !disabled, |s| s.text_color(palette.danger))
                    .when(!disabled, |s| {
                        s.focus_visible(|s| s.shadow(colors.inner_ring()))
                    })
                    .child(
                        div()
                            .flex_none()
                            .mt((px(22.) - side) / 2.)
                            .child(ui.radio_mark(side, selected, still)),
                    )
                    .child(text)
            };
            group = group.child(radio);
        }
        group.style().refine(&self.style);
        group
    }
}
