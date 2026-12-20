//! Buttons and toggles of a toolbar or a form.
use super::*;
use crate::words::t;
use std::iter;

pub(super) const ENTRIES: &[Entry] = &[
    page(&BUTTON, "按钮", "触发一次操作。用主按钮突出最重要的动作。"),
    page(
        &TOOL_BUTTON,
        "图标按钮",
        "在工具栏内用图标表示常用操作，悬停时显示操作名称。",
    )
    .bare(),
    page(
        &TOGGLE_BUTTON,
        "切换按钮",
        "用按下状态显示格式是否生效，可同时启用多项。",
    )
    .tools(),
];

const ON_CLICK: Parameter = (
    ".on_click",
    "&ClickEvent",
    "未绑定",
    "鼠标或键盘激活时执行回调。",
);
const LOADING: Parameter = (
    ".loading",
    "bool",
    "false",
    "等待操作完成，阻止再次激活。无图标时显示进度动画。",
);
const TOGGLED: Parameter = (
    ".toggled",
    "bool",
    "按用途",
    "声明按下状态。切换按钮默认跟随 pressed。",
);
const TOOLTIP: Parameter = (
    ".tooltip",
    "Into<Tooltip>",
    "按用途",
    "指针停留时显示的说明。图标按钮默认使用 label。",
);
const CARET: Parameter = (
    ".caret",
    "无参数",
    "不显示",
    "在文字后添加向下箭头，用于打开菜单或面板的按钮。",
);
const TRACK_FOCUS: Parameter = (
    ".track_focus",
    "&FocusHandle",
    "内部管理",
    "保存焦点句柄，便于关闭面板后恢复焦点。",
);
const LABEL: Parameter = (
    "label",
    "Into<SharedString>",
    "必填",
    "操作名称，同时用作图标的悬停提示和辅助功能名称。",
);
const ICON: Parameter = (
    "icon",
    "IconName",
    "必填",
    "QuireKit 图标名称。在 Icon 页面搜索并复制。",
);
const SIZE: Parameter = (
    ".size",
    "Pixels",
    "按布局",
    "设置图标按钮的宽与高。触控布局可用 .size(px(44.))。",
);
const TEXT: Parameter = (
    ".label",
    "Into<SharedString>",
    "无",
    "补充可见文字。图标按钮需要同时给文字留出宽度。",
);

static BUTTON: Sheet = Sheet {
    name: "Button",
    signature: "ui.button(id, label, kind)",
    usage: "用于保存、取消等一次性操作。同一区域只突出一个主要动作。",
    pointer: "悬停显示手形。禁用或加载时指针变为禁止符号，点击不会重复触发操作。",
    keyboard: ROW_OF_BUTTONS,
    sizes: "桌面单行控件高 28，触控布局高 44。标签和说明另占空间。",
    parameters: &[
        STABLE_ID,
        (
            "label",
            "Into<SharedString>",
            "必填",
            "可见按钮文字，同时作为辅助功能名称。",
        ),
        (
            "kind",
            "ButtonKind",
            "必填",
            "Primary 主操作，Neutral 次操作，Ghost 轻量操作，Danger 危险操作。",
        ),
        (".icon", "IconName", "无", "在文字前添加图标。"),
        (
            ".w_full()",
            "布局方法",
            "按内容",
            "使按钮占满父容器的可用宽度。",
        ),
        ON_CLICK,
        INERT,
        LOADING,
        TOGGLED,
        TOOLTIP,
        CARET,
        TRACK_FOCUS,
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "操作层级",
            "点击按钮试试不同的操作。聚焦后也可以按空格或回车。",
            r#"ui.button("save", "保存", ButtonKind::Primary)
    .on_click(cx.listener(|this, _, _, cx| {
        this.saved = true;
        cx.notify();
    }))"#,
            g.buttons(l, cx),
            |g, _, _| g.samples.action = t("尚未操作"),
        ))
        .chain(g.button_variants(l, cx))
        .chain(g.button_looks(l))
        .collect()
    },
};

static TOOL_BUTTON: Sheet = Sheet {
    name: "ToolButton",
    signature: "tool_button(id, label, icon)",
    usage: "给反复使用的动作配上易辨认的图标。名称应说清动作，例如“放大”。",
    pointer: "悬停显示手形。禁用或加载时指针变为禁止符号，点击不会重复触发操作。",
    keyboard: ROW_OF_BUTTONS,
    sizes: "图标按钮默认 28 × 28。触控时用 .size(px(44.)) 扩大点击范围。",
    parameters: &[
        STABLE_ID,
        LABEL,
        ICON,
        SIZE,
        TEXT,
        ON_CLICK,
        INERT,
        LOADING,
        TOGGLED,
        TOOLTIP,
        CARET,
        TRACK_FOCUS,
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "缩放工具",
            "点击加号与减号调整缩放比例，点击复位图标回到 100%。",
            r#"tool_button("zoom-in", "放大", IconName::Plus)
    .disabled(self.zoom >= 150)
    .on_click(cx.listener(|this, _, _, cx| {
        this.zoom += 10;
        cx.notify();
    }))"#,
            g.zoom(l, cx),
            |g, _, _| g.samples.zoom = 100,
        ))
        .chain(g.tool_variants(l, cx))
        .collect()
    },
};

static TOGGLE_BUTTON: Sheet = Sheet {
    name: "ToggleButton",
    signature: "toggle_button(id, label, icon, pressed, style)",
    usage: "适合加粗或下划线等可以单独开关的格式。多种格式可以同时生效。",
    pointer: "悬停显示手形。禁用或加载时指针变为禁止符号，点击不会重复触发操作。",
    keyboard: ROW_OF_BUTTONS,
    sizes: "每个工具按钮的点击范围在桌面为 28 × 28，触控布局为 44 × 44。",
    parameters: &[
        STABLE_ID,
        LABEL,
        ICON,
        SIZE,
        (
            "pressed",
            "bool",
            "必填",
            "按下时显示选中底色，并同步辅助功能的按下状态。",
        ),
        STYLE,
        TEXT,
        ON_CLICK,
        INERT,
        LOADING,
        TOGGLED,
        TOOLTIP,
        CARET,
        TRACK_FOCUS,
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "组合文字格式",
            "分别切换加粗、下划线和删除线，观察下方的文字变化。",
            r#"toggle_button("bold", "加粗", IconName::Bold, self.bold, tools)
    .on_click(cx.listener(|this, _, _, cx| {
        this.bold = !this.bold;
        cx.notify();
    }))"#,
            g.toggles(l, cx),
            |g, _, _| {
                let style = &mut g.samples.style;
                (style.bold, style.underline, style.strike) = (true, false, false);
            },
        ))
        .chain(g.toggle_variants(l, cx))
        .collect()
    },
};
