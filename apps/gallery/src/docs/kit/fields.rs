//! Fields, choices and tabs.
use super::*;
use crate::docs::examples::TITLE;
use crate::words::t;
use gpui_kit::{Entity, component::input::InputState};
use std::iter;

pub(super) const ENTRIES: &[Entry] = &[
    page(
        &INPUT,
        "输入框",
        "输入一行文字。可以清空内容，也可以限制编辑。",
    ),
    page(
        &FIELD,
        "表单字段",
        "给输入框配上可点击的标签，以及提示或校验信息。",
    ),
    page(
        &CHECKBOX,
        "复选框",
        "选择零个或多个项目，全选框可以显示部分选中的状态。",
    ),
    page(
        &SWITCH,
        "开关",
        "切换一项立即生效的设置，整行文字和开关都可以点击。",
    ),
    page(
        &RADIO_GROUP,
        "单选组",
        "在一组互斥的选项中选择一项，适合表单设置。",
    ),
    page(
        &SEGMENTED,
        "分段控件",
        "切换少量并列选项，选中块标明当前模式。",
    ),
    page(
        &SELECT,
        "下拉选择",
        "从较长的列表中选择一项，收起时只占一行。",
    ),
    page(&TABS, "标签页", "在同一位置切换几块并列的内容。"),
];

const STATE: Parameter = (
    "state",
    "&Entity<InputState>",
    "必填",
    "由宿主创建并持有，复用文字、选区与输入法状态。",
);
const CLEARABLE: Parameter = (
    ".clearable",
    "bool",
    "false",
    "可编辑且非空时提供清空按钮。",
);
const READ_ONLY: Parameter = (".read_only", "bool", "false", "可以选中和复制，禁止修改。");
const PLACEHOLDER: Parameter = (
    "placeholder",
    "SharedString",
    "无",
    "在创建 InputState 时设置占位文字。",
);
const ON_INPUT: Parameter = (
    "InputEvent::Change",
    "输入事件",
    "按需订阅",
    "需要实时校验时订阅输入状态，渲染时读取 value()。",
);
const LABEL: Parameter = (
    "label",
    "Into<SharedString>",
    "必填",
    "显示在控件旁。点击文字也会切换当前值。",
);
const GROUP_NAME: Parameter = (
    "label",
    "Into<SharedString>",
    "必填",
    "供辅助功能读取的组名。每个选项有自己的标签。",
);
const CHOICES: Parameter = (
    "choices",
    "Choice<T> 序列",
    "必填",
    "用 Choice::new(id, value, label) 创建，标识和业务值各自唯一。",
);
const CURRENT: Parameter = (
    "current",
    "&T",
    "必填",
    "T 需实现 PartialEq。当前值与某一项匹配时显示选中。",
);
const CHANGE: Parameter = ("change", "&T", "必填", "选中其他可用项时接收其业务值。");
const CHOICE_DISABLED: Parameter = (
    "Choice::disabled",
    "bool",
    "false",
    "禁用单个选项，方向键会跳过该项。",
);
const TYPING: &[(&str, &str)] = &[
    ("Tab", "聚焦输入框或移到下一项。"),
    ("Shift + ← / →", "按字符扩展选区。"),
    ("⌘A · ⌘C", "全选、复制。只读模式也可以使用。"),
];
const ONE_STOP: &[(&str, &str)] = &[
    ("Tab", "整组只有一个停靠点，从当前选项进入。"),
    ("← / →", "移动选择并跳过禁用项。"),
    ("Shift + Tab", "回到上一项控件。"),
];

static INPUT: Sheet = Sheet {
    name: "Input",
    signature: "ui.input(id, label, &state)",
    usage: "适合单行内容。需要可见标签、说明或校验时，可以组合成 Field。",
    pointer: "文本区显示 I 形指针，可拖动选字。清空按钮显示手形，禁用框显示禁止符号。只读框仍可选字。",
    keyboard: TYPING,
    sizes: "桌面单行控件高 28，触控布局高 44。标签和说明另占空间。",
    parameters: &[
        STABLE_ID,
        (
            "label",
            "Into<SharedString>",
            "必填",
            "供辅助功能读取的名称。占位文字由 InputState 单独设置。",
        ),
        STATE,
        CLEARABLE,
        READ_ONLY,
        INERT,
        PLACEHOLDER,
        ON_INPUT,
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "编辑、只读与禁用",
            "点击输入框或按 Tab 聚焦。右侧的清空按钮只在内容可编辑且非空时出现。",
            r#"ui.input("title", "文档标题", &self.title)
    .clearable(true)"#,
            g.inputs(l),
            |g, w, cx| restore(&g.samples.title, w, cx),
        ))
        .chain(g.input_variants(l, cx))
        .chain(g.input_looks(l))
        .collect()
    },
};

static FIELD: Sheet = Sheet {
    name: "Field",
    signature: "ui.input(id, label, &state).field(feedback)",
    usage: "用标签说明填写内容，用一条消息提供帮助或校验结果。内容有效后恢复原说明。",
    pointer: "文本区显示 I 形指针，可拖动选字。清空按钮显示手形，禁用框显示禁止符号。只读框仍可选字。",
    keyboard: TYPING,
    sizes: "桌面单行控件高 28，触控布局高 44。标签和说明另占空间。",
    parameters: &[
        STABLE_ID,
        (
            "label",
            "Into<SharedString>",
            "必填",
            "显示在输入框上方。点击标签会聚焦输入框。",
        ),
        STATE,
        (
            ".field",
            "Feedback",
            "必填",
            "None 仅显示标签，Hint 显示说明，Error 显示校验信息。",
        ),
        CLEARABLE,
        READ_ONLY,
        INERT,
        PLACEHOLDER,
        ON_INPUT,
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "标题校验",
            "清空标题查看错误提示。重新输入有效标题后，原来的提示会恢复。",
            r#"let message = if self.title.read(cx).value().trim().is_empty() {
    Feedback::Error("请输入文档标题".into())
} else {
    Feedback::Hint("显示在正文上方".into())
};
ui.input("title", "文档标题", &self.title).field(message)"#,
            g.field(l, cx),
            |g, w, cx| restore(&g.samples.field, w, cx),
        ))
        .chain(g.field_variants(l, cx))
        .collect()
    },
};

static CHECKBOX: Sheet = Sheet {
    name: "Checkbox",
    signature: "ui.checkbox(id, label, state)",
    usage: "用于多选或确认。把全选状态从可选子项推导出来，避免将禁用项计入。",
    pointer: "标签和图形共用一个点击区域。可操作时显示手形，禁用时显示禁止符号。",
    keyboard: &[
        ("Tab", "聚焦下一个可用选项。"),
        ("Space", "切换当前值。半选的复选框会请求全选。"),
    ],
    sizes: "方框默认 16，可选 12、14、18、20。标记占满方框内部，勾选时用 120 毫秒淡入并放大。触控时整行至少高 44。",
    parameters: &[
        STABLE_ID,
        LABEL,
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
        INERT,
        (
            "ui.checkbox_group",
            "id, label, error",
            "可选",
            "error 接收 Option<SharedString>。共享错误由组标题展示一次。",
        ),
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "全选与组校验",
            "取消全部选项，查看组标题上的提示。勾选共享条款，观察下方说明如何变化。",
            r#"ui.checkbox("agree", "同意共享条款", state)
    .invalid(!self.agreed)
    .when(!self.agreed, |s| s.description("请先同意共享条款。"))
    .on_change(cx.listener(|this, checked, _, cx| {
        this.agreed = *checked;
        cx.notify();
    }))"#,
            g.checkboxes(l, cx),
            |g, _, _| (g.samples.checks, g.samples.agreed) = ([true, false], false),
        ))
        .chain(g.checkbox_variants(l, cx))
        .collect()
    },
};

static SWITCH: Sheet = Sheet {
    name: "Switch",
    signature: "ui.switch(id, label, checked, change)",
    usage: "用于立即生效的二元设置。关闭上级设置时，可以禁用下级并保留原有偏好。",
    pointer: "标签和图形共用一个点击区域。可操作时显示手形，禁用时显示禁止符号。",
    keyboard: &[
        ("Tab", "移到下一个可用控件，跳过禁用的开关。"),
        ("Space", "打开或关闭当前开关。"),
    ],
    sizes: "桌面轨道 28 × 16，触控轨道 32 × 18。触控行高至少 44。",
    parameters: &[
        STABLE_ID,
        LABEL,
        (
            "checked",
            "bool",
            "必填",
            "表示当前开关值。点击标签和滑块共用一次回调。",
        ),
        (
            "change",
            "&bool",
            "必填",
            "接收下一状态，更新宿主中的布尔值。",
        ),
        INERT,
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "关联设置",
            "关闭自动保存会禁用第二个开关。重新开启后，原来的选择会保留。",
            r#"ui.switch("autosave", "自动保存", self.autosave,
    cx.listener(|this, on, _, cx| {
        this.autosave = *on;
        cx.notify();
    }),
)"#,
            g.switches(l, cx),
            |g, _, _| (g.samples.autosave, g.samples.remind) = (true, false),
        ))
        .chain(g.switch_variants(l, cx))
        .chain(g.switch_looks(l, cx))
        .collect()
    },
};

static RADIO_GROUP: Sheet = Sheet {
    name: "RadioGroup",
    signature: "ui.radio_group(id, label, choices, &current, change)",
    usage: "用于从若干带文字的选项中选一项。给同一组提供清晰的名称。",
    pointer: "移动到可用项显示手形，移到禁用项显示禁止符号。再次点击当前项会保留选择。",
    keyboard: ONE_STOP,
    sizes: "外圈直径 16，圆点直径 10，中间留白 2。触控时每项至少高 44。",
    parameters: &[
        STABLE_ID,
        GROUP_NAME,
        CHOICES,
        CURRENT,
        CHANGE,
        CHOICE_DISABLED,
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "选择行距",
            "用方向键改变行距。禁用项会被跳过，整组只占一个 Tab 停靠点。",
            r#"ui.radio_group("spacing", "行距", [
    Choice::new("tight", 0, "紧凑"),
    Choice::new("normal", 1, "标准"),
    Choice::new("loose", 2, "宽松"),
], &self.spacing, cx.listener(|this, value, _, cx| {
    this.spacing = *value;
    cx.notify();
}))"#,
            g.radios(l, cx),
            |g, _, _| g.samples.spacing = 1,
        ))
        .chain(g.radio_variants(l, cx))
        .chain(g.radio_looks(l, cx))
        .collect()
    },
};

static SEGMENTED: Sheet = Sheet {
    name: "Segmented",
    signature: "ui.segmented(id, label, choices, &current, change)",
    usage: "适合在少量模式间即时切换。标签很长或需要换行时，使用单选组。",
    pointer: "移动到可用项显示手形，移到禁用项显示禁止符号。再次点击当前项会保留选择。",
    keyboard: ONE_STOP,
    sizes: "默认按最长标签等宽排列。桌面高 24，触控可见高 36，点击范围高 44。",
    parameters: &[
        STABLE_ID,
        GROUP_NAME,
        CHOICES,
        CURRENT,
        CHANGE,
        CHOICE_DISABLED,
        (
            ".w_full()",
            "布局方法",
            "按内容",
            "占满父容器，所有分段依旧等宽。",
        ),
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "适应标签宽度",
            "切换文字的对齐方式。重复选择当前项会保留选中状态。",
            r#"ui.segmented("align", "对齐", [
    Choice::new("left", 0, "左对齐"),
    Choice::new("center", 1, "居中"),
    Choice::new("right", 2, "右对齐"),
], &self.align, cx.listener(|this, value, _, cx| {
    this.align = *value;
    cx.notify();
}))"#,
            g.segments(l, cx),
            |g, _, _| g.samples.align = 1,
        ))
        .chain(g.segment_variants(l, cx))
        .chain(g.segment_looks(l, cx))
        .collect()
    },
};

static SELECT: Sheet = Sheet {
    name: "Select",
    signature: "ui.select(id, label, choices, &current, change)",
    usage: "选项多于五个，或工具栏空间有限时使用。选项很少时，分段控件更直接。",
    pointer: "点击展开，再次点击收起。选项显示手形，禁用项显示禁止符号。点击外部关闭列表。",
    keyboard: &[
        ("Enter / Space", "展开列表，或确认高亮的选项。"),
        ("↑ / ↓", "展开列表，移动高亮并跳过禁用项。"),
        ("Home / End", "移到第一项或最后一项。"),
        ("Esc", "收起列表，保留原来的选择。"),
    ],
    sizes: "触发器与选项高 28，触控时高 44。列表最高 248，超出后滚动。",
    parameters: &[
        STABLE_ID,
        GROUP_NAME,
        CHOICES,
        CURRENT,
        CHANGE,
        CHOICE_DISABLED,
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
        INERT,
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "选择正文字体",
            "展开后用方向键移动，按回车确认。列表打开时停在当前选项。",
            r#"ui.select("font", "字体", [
    Choice::new("song", "Songti SC", "宋体"),
    Choice::new("hei", "PingFang SC", "苹方"),
    Choice::new("kai", "Kaiti SC", "楷体"),
], &self.font, cx.listener(|this, value, _, cx| {
    this.font = *value;
    cx.notify();
}))"#,
            g.fonts(l, cx),
            |g, _, _| g.samples.over.reset_select(),
        ))
        .chain(g.select_variants(l, cx))
        .collect()
    },
};

static TABS: Sheet = Sheet {
    name: "Tabs",
    signature: "ui.tabs(id, label, choices, &current, change)",
    usage: "用于切换同级内容，切换后留在当前页面。设置某个值时改用分段控件。",
    pointer: "未选中的标签悬停时显示浅底色。禁用的标签显示禁止符号。",
    keyboard: &[
        ("Tab", "整组只有一个停靠点，从当前标签进入。"),
        ("← / →", "移动焦点。纵向排列时使用上下键。"),
        ("Home / End", "移到第一个或最后一个标签。"),
        ("Enter / Space", "打开聚焦的标签。"),
    ],
    sizes: "标签高 28，触控时高 44。指示线宽 2，切换时滑到新标签下方。",
    parameters: &[
        STABLE_ID,
        GROUP_NAME,
        CHOICES,
        CURRENT,
        CHANGE,
        CHOICE_DISABLED,
        (
            ".vertical",
            "无参数",
            "横向",
            "标签纵向排列，指示线移到右侧。",
        ),
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "切换侧栏内容",
            "点击标签切换内容。用方向键移动焦点，再按回车打开。",
            r#"ui.tabs("panel", "文档信息", [
    Choice::new("outline", Panel::Outline, "大纲"),
    Choice::new("comments", Panel::Comments, "批注"),
    Choice::new("history", Panel::History, "历史版本"),
], &self.panel, cx.listener(|this, value, _, cx| {
    this.panel = *value;
    cx.notify();
}))"#,
            g.sidebar(l, cx),
            |g, _, _| g.samples.over.reset_tabs(),
        ))
        .chain(g.tab_variants(l, cx))
        .collect()
    },
};

fn restore(input: &Entity<InputState>, window: &mut Window, cx: &mut Context<Guide>) {
    input.update(cx, |input, cx| input.set_value(t(TITLE), window, cx));
}
