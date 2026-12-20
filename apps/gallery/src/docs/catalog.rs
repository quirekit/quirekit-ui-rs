//! The navigation, search results and reference text share this catalog.
mod api;
mod interaction;

use crate::words::t;
pub use api::Parameter;

use super::kit::{self, Sheet};
use gpui_kit::App;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Demo {
    Button,
    ToolButton,
    ToggleButton,
    Input,
    Field,
    Checkbox,
    Switch,
    RadioGroup,
    Segmented,
    Select,
    Tabs,
    Tooltip,
    Popover,
    Menu,
    Dialog,
    Stepper,
    IconChoices,
    Swatches,
    Icon,
    FileIcon,
    Spinner,
    Logo,
    /// A page that describes itself in one place.
    Kit(&'static Sheet),
}

/// A component in the directory.
pub struct Entry {
    pub demo: Demo,
    pub name: &'static str,
    pub label: &'static str,
    pub summary: &'static str,
    pub tip: &'static str,
    pub code: &'static str,
}

impl Entry {
    /// Prepend the same density setting used by the running example.
    pub fn setup(&self, narrow: bool) -> &'static str {
        use Demo::*;
        match self.demo {
            ToolButton | Tooltip | Icon | FileIcon | Spinner | Logo => "",
            ToggleButton | Stepper | IconChoices | Swatches => {
                if narrow {
                    "let tools = ToolStyle::touch(Colors::current(cx));"
                } else {
                    "let tools = ToolStyle::from(Colors::current(cx));"
                }
            }
            _ => {
                if narrow {
                    "let ui = Controls::touch(Colors::current(cx));"
                } else {
                    "let ui = Controls::desktop(Colors::current(cx));"
                }
            }
        }
    }

    pub fn matches(&self, query: &str) -> bool {
        self.name.to_ascii_lowercase().contains(query)
            || self.label.contains(query)
            || t(self.label).to_ascii_lowercase().contains(query)
    }
}

/// A title and the entries below it.
pub type Group = (&'static str, &'static [&'static [Entry]]);

const GROUPS: &[Group] = &[
    ("操作", &[ACTIONS]),
    (
        "表单与选择",
        &[FIELDS, kit::VALUES, kit::PICKERS, kit::FORMS],
    ),
    ("浮层", &[OVERLAYS, kit::OVERLAYS, kit::SHEETS]),
    ("展示", &[kit::DISPLAY, kit::FILES]),
    ("反馈", &[kit::FEEDBACK]),
    ("数据与导航", &[kit::DATA]),
    ("批注与修订", &[kit::COMMENTS]),
    ("编辑器工具", &[TOOLS, kit::EDITOR]),
    ("图标与品牌", &[MARKS]),
];

const ACTIONS: &[Entry] = &[
    Entry {
        demo: Demo::Button,
        name: "Button",
        label: "按钮",
        summary: "触发一次操作。用主按钮突出最重要的动作。",
        tip: "点击按钮试试不同的操作。聚焦后也可以按空格或回车。",
        code: r#"ui.button("save", "保存", ButtonKind::Primary)
    .on_click(cx.listener(|this, _, _, cx| {
        this.saved = true;
        cx.notify();
    }))"#,
    },
    Entry {
        demo: Demo::ToolButton,
        name: "ToolButton",
        label: "图标按钮",
        summary: "在工具栏内用图标表示常用操作，悬停时显示操作名称。",
        tip: "点击加号与减号调整缩放比例，点击复位图标回到 100%。",
        code: r#"tool_button("zoom-in", "放大", IconName::Plus)
    .disabled(self.zoom >= 150)
    .on_click(cx.listener(|this, _, _, cx| {
        this.zoom += 10;
        cx.notify();
    }))"#,
    },
    Entry {
        demo: Demo::ToggleButton,
        name: "ToggleButton",
        label: "切换按钮",
        summary: "用按下状态显示格式是否生效，可同时启用多项。",
        tip: "分别切换加粗、下划线和删除线，观察下方的文字变化。",
        code: r#"toggle_button("bold", "加粗", IconName::Bold, self.bold, tools)
    .on_click(cx.listener(|this, _, _, cx| {
        this.bold = !this.bold;
        cx.notify();
    }))"#,
    },
];

const FIELDS: &[Entry] = &[
    Entry {
        demo: Demo::Input,
        name: "Input",
        label: "输入框",
        summary: "输入一行文字。可以清空内容，也可以限制编辑。",
        tip: "点击输入框或按 Tab 聚焦。右侧的清空按钮只在内容可编辑且非空时出现。",
        code: r#"ui.input("title", "文档标题", &self.title)
    .clearable(true)"#,
    },
    Entry {
        demo: Demo::Field,
        name: "Field",
        label: "表单字段",
        summary: "给输入框配上可点击的标签，以及提示或校验信息。",
        tip: "清空标题查看错误提示。重新输入有效标题后，原来的提示会恢复。",
        code: r#"let message = if self.title.read(cx).value().trim().is_empty() {
    Feedback::Error("请输入文档标题".into())
} else {
    Feedback::Hint("显示在正文上方".into())
};
ui.input("title", "文档标题", &self.title).field(message)"#,
    },
    Entry {
        demo: Demo::Checkbox,
        name: "Checkbox",
        label: "复选框",
        summary: "选择零个或多个项目，全选框可以显示部分选中的状态。",
        tip: "取消全部选项，查看组标题上的提示。勾选共享条款，观察下方说明如何变化。",
        code: r#"ui.checkbox("agree", "同意共享条款", state)
    .invalid(!self.agreed)
    .when(!self.agreed, |s| s.description("请先同意共享条款。"))
    .on_change(cx.listener(|this, checked, _, cx| {
        this.agreed = *checked;
        cx.notify();
    }))"#,
    },
    Entry {
        demo: Demo::Switch,
        name: "Switch",
        label: "开关",
        summary: "切换一项立即生效的设置，整行文字和开关都可以点击。",
        tip: "关闭自动保存会禁用第二个开关。重新开启后，原来的选择会保留。",
        code: r#"ui.switch("autosave", "自动保存", self.autosave,
    cx.listener(|this, on, _, cx| {
        this.autosave = *on;
        cx.notify();
    }),
)"#,
    },
    Entry {
        demo: Demo::RadioGroup,
        name: "RadioGroup",
        label: "单选组",
        summary: "在一组互斥的选项中选择一项，适合表单设置。",
        tip: "用方向键改变行距。禁用项会被跳过，整组只占一个 Tab 停靠点。",
        code: r#"ui.radio_group("spacing", "行距", [
    Choice::new("tight", 0, "紧凑"),
    Choice::new("normal", 1, "标准"),
    Choice::new("loose", 2, "宽松"),
], &self.spacing, cx.listener(|this, value, _, cx| {
    this.spacing = *value;
    cx.notify();
}))"#,
    },
    Entry {
        demo: Demo::Segmented,
        name: "Segmented",
        label: "分段控件",
        summary: "切换少量并列选项，选中块标明当前模式。",
        tip: "切换文字的对齐方式。重复选择当前项会保留选中状态。",
        code: r#"ui.segmented("align", "对齐", [
    Choice::new("left", 0, "左对齐"),
    Choice::new("center", 1, "居中"),
    Choice::new("right", 2, "右对齐"),
], &self.align, cx.listener(|this, value, _, cx| {
    this.align = *value;
    cx.notify();
}))"#,
    },
    Entry {
        demo: Demo::Select,
        name: "Select",
        label: "下拉选择",
        summary: "从较长的列表中选择一项，收起时只占一行。",
        tip: "展开后用方向键移动，按回车确认。列表打开时停在当前选项。",
        code: r#"ui.select("font", "字体", [
    Choice::new("song", "Songti SC", "宋体"),
    Choice::new("hei", "PingFang SC", "苹方"),
    Choice::new("kai", "Kaiti SC", "楷体"),
], &self.font, cx.listener(|this, value, _, cx| {
    this.font = *value;
    cx.notify();
}))"#,
    },
    Entry {
        demo: Demo::Tabs,
        name: "Tabs",
        label: "标签页",
        summary: "在同一位置切换几块并列的内容。",
        tip: "点击标签切换内容。用方向键移动焦点，再按回车打开。",
        code: r#"ui.tabs("panel", "文档信息", [
    Choice::new("outline", Panel::Outline, "大纲"),
    Choice::new("comments", Panel::Comments, "批注"),
    Choice::new("history", Panel::History, "历史版本"),
], &self.panel, cx.listener(|this, value, _, cx| {
    this.panel = *value;
    cx.notify();
}))"#,
    },
];

const OVERLAYS: &[Entry] = &[
    Entry {
        demo: Demo::Tooltip,
        name: "Tooltip",
        label: "文字提示",
        summary: "指针停留时说明图标的含义，并附上快捷键。",
        tip: "把指针停在图标上约半秒。移开、按下或滚动后提示消失。",
        code: r#"tool_button("bold", "加粗", IconName::Bold)
    .tooltip(Tooltip::new("加粗").shortcut("⌘B"))
    .on_click(toggle_bold)"#,
    },
    Entry {
        demo: Demo::Popover,
        name: "Popover",
        label: "弹出面板",
        summary: "在按钮旁展开一小组设置，不离开当前页面。",
        tip: "打开面板调整页面。点击外部或按 Esc 关闭，焦点回到按钮。",
        code: r#"ui.popover("page", ui.button("page-button", "页面设置", ButtonKind::Neutral))
    .title("页面设置")
    .description("修改会立即应用到当前文档。")
    .child(orientation)
    .child(page_number)"#,
    },
    Entry {
        demo: Demo::Menu,
        name: "Menu",
        label: "菜单",
        summary: "从一个按钮展开一组命令，支持快捷键说明、勾选和子菜单。",
        tip: "聚焦按钮后按回车打开，用上下键移动，再按回车执行。",
        code: r#"ui.menu("document", trigger, [
    MenuItem::new("创建副本").icon(IconName::Copy).shortcut("⌘D")
        .on_select(duplicate),
    MenuItem::new("粘贴").icon(IconName::ClipboardPaste).disabled(true),
    MenuItem::separator(),
    MenuItem::new("移到回收站").icon(IconName::Trash).danger()
        .on_select(remove),
])"#,
    },
    Entry {
        demo: Demo::Dialog,
        name: "Dialog",
        label: "对话框",
        summary: "暂停页面操作，先完成一个需要确认或填写的任务。",
        tip: "打开后直接输入新名称，按回车保存。按 Esc 放弃修改。",
        code: r#"ui.dialog("rename", "重命名文档", self.renaming, close)
    .initial_focus(&self.name.focus_handle(cx))
    .child(ui.input("name", "文档名称", &self.name))
    .action(ui.button("cancel", "取消", ButtonKind::Neutral).on_click(cancel))
    .action(ui.button("save", "保存", ButtonKind::Primary).on_click(save))"#,
    },
];

const TOOLS: &[Entry] = &[
    Entry {
        demo: Demo::Stepper,
        name: "Stepper",
        label: "步进器",
        summary: "按固定步长调整整数，适合字号等有明确上下限的数值。",
        tip: "调整字号试试。到达 12 或 32 时，对应方向的按钮会禁用。",
        code: r#"stepper("size", self.points, 12..=32, "pt", tools,
    cx.listener(|this, value, _, cx| {
        this.points = *value;
        cx.notify();
    }),
)"#,
    },
    Entry {
        demo: Demo::IconChoices,
        name: "IconChoices",
        label: "图标单选",
        summary: "用一组图标表示互斥的格式选项，适合紧凑工具栏。",
        tip: "选择一个图标改变标题对齐，再次点击同一图标不会取消选择。",
        code: r#"icon_choices("alignment", &ALIGNMENTS, self.align, tools,
    cx.listener(|this, align, _, cx| {
        this.align = *align;
        cx.notify();
    }),
)"#,
    },
    Entry {
        demo: Demo::Swatches,
        name: "Swatches",
        label: "色板",
        summary: "从一组命名颜色里挑选墨色。选中环标明当前颜色。",
        tip: "选择一种颜色，再切换明暗主题。纸面和文字的墨色保持不变。",
        code: r#"swatches("ink", &INKS, self.ink, tools,
    cx.listener(|this, color, _, cx| {
        this.ink = *color;
        cx.notify();
    }),
)"#,
    },
];

const MARKS: &[Entry] = &[
    Entry {
        demo: Demo::Icon,
        name: "Icon",
        label: "图标",
        summary: "与网页组件共用同一套图标，包含段落、表格、批注等编辑器专用图形。",
        tip: "按分组浏览，或搜索中英文名称。点击图标复制对应的 Rust 名称。",
        code: r#"Icon::new(IconName::LineSpacing)
    .with_size(px(16.))

// 工具按钮和菜单项直接接收名称。
tool_button("spacing", "行距", IconName::LineSpacing)"#,
    },
    Entry {
        demo: Demo::FileIcon,
        name: "FileIcon",
        label: "文件图标",
        summary: "用颜色和缩写区分文件类型，可以直接按文件名识别。",
        tip: "把扩展名改成 pdf、xlsx 或 ofd 试试，图标会立即变化。",
        code: r#"FileIcon::named("苏州两日行程.docx")
    .width(px(32.))"#,
    },
    Entry {
        demo: Demo::Spinner,
        name: "Spinner",
        label: "加载",
        summary: "表示操作正在进行，适合没有明确进度的短暂等待。",
        tip: "点击按钮切换状态。系统要求减少动态效果时，圆环保持静止。",
        code: r#"Spinner::new("正在刷新预览", Colors::current(cx))
    .show_label()"#,
    },
    Entry {
        demo: Demo::Logo,
        name: "Logo",
        label: "标志",
        summary: "QuireKit 标志，分为单独的图形和蓝底应用图标。",
        tip: "切换尺寸和明暗主题，查看线条在不同大小下的清晰度。",
        code: r#"Logo::mark().size(px(40.))

// 蓝底白标，用于应用图标。
Logo::tile().size(px(40.))"#,
    },
];

/// The groups of this library and then those of an extension.
pub(super) fn groups(cx: &App) -> impl Iterator<Item = &'static Group> + use<> {
    let more = super::extension(cx).map_or(&[][..], |it| it.groups);
    GROUPS.iter().chain(more)
}

pub(super) fn entries(cx: &App) -> impl Iterator<Item = &'static Entry> + use<> {
    groups(cx).flat_map(|(_, parts)| parts.iter().copied().flatten())
}

impl Entry {
    pub fn basic_title(&self) -> &'static str {
        use Demo::*;
        match self.demo {
            Button => "操作层级",
            ToolButton => "缩放工具",
            ToggleButton => "组合文字格式",
            Input => "编辑、只读与禁用",
            Field => "标题校验",
            Checkbox => "全选与组校验",
            Switch => "关联设置",
            RadioGroup => "选择行距",
            Segmented => "适应标签宽度",
            Select => "选择正文字体",
            Tabs => "切换侧栏内容",
            Tooltip => "图标与快捷键",
            Popover => "页面设置",
            Menu => "文档操作",
            Dialog => "重命名文档",
            Stepper => "调整字号",
            IconChoices => "标题对齐",
            Swatches => "文字颜色",
            Icon => "浏览图标",
            FileIcon => "按文件名识别",
            Spinner => "刷新预览",
            Logo => "标志尺寸",
            Kit(sheet) => sheet.name,
        }
    }
}
