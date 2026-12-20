use super::{Guide, Layout, Story, stack};
use crate::words::{fill, named, t};
use gpui_kit::{Context, div, prelude::*, px, rgb};
use quirekit_ui::{IconChoice, IconName, Swatch, icon_choices, stepper, swatches};

const DIRECTION: [IconChoice<bool>; 2] = [
    IconChoice {
        value: false,
        label: "左对齐",
        icon: IconName::AlignStart,
    },
    IconChoice {
        value: true,
        label: "右对齐",
        icon: IconName::AlignEnd,
    },
];
const MODES: [IconChoice<bool>; 2] = [
    IconChoice {
        value: false,
        label: "目录",
        icon: IconName::DocumentOutline,
    },
    IconChoice {
        value: true,
        label: "正文",
        icon: IconName::BookOpen,
    },
];
const PAPER: [Swatch; 4] = [
    Swatch {
        name: "黛蓝",
        rgb: 0x294359,
    },
    Swatch {
        name: "松绿",
        rgb: 0x205349,
    },
    Swatch {
        name: "紫檀",
        rgb: 0x594465,
    },
    Swatch {
        name: "深灰",
        rgb: 0x30343d,
    },
];
const HIGHLIGHT: [Swatch; 4] = [
    Swatch {
        name: "鹅黄",
        rgb: 0xffedbe,
    },
    Swatch {
        name: "浅碧",
        rgb: 0xc7f3e1,
    },
    Swatch {
        name: "淡紫",
        rgb: 0xe6dbff,
    },
    Swatch {
        name: "浅粉",
        rgb: 0xffd7df,
    },
];

impl Guide {
    pub(in crate::docs) fn stepper_variants(
        &self,
        layout: Layout,
        cx: &Context<Self>,
    ) -> [Story; 2] {
        let more = &self.samples.more;
        let copies = stepper(
            "copies",
            more.copies,
            1..=3,
            t("份"),
            layout.tools(),
            cx.listener(|g, n, _, cx| {
                g.samples.more.copies = *n;
                cx.notify();
            }),
        );
        let margin = stepper(
            "margin",
            more.margin,
            0..=24,
            "px",
            layout.tools(),
            cx.listener(|g, n, _, cx| {
                g.samples.more.margin = *n;
                cx.notify();
            }),
        );
        [
            Story {
                title: "上下限",
                tip: "打印份数限制为 1 到 3。到达边界后，对应的按钮停止响应。",
                code: r#"stepper("copies", self.copies, 1..=3, "份", tools, set_copies)"#,
                preview: stack()
                    .child(copies)
                    .child(fill(t("共 {} 页"), &[&(more.copies * 8)]))
                    .into_any_element(),
                reset: |g, _, _| g.samples.more.copies = 1,
            },
            Story {
                title: "间距单位",
                tip: "每次改变一个像素。把数值调到 0 可以消除两个色块之间的间距。",
                code: r#"stepper("margin", self.margin, 0..=24, "px", tools, set_margin)"#,
                preview: stack()
                    .child(margin)
                    .child(
                        div()
                            .flex()
                            .gap(px(f32::from(more.margin)))
                            .children([layout.colors.accent, layout.colors.muted].map(|color| {
                                div().rounded(px(4.)).w(px(64.)).h(px(18.)).bg(color)
                            })),
                    )
                    .into_any_element(),
                reset: |g, _, _| g.samples.more.margin = 12,
            },
        ]
    }

    pub(in crate::docs) fn icon_variants(&self, layout: Layout, cx: &Context<Self>) -> [Story; 2] {
        let more = &self.samples.more;
        let direction = named(DIRECTION);
        let pair = icon_choices(
            "direction",
            &direction,
            more.direction,
            layout.tools(),
            cx.listener(|g, on, _, cx| {
                g.samples.more.direction = *on;
                cx.notify();
            }),
        );
        let modes = named(MODES);
        let mode = icon_choices(
            "views",
            &modes,
            more.layout,
            layout.tools(),
            cx.listener(|g, on, _, cx| {
                g.samples.more.layout = *on;
                cx.notify();
            }),
        );
        [
            Story {
                title: "紧凑排列",
                tip: "布尔值也可以表示一对互斥选项。悬停按钮查看图标名称。",
                code: r#"icon_choices("direction", &DIRECTION, self.right, tools, set_direction)"#,
                preview: div()
                    .flex()
                    .gap(px(16.))
                    .items_center()
                    .child(pair)
                    .child(if more.direction {
                        t("右对齐")
                    } else {
                        t("左对齐")
                    })
                    .into_any_element(),
                reset: |g, _, _| g.samples.more.direction = false,
            },
            Story {
                title: "切换视图",
                tip: "用同一个值决定选中图标与下方内容。重复点击当前图标不会清空选择。",
                code: r#"icon_choices("views", &MODES, self.reading, tools, change_view)"#,
                preview: stack()
                    .child(mode)
                    .child(if more.layout {
                        t("河面泛起一层薄雾。")
                    } else {
                        t("序言　　河岸　　石桥")
                    })
                    .into_any_element(),
                reset: |g, _, _| g.samples.more.layout = false,
            },
        ]
    }

    pub(in crate::docs) fn color_variants(&self, layout: Layout, cx: &Context<Self>) -> [Story; 2] {
        let more = &self.samples.more;
        let paper = swatches(
            "paper",
            &named(PAPER),
            more.paper,
            layout.tools(),
            cx.listener(|g, n, _, cx| {
                g.samples.more.paper = *n;
                cx.notify();
            }),
        );
        let marker = swatches(
            "highlight",
            &named(HIGHLIGHT),
            more.highlight,
            layout.tools(),
            cx.listener(|g, n, _, cx| {
                g.samples.more.highlight = *n;
                cx.notify();
            }),
        );
        [
            Story {
                title: "自定义背景色",
                tip: "为每个色值提供名称，图标悬停和辅助功能会使用它。背景与正文墨色分别保存。",
                code: r#"swatches("paper", &PAPER, self.background, tools, set_background)"#,
                preview: stack()
                    .child(paper)
                    .child(
                        div()
                            .w_full()
                            .text_center()
                            .rounded(px(6.))
                            .p(px(12.))
                            .bg(rgb(more.paper))
                            .text_color(rgb(0xffffff))
                            .child(t("雨后的石桥")),
                    )
                    .into_any_element(),
                reset: |g, _, _| g.samples.more.paper = 0x294359,
            },
            Story {
                title: "浅色高亮",
                tip: "色板用选中环标记当前值。即使白色勾号和颜色接近，也能辨认当前项。",
                code: r#"swatches("highlight", &HIGHLIGHT, self.marker, tools, set_marker)"#,
                preview: stack()
                    .child(marker)
                    .child(
                        div()
                            .font_weight(quirekit_ui::MEDIUM)
                            .px(px(6.))
                            .rounded(px(3.))
                            .bg(rgb(more.highlight))
                            .text_color(rgb(0x121c2c))
                            .child(t("平江路的清晨")),
                    )
                    .into_any_element(),
                reset: |g, _, _| g.samples.more.highlight = 0xffedbe,
            },
        ]
    }
}
