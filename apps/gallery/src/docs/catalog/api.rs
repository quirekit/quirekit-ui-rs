use super::Demo;
use Demo::*;

// Rows describe the value a caller supplies. The shared context parameters of
// event listeners are explained once below the table.
/// Name, type, default and explanation.
pub type Parameter = (&'static str, &'static str, &'static str, &'static str);

const ID: Parameter = (
    "id",
    "Into<ElementId>",
    "必填",
    "同级唯一且稳定。修改标签或切换主题时沿用同一个标识。",
);
const TOOLS: Parameter = (
    "style",
    "Into<ToolStyle>",
    "必填",
    "传入主题色使用桌面密度，或传入 ToolStyle::touch(colors)。",
);
const DISABLED: Parameter = (
    ".disabled",
    "bool",
    "false",
    "保持当前值，阻止点击和键盘激活。",
);
const ICON: Parameter = (
    "icon",
    "IconName",
    "必填",
    "QuireKit 图标名称。在 Icon 页面搜索并复制。",
);
const CLICK: Parameter = (
    ".on_click",
    "&ClickEvent",
    "未绑定",
    "鼠标或键盘激活时执行回调。",
);
const CHANGE: Parameter = (
    "change",
    "&bool",
    "必填",
    "接收下一状态，更新宿主中的布尔值。",
);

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

impl Demo {
    pub(in crate::docs) fn signature(self) -> &'static str {
        match self {
            Button => "ui.button(id, label, kind)",
            ToolButton => "tool_button(id, label, icon)",
            ToggleButton => "toggle_button(id, label, icon, pressed, style)",
            Input => "ui.input(id, label, &state)",
            Field => "ui.input(id, label, &state).field(feedback)",
            Checkbox => "ui.checkbox(id, label, state)",
            Switch => "ui.switch(id, label, checked, change)",
            RadioGroup => "ui.radio_group(id, label, choices, &current, change)",
            Segmented => "ui.segmented(id, label, choices, &current, change)",
            Select => "ui.select(id, label, choices, &current, change)",
            Tabs => "ui.tabs(id, label, choices, &current, change)",
            Tooltip => "Tooltip::new(text).shortcut(keys)",
            Popover => "ui.popover(id, trigger)",
            Menu => "ui.menu(id, trigger, items)",
            Dialog => "ui.dialog(id, title, open, close)",
            Stepper => "stepper(id, value, range, unit, style, on_change)",
            IconChoices => "icon_choices(id, options, current, style, on_change)",
            Swatches => "swatches(id, palette, current, style, on_change)",
            Icon => "Icon::new(IconName::Bold)",
            FileIcon => "FileIcon::named(name)",
            Spinner => "Spinner::new(label, colors)",
            Logo => "Logo::mark()",
            Kit(sheet) => sheet.signature,
        }
    }

    pub(in crate::docs) fn parameters(self) -> Vec<Parameter> {
        if let Kit(sheet) = self {
            return sheet.parameters.to_vec();
        }
        let mut rows = if matches!(self, Tooltip | Icon | FileIcon | Spinner | Logo) {
            vec![]
        } else {
            vec![ID]
        };
        let label = match self {
            Button => "可见按钮文字，同时作为辅助功能名称。",
            ToolButton | ToggleButton => "操作名称，同时用作图标的悬停提示和辅助功能名称。",
            Input => "供辅助功能读取的名称。占位文字由 InputState 单独设置。",
            Field => "显示在输入框上方。点击标签会聚焦输入框。",
            Checkbox | Switch => "显示在控件旁。点击文字也会切换当前值。",
            RadioGroup | Segmented | Select | Tabs => {
                "供辅助功能读取的组名。每个选项有自己的标签。"
            }
            _ => "",
        };
        if !label.is_empty() {
            rows.push(("label", "Into<SharedString>", "必填", label));
        }
        match self {
            Kit(_) => {}
            Button | ToolButton | ToggleButton => {
                match self {
                    Button => rows.extend([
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
                    ]),
                    _ => {
                        rows.push(ICON);
                        rows.push((
                            ".size",
                            "Pixels",
                            "按布局",
                            "设置图标按钮的宽与高。触控布局可用 .size(px(44.))。",
                        ));
                        if self == ToggleButton {
                            rows.extend([
                                (
                                    "pressed",
                                    "bool",
                                    "必填",
                                    "按下时显示选中底色，并同步辅助功能的按下状态。",
                                ),
                                TOOLS,
                            ]);
                        }
                        rows.push((
                            ".label",
                            "Into<SharedString>",
                            "无",
                            "补充可见文字。图标按钮需要同时给文字留出宽度。",
                        ));
                    }
                }
                rows.extend([
                    CLICK,
                    DISABLED,
                    (
                        ".loading",
                        "bool",
                        "false",
                        "等待操作完成，阻止再次激活。无图标时显示进度动画。",
                    ),
                    (
                        ".toggled",
                        "bool",
                        "按用途",
                        "声明按下状态。切换按钮默认跟随 pressed。",
                    ),
                    (
                        ".tooltip",
                        "Into<Tooltip>",
                        "按用途",
                        "指针停留时显示的说明。图标按钮默认使用 label。",
                    ),
                    (
                        ".caret",
                        "无参数",
                        "不显示",
                        "在文字后添加向下箭头，用于打开菜单或面板的按钮。",
                    ),
                    (
                        ".track_focus",
                        "&FocusHandle",
                        "内部管理",
                        "保存焦点句柄，便于关闭面板后恢复焦点。",
                    ),
                ]);
            }
            Input | Field => {
                rows.push((
                    "state",
                    "&Entity<InputState>",
                    "必填",
                    "由宿主创建并持有，复用文字、选区与输入法状态。",
                ));
                if self == Field {
                    rows.push((
                        ".field",
                        "Feedback",
                        "必填",
                        "None 仅显示标签，Hint 显示说明，Error 显示校验信息。",
                    ));
                }
                rows.extend([
                    (
                        ".clearable",
                        "bool",
                        "false",
                        "可编辑且非空时提供清空按钮。",
                    ),
                    (".read_only", "bool", "false", "可以选中和复制，禁止修改。"),
                    DISABLED,
                    (
                        "placeholder",
                        "SharedString",
                        "无",
                        "在创建 InputState 时设置占位文字。",
                    ),
                    (
                        "InputEvent::Change",
                        "输入事件",
                        "按需订阅",
                        "需要实时校验时订阅输入状态，渲染时读取 value()。",
                    ),
                ]);
            }
            Checkbox => rows.extend([
                (
                    "state",
                    "CheckboxState",
                    "必填",
                    "Unchecked 未选，Checked 已选，Indeterminate 部分选中。",
                ),
                (
                    ".on_change",
                    "&bool",
                    "未绑定",
                    "半选时激活请求选中。父项状态由子项推导。",
                ),
                (
                    ".description",
                    "Into<SharedString>",
                    "无",
                    "说明位于标签下方，方框对齐首行。",
                ),
                (
                    ".size",
                    "ControlSize",
                    "Md",
                    "Xs、Sm、Md、Lg、Xl，方框依次为 12、14、16、18、20。",
                ),
                (
                    ".invalid",
                    "bool",
                    "false",
                    "优先突出说明，没有说明时突出标签。方框保留选择状态。",
                ),
                DISABLED,
                (
                    "ui.checkbox_group",
                    "id, label, error",
                    "可选",
                    "error 接收 Option<SharedString>。共享错误由组标题展示一次。",
                ),
            ]),
            Switch => rows.extend([
                (
                    "checked",
                    "bool",
                    "必填",
                    "表示当前开关值。点击标签和滑块共用一次回调。",
                ),
                CHANGE,
                DISABLED,
            ]),
            RadioGroup | Segmented | Select | Tabs => {
                rows.extend([
                    (
                        "choices",
                        "Choice<T> 序列",
                        "必填",
                        "用 Choice::new(id, value, label) 创建，标识和业务值各自唯一。",
                    ),
                    (
                        "current",
                        "&T",
                        "必填",
                        "T 需实现 PartialEq。当前值与某一项匹配时显示选中。",
                    ),
                    ("change", "&T", "必填", "选中其他可用项时接收其业务值。"),
                    (
                        "Choice::disabled",
                        "bool",
                        "false",
                        "禁用单个选项，方向键会跳过该项。",
                    ),
                ]);
                if self == Segmented {
                    rows.push((
                        ".w_full()",
                        "布局方法",
                        "按内容",
                        "占满父容器，所有分段依旧等宽。",
                    ));
                }
                if self == Select {
                    rows.extend([
                        (
                            ".placeholder",
                            "Into<SharedString>",
                            "请选择",
                            "当前值不在列表中时显示。",
                        ),
                        (
                            ".width",
                            "f32",
                            "占满容器",
                            "固定触发器宽度，避免工具栏随文字长短移动。",
                        ),
                        DISABLED,
                    ]);
                }
                if self == Tabs {
                    rows.push((
                        ".vertical",
                        "无参数",
                        "横向",
                        "标签纵向排列，指示线移到右侧。",
                    ));
                }
            }
            Tooltip => rows.extend([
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
            ]),
            Popover => rows.extend([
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
            ]),
            Menu => rows.extend([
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
            ]),
            Dialog => rows.extend([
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
            ]),
            Stepper => rows.extend([
                ("value", "u16", "必填", "显示值会被限制在给定范围内。"),
                (
                    "range",
                    "RangeInclusive<u16>",
                    "必填",
                    "非空闭区间，例如 1..=3。上下限相等时两个按钮都禁用。",
                ),
                ("unit", "&str", "必填", "仅显示单位，不进行数值换算。"),
                TOOLS,
                (
                    "on_change",
                    "&u16",
                    "必填",
                    "每次增加或减少 1，接收范围内的新值。",
                ),
            ]),
            IconChoices => rows.extend([
                (
                    "options",
                    "&[IconChoice<T>]",
                    "必填",
                    "每项包含 value、label、icon。标签同时用作悬停提示。",
                ),
                (
                    "current",
                    "T",
                    "必填",
                    "T 实现 Copy 与 PartialEq，确保仅有一项匹配。",
                ),
                TOOLS,
                ("on_change", "&T", "必填", "仅在选中值发生变化时触发。"),
            ]),
            Swatches => rows.extend([
                (
                    "palette",
                    "&[Swatch]",
                    "必填",
                    "每项由名称 name 和不透明颜色 rgb 构成。",
                ),
                (
                    "current",
                    "u32",
                    "必填",
                    "以 0xRRGGBB 表示，文档颜色独立于应用主题。",
                ),
                TOOLS,
                (
                    "on_change",
                    "&u32",
                    "必填",
                    "接收选中的色值。重复选择不会触发。",
                ),
                (
                    "ink_button",
                    "id, label, icon, rgb, style",
                    "可选",
                    "带当前颜色色条的图标按钮，可作为 Popover 的触发器，把色板收进工具栏。",
                ),
            ]),
            Icon => rows.extend([
                (
                    "name",
                    "IconName",
                    "必填",
                    "名称与 @quirekit/ui 对应，例如 lineSpacing 写作 LineSpacing。",
                ),
                (
                    ".with_size",
                    "Into<Size>",
                    "随字号",
                    "设置边长。工具栏与菜单使用 16。",
                ),
                (
                    ".text_color",
                    "Into<Hsla>",
                    "继承",
                    "图标只有一种颜色，默认沿用所在位置的文字颜色。",
                ),
                (
                    "AccentIcon::new",
                    "IconName, Rgba",
                    "可选",
                    "绘制带颜色层的图标。没有颜色层的图标按普通图标显示。",
                ),
                (
                    "IconName::groups",
                    "IconGroup",
                    "可选",
                    "按分组列出全部图标，label() 返回中文名称。",
                ),
                (
                    "Assets",
                    "AssetSource",
                    "必填",
                    "启动时用 .with_assets(quirekit_ui::Assets) 注册一次。",
                ),
            ]),
            FileIcon => rows.extend([
                (
                    "name",
                    "&str",
                    "必填",
                    "按扩展名识别，不区分大小写。仅用于显示，不检查文件内容。",
                ),
                (
                    "FileIcon::new",
                    "FileKind",
                    "可选",
                    "已知类型时直接指定，不再解析文件名。",
                ),
                (".width", "Pixels", "32", "高度始终为宽度的 1.25 倍。"),
            ]),
            Spinner => rows.extend([
                (
                    "label",
                    "Into<SharedString>",
                    "必填",
                    "说明正在进行的操作，供辅助功能读取。",
                ),
                ("colors", "Colors", "必填", "当前主题颜色。"),
                (
                    ".size",
                    "SpinnerSize",
                    "Medium",
                    "Small 16，Medium 20，Large 24。",
                ),
                (
                    ".show_label",
                    "无参数",
                    "不显示",
                    "在圆环右侧显示说明文字。",
                ),
                (".color", "Rgba", "品牌蓝", "替换转动弧线的颜色。"),
            ]),
            Logo => rows.extend([
                (
                    "Logo::tile",
                    "无参数",
                    "可选",
                    "蓝底白标，用于应用图标和启动画面。",
                ),
                (
                    ".size",
                    "Pixels",
                    "24 / 32",
                    "图形默认 24，蓝底图标默认 32。",
                ),
            ]),
        }
        rows
    }
}
