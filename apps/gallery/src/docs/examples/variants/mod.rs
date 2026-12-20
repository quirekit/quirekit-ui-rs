mod actions;
mod checks;
mod groups;
mod text;
mod tools;

use super::{Demo, Guide, Layout, Story};
use crate::words::t;
use gpui_kit::{Context, Entity, Window, component::input::InputState, div, prelude::*, px};

/// Values in secondary examples are independent, even for two examples of one control.
pub(super) struct Variations {
    saved: bool,
    busy: bool,
    pages: u16,
    expanded: bool,
    locked: bool,
    locked_bold: bool,
    show_marks: bool,
    keyword: Entity<InputState>,
    file: Entity<InputState>,
    read_only: bool,
    author: Entity<InputState>,
    path: Entity<InputState>,
    hint: bool,
    accept: bool,
    available: bool,
    checks: [Option<quirekit_ui::CheckboxState>; 3],
    sized: [bool; 5],
    auto_archive: bool,
    copy: bool,
    synced: bool,
    archive: bool,
    mode: Option<usize>,
    format: usize,
    period: usize,
    view: usize,
    copies: u16,
    margin: u16,
    direction: bool,
    layout: bool,
    paper: u32,
    highlight: u32,
}

impl Variations {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Guide>) -> Self {
        let mut field = |value: &'static str, hint: &'static str| {
            cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(value)
                    .placeholder(hint)
            })
        };
        Self {
            saved: false,
            busy: false,
            pages: 1,
            expanded: false,
            locked: true,
            locked_bold: true,
            show_marks: false,
            keyword: field("", t("搜索文档标题")),
            file: field(t("苏州游记"), t("输入文档名称")),
            read_only: false,
            author: field("", t("填写作者姓名")),
            path: field(t("游记 / 苏州"), ""),
            hint: true,
            accept: false,
            available: false,
            checks: [None; 3],
            sized: [true; 5],
            auto_archive: true,
            copy: false,
            synced: false,
            archive: true,
            mode: None,
            format: 1,
            period: 0,
            view: 0,
            copies: 1,
            margin: 12,
            direction: false,
            layout: false,
            paper: 0x294359,
            highlight: 0xffedbe,
        }
    }
}

pub(super) fn stack() -> gpui_kit::Div {
    div()
        .w_full()
        .max_w(px(320.))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.))
}

impl Guide {
    pub(super) fn variations(&self, layout: Layout, cx: &Context<Self>) -> Vec<Story> {
        match self.current.demo {
            Demo::Button => self.button_variants(layout, cx).into(),
            Demo::ToolButton => self.tool_variants(layout, cx).into(),
            Demo::ToggleButton => self.toggle_variants(layout, cx).into(),
            Demo::Input => self.input_variants(layout, cx).into(),
            Demo::Field => self.field_variants(layout, cx).into(),
            Demo::Checkbox => self.checkbox_variants(layout, cx),
            Demo::Switch => self.switch_variants(layout, cx).into(),
            Demo::RadioGroup => self.radio_variants(layout, cx).into(),
            Demo::Segmented => self.segment_variants(layout, cx).into(),
            Demo::Stepper => self.stepper_variants(layout, cx).into(),
            Demo::IconChoices => self.icon_variants(layout, cx).into(),
            Demo::Select => self.select_variants(layout, cx).into(),
            Demo::Tabs => self.tab_variants(layout, cx).into(),
            Demo::Tooltip => self.tooltip_variants(layout, cx).into(),
            Demo::Popover => self.popover_variants(layout, cx).into(),
            Demo::Menu => self.menu_variants(layout, cx).into(),
            Demo::Dialog => self.dialog_variants(layout, cx).into(),
            Demo::Swatches => self.color_variants(layout, cx).into(),
            Demo::Icon => self.icon_layers(layout, cx).into(),
            Demo::FileIcon => self.file_variants(layout).into(),
            Demo::Spinner => self.spinner_variants(layout, cx).into(),
            Demo::Logo => self.logo_variants(layout).into(),
            Demo::Kit(_) => Vec::new(),
        }
    }
}
