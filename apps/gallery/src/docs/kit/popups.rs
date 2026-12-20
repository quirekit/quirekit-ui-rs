//! Surfaces that open over the page.
use super::*;
use std::iter;

pub(super) const ENTRIES: &[Entry] = &[
    page(
        &TOOLTIP,
        "文字提示",
        "指针停留时说明图标的含义，并附上快捷键。",
    )
    .bare(),
    page(
        &POPOVER,
        "弹出面板",
        "在按钮旁展开一小组设置，不离开当前页面。",
    ),
    page(
        &MENU,
        "菜单",
        "从一个按钮展开一组命令，支持快捷键说明、勾选和子菜单。",
    ),
    page(
        &DIALOG,
        "对话框",
        "暂停页面操作，先完成一个需要确认或填写的任务。",
    ),
];

const TRIGGER: Parameter = (
    "trigger",
    "Button",
    "必填",
    "任意按钮。展开时保持按下的底色，禁用时不会展开。",
);
const ANCHOR: Parameter = (
    ".anchor",
    "Anchor",
    "TopLeft",
    "与触发器对齐的一角。工具栏右端适合使用 TopRight。",
);

static TOOLTIP: Sheet = Sheet {
    name: "Tooltip",
    signature: "Tooltip::new(text).shortcut(keys)",
    usage: "用于说明只有图标的按钮。重要信息应直接写在页面上，触控设备没有悬停。",
    pointer: "停留约半秒后在指针旁出现，移开立即消失。提示本身不接收点击。",
    keyboard: &[
        ("Tab", "聚焦按钮。屏幕阅读器读取按钮的名称。"),
        ("对应快捷键", "由宿主绑定，提示只负责显示。"),
    ],
    sizes: "字号 12，圆角 5，最宽 280。颜色与当前主题相反。",
    parameters: &[
        (
            "text",
            "Into<SharedString>",
            "必填",
            "简短说明控件的作用，超过 280 宽时换行。",
        ),
        (
            ".shortcut",
            "Into<SharedString>",
            "无",
            "显示在说明右侧。按键由宿主绑定。",
        ),
        (
            ".build()",
            "提示构建函数",
            "按需",
            "传给任意带 id 的 GPUI 元素的 .tooltip(...)。",
        ),
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "图标与快捷键",
            "把指针停在图标上约半秒。移开、按下或滚动后提示消失。",
            r#"tool_button("bold", "加粗", IconName::Bold)
    .tooltip(Tooltip::new("加粗").shortcut("⌘B"))
    .on_click(toggle_bold)"#,
            g.named_icons(l, cx),
            |g, _, _| g.samples.over.reset_tooltip(),
        ))
        .chain(g.tooltip_variants(l, cx))
        .collect()
    },
};

static POPOVER: Sheet = Sheet {
    name: "Popover",
    signature: "ui.popover(id, trigger)",
    usage: "适合两到五项相关设置。内容较多或需要确认时，改用对话框。",
    pointer: "按下按钮展开面板，再次按下收起。点击外部关闭，面板内的下拉列表不受影响。",
    keyboard: &[
        ("Enter / Space", "打开面板，焦点移入其中。"),
        ("Tab", "在面板内的控件间移动。"),
        ("Esc", "关闭面板，焦点回到按钮。"),
    ],
    sizes: "默认宽 280，内边距 16，圆角 8，与按钮间隔 4。窗口边缘至少留 8。",
    parameters: &[
        STABLE_ID,
        TRIGGER,
        (
            ".title",
            "Into<SharedString>",
            "无",
            "显示标题，同时提供关闭按钮。",
        ),
        (
            ".description",
            "Into<SharedString>",
            "无",
            "在标题下方补充一行说明。",
        ),
        (".child", "IntoElement", "无", "面板内容，依次纵向排列。"),
        (
            ".open",
            "bool",
            "内部管理",
            "由宿主控制显示状态，需要同时设置 on_open_change。",
        ),
        (
            ".on_open_change",
            "&bool",
            "未绑定",
            "打开或关闭时接收新状态。",
        ),
        (".width", "f32", "280", "面板宽度，窄窗口中自动收窄。"),
        ANCHOR,
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "页面设置",
            "打开面板调整页面。点击外部或按 Esc 关闭，焦点回到按钮。",
            r#"ui.popover("page", ui.button("page-button", "页面设置", ButtonKind::Neutral))
    .title("页面设置")
    .description("修改会立即应用到当前文档。")
    .child(orientation)
    .child(page_number)"#,
            g.page_options(l, cx),
            |g, _, _| g.samples.over.reset_popover(),
        ))
        .chain(g.popover_variants(l, cx))
        .collect()
    },
};

static MENU: Sheet = Sheet {
    name: "Menu",
    signature: "ui.menu(id, trigger, items)",
    usage: "适合收纳不常用的命令。反复使用的格式按钮应直接放在工具栏上。",
    pointer: "点击展开。指针移到带箭头的选项上会打开子菜单，点击命令后整个菜单关闭。",
    keyboard: &[
        ("Enter / Space", "打开菜单，或执行高亮的命令。"),
        ("↑ / ↓", "移动高亮，跳过禁用项并首尾循环。"),
        ("→ / ←", "进入子菜单，或返回上一级。"),
        ("Home / End", "移到第一项或最后一项。"),
        ("Esc", "关闭菜单，焦点回到按钮。"),
    ],
    sizes: "每行高 28，触控时高 44。最小宽 176，圆角 8，图标 16。",
    parameters: &[
        STABLE_ID,
        TRIGGER,
        (
            "items",
            "MenuItem 序列",
            "必填",
            "每次渲染时生成，文字和勾选状态跟随宿主。",
        ),
        (
            "MenuItem::new",
            "label",
            "按需",
            "一条命令，用 on_select 绑定操作。菜单先关闭，再执行操作。",
        ),
        (
            "MenuItem::submenu",
            "label, items",
            "按需",
            "在右侧展开下一级，空间不足时改到左侧。",
        ),
        (
            "MenuItem::panel",
            "label, content",
            "按需",
            "在右侧展开其他内容，例如色板。选完后用 MenuHandle 关闭菜单。",
        ),
        (
            "ui.menu_at",
            "id, &MenuHandle, items",
            "按需",
            "没有按钮的菜单，由宿主用 MenuHandle 打开和关闭。",
        ),
        (
            "heading / separator",
            "分组",
            "按需",
            "分组标题和分隔线不接收焦点。",
        ),
        (
            ".icon / .shortcut",
            "图标 / 文字",
            "无",
            "图标位于文字左侧，快捷键说明靠右。",
        ),
        (
            ".sample",
            "Fn() -> AnyElement",
            "无",
            "名称后的图示，例如线型。",
        ),
        (
            ".checked",
            "bool",
            "普通命令",
            "声明为可勾选项，对号显示在行尾。未选中的选项也要传 false，各行才能对齐。",
        ),
        (
            ".chosen",
            "bool",
            "普通命令",
            "声明为单选项，外观与 .checked 相同，辅助功能读作单选。",
        ),
        (
            ".disabled / .danger",
            "状态",
            "普通",
            "禁用项会被方向键跳过。危险操作显示为红色。",
        ),
        (".min_width", "f32", "176", "菜单最小宽度。"),
        ANCHOR,
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "文档操作",
            "聚焦按钮后按回车打开，用上下键移动，再按回车执行。",
            r#"ui.menu("document", trigger, [
    MenuItem::new("创建副本").icon(IconName::Copy).shortcut("⌘D")
        .on_select(duplicate),
    MenuItem::new("粘贴").icon(IconName::ClipboardPaste).disabled(true),
    MenuItem::separator(),
    MenuItem::new("移到回收站").icon(IconName::Trash).danger()
        .on_select(remove),
])"#,
            g.document_menu(l, cx),
            |g, _, _| g.samples.over.reset_menu(),
        ))
        .chain(g.menu_variants(l, cx))
        .collect()
    },
};

static DIALOG: Sheet = Sheet {
    name: "Dialog",
    signature: "ui.dialog(id, title, open, close)",
    usage: "用于重命名、删除确认等需要先完成的任务。普通提示不要打断用户。",
    pointer: "背景变暗，页面暂不响应。点击外部或右上角按钮关闭，需要确认的操作除外。",
    keyboard: &[
        ("Tab", "焦点只在对话框内循环。"),
        ("Enter", "激活聚焦的按钮，或执行主操作。"),
        ("Esc", "关闭对话框，焦点回到打开前的位置。"),
    ],
    sizes: "宽 360、480、640 或 880，圆角 12。四周至少留 16，内容过长时正文滚动。",
    parameters: &[
        STABLE_ID,
        (
            "title",
            "Into<SharedString>",
            "必填",
            "说明任务，同时作为辅助功能名称。",
        ),
        (
            "open",
            "bool",
            "必填",
            "由宿主持有。关闭时也要渲染，以便恢复焦点。",
        ),
        (
            "close",
            "回调",
            "必填",
            "按 Esc、点击外部或关闭按钮时触发。",
        ),
        (
            ".size",
            "DialogSize",
            "Small",
            "Mini 360、Small 480、Medium 640、Large 880，高度随内容变化。",
        ),
        (
            ".description",
            "Into<SharedString>",
            "无",
            "在标题下方说明影响范围。",
        ),
        (
            ".child",
            "IntoElement",
            "无",
            "正文内容，超出窗口高度时单独滚动。",
        ),
        (
            ".action",
            "IntoElement",
            "无",
            "底部按钮，按阅读顺序添加，主按钮放在最后。",
        ),
        (
            ".initial_focus",
            "&FocusHandle",
            "对话框",
            "打开后聚焦指定控件，例如第一个输入框。",
        ),
        (
            ".on_confirm",
            "回调",
            "未绑定",
            "焦点不在按钮上时，按回车执行主操作。",
        ),
        (
            ".persistent",
            "bool",
            "false",
            "点击外部不再关闭，适合需要明确选择的操作。",
        ),
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "重命名文档",
            "打开后直接输入新名称，按回车保存。按 Esc 放弃修改。",
            r#"ui.dialog("rename", "重命名文档", self.renaming, close)
    .initial_focus(&self.name.focus_handle(cx))
    .child(ui.input("name", "文档名称", &self.name))
    .action(ui.button("cancel", "取消", ButtonKind::Neutral).on_click(cancel))
    .action(ui.button("save", "保存", ButtonKind::Primary).on_click(save))"#,
            g.rename(l, cx),
            |g, _, _| g.samples.over.reset_dialog(),
        ))
        .chain(g.dialog_variants(l, cx))
        .collect()
    },
};
