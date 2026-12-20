//! Compact choices of an editor toolbar.
use super::*;
use crate::{INKS, TitleStyle};
use std::iter;

pub(super) const ENTRIES: &[Entry] = &[
    page(
        &STEPPER,
        "步进器",
        "按固定步长调整整数，适合字号等有明确上下限的数值。",
    )
    .tools(),
    page(
        &ICON_CHOICES,
        "图标单选",
        "用一组图标表示互斥的格式选项，适合紧凑工具栏。",
    )
    .tools(),
    page(
        &SWATCHES,
        "色板",
        "从一组命名颜色里挑选墨色。选中环标明当前颜色。",
    )
    .tools(),
];

static STEPPER: Sheet = Sheet {
    name: "Stepper",
    signature: "stepper(id, value, range, unit, style, on_change)",
    usage: "适合小范围的整数微调，例如字号或份数。上下限由宿主决定。",
    pointer: "加减按钮显示手形，达到边界的一侧显示禁止符号。中间的数值仅供阅读。",
    keyboard: ROW_OF_BUTTONS,
    sizes: "每个工具按钮的点击范围在桌面为 28 × 28，触控布局为 44 × 44。",
    parameters: &[
        STABLE_ID,
        ("value", "u16", "必填", "显示值会被限制在给定范围内。"),
        (
            "range",
            "RangeInclusive<u16>",
            "必填",
            "非空闭区间，例如 1..=3。上下限相等时两个按钮都禁用。",
        ),
        ("unit", "&str", "必填", "仅显示单位，不进行数值换算。"),
        STYLE,
        (
            "on_change",
            "&u16",
            "必填",
            "每次增加或减少 1，接收范围内的新值。",
        ),
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "调整字号",
            "调整字号试试。到达 12 或 32 时，对应方向的按钮会禁用。",
            r#"stepper("size", self.points, 12..=32, "pt", tools,
    cx.listener(|this, value, _, cx| {
        this.points = *value;
        cx.notify();
    }),
)"#,
            g.stepper(l, cx),
            |g, _, _| g.samples.style.points = TitleStyle::default().points,
        ))
        .chain(g.stepper_variants(l, cx))
        .collect()
    },
};

static ICON_CHOICES: Sheet = Sheet {
    name: "IconChoices",
    signature: "icon_choices(id, options, current, style, on_change)",
    usage: "适合一组含义明确的互斥图标。为每个图标保留可读的操作名称。",
    pointer: "悬停显示手形和选项名称。再次点击当前项不会取消选择。",
    keyboard: ROW_OF_BUTTONS,
    sizes: "每个工具按钮的点击范围在桌面为 28 × 28，触控布局为 44 × 44。",
    parameters: &[
        STABLE_ID,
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
        STYLE,
        ("on_change", "&T", "必填", "仅在选中值发生变化时触发。"),
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "标题对齐",
            "选择一个图标改变标题对齐，再次点击同一图标不会取消选择。",
            r#"icon_choices("alignment", &ALIGNMENTS, self.align, tools,
    cx.listener(|this, align, _, cx| {
        this.align = *align;
        cx.notify();
    }),
)"#,
            g.alignment(l, cx),
            |g, _, _| g.samples.style.align = TitleStyle::default().align,
        ))
        .chain(g.icon_variants(l, cx))
        .collect()
    },
};

static SWATCHES: Sheet = Sheet {
    name: "Swatches",
    signature: "swatches(id, palette, current, style, on_change)",
    usage: "适合从命名颜色中选择一个值。色板应包含当前颜色，并避免重复色值。",
    pointer: "悬停显示手形和选项名称。再次点击当前项不会取消选择。",
    keyboard: ROW_OF_BUTTONS,
    sizes: "每个工具按钮的点击范围在桌面为 28 × 28，触控布局为 44 × 44。",
    parameters: &[
        STABLE_ID,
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
        STYLE,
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
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "文字颜色",
            "选择一种颜色，再切换明暗主题。纸面和文字的墨色保持不变。",
            r#"swatches("ink", &INKS, self.ink, tools,
    cx.listener(|this, color, _, cx| {
        this.ink = *color;
        cx.notify();
    }),
)"#,
            g.palette(l, cx),
            |g, _, _| g.samples.style.ink = INKS[0].rgb,
        ))
        .chain(g.color_variants(l, cx))
        .collect()
    },
};
