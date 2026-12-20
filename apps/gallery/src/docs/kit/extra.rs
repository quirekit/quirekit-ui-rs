//! Further looks of the controls that already have their own pages.
use super::state::{flag, index};
use super::*;
use crate::words::t;
use quirekit_ui::{
    ButtonKind, ButtonLook, Choice, ControlSize, IconName, InputLook, SegmentShape, Tone,
};

const SIZES: [(ControlSize, &str); 5] = [
    (ControlSize::Xs, "特小"),
    (ControlSize::Sm, "小"),
    (ControlSize::Md, "默认"),
    (ControlSize::Lg, "大"),
    (ControlSize::Xl, "特大"),
];

impl Guide {
    pub(in crate::docs) fn further(&self, layout: Layout, cx: &Context<Self>) -> Vec<Story> {
        match self.current.demo {
            Demo::Button => self.button_looks(layout),
            Demo::Input => self.input_looks(layout),
            Demo::Switch => self.switch_looks(layout, cx),
            Demo::Segmented => self.segment_looks(layout, cx),
            Demo::RadioGroup => self.radio_looks(layout, cx),
            _ => Vec::new(),
        }
    }

    fn button_looks(&self, layout: Layout) -> Vec<Story> {
        let ui = layout.ui;
        let looks = [
            (t("实底"), ButtonLook::Solid),
            (t("浮起"), ButtonLook::Raised),
            (t("描边"), ButtonLook::Outline),
            (t("浅底"), ButtonLook::Soft),
            (t("透明"), ButtonLook::Ghost),
            (t("文字"), ButtonLook::Text),
        ];
        let tones = [Tone::Neutral, Tone::Primary, Tone::Success, Tone::Danger];
        vec![
            story(
                "外观与颜色",
                "外观决定轻重，颜色决定含义，两者可以任意组合。",
                "ui.button(\"publish\", \"发布\", ButtonKind::Primary)\n    .look(ButtonLook::Raised).tone(Tone::Success)",
                column(10.).children(tones.into_iter().enumerate().map(|(line, tone)| {
                    row(8.).children(looks.into_iter().enumerate().map(|(at, (name, look))| {
                        ui.button(("look", line * 10 + at), name, ButtonKind::Neutral)
                            .look(look)
                            .tone(tone)
                    }))
                })),
                keep,
            ),
            story(
                "五档尺寸",
                "用 ui.sized 设置一次，后面创建的所有控件都会使用这个尺寸。",
                "let ui = ui.sized(ControlSize::Lg);\nui.button(\"save\", \"保存\", ButtonKind::Primary)",
                row(10.).children(SIZES.into_iter().enumerate().map(|(at, (size, name))| {
                    ui.sized(size)
                        .button(("size", at), t(name), ButtonKind::Primary)
                })),
                keep,
            ),
            story(
                "按钮组与尾部图标",
                "相关操作连在一起，中间的按钮不显示圆角。",
                "ui.button_group(\"history\", \"历史\", [undo, redo])\nui.button(\"open\", \"在浏览器中打开\", ButtonKind::Neutral)\n    .trailing(IconName::ExternalLink)",
                row(16.)
                    .child(
                        ui.button_group(
                            "button-group",
                            t("编辑历史"),
                            [(t("撤销"), IconName::Undo), (t("重做"), IconName::Redo)]
                                .into_iter()
                                .enumerate()
                                .map(|(at, (name, icon))| {
                                    ui.button(("history", at), name, ButtonKind::Neutral)
                                        .look(ButtonLook::Raised)
                                        .icon(icon)
                                })
                                .collect::<Vec<_>>(),
                        ),
                    )
                    .child(
                        ui.button("button-trailing", t("在浏览器中打开"), ButtonKind::Neutral)
                            .trailing(IconName::ExternalLink),
                    ),
                keep,
            ),
        ]
    }

    fn input_looks(&self, layout: Layout) -> Vec<Story> {
        let ui = layout.ui;
        let kit = &self.samples.kit;
        vec![
            story(
                "外观、前缀与后缀",
                "描边用于表单，浅底用于工具栏，无边框用于面板内的搜索。",
                "ui.input(\"site\", \"网址\", &self.site)\n    .look(InputLook::Outline).prefix(\"https://\").suffix(\".com\")",
                column(10.)
                    .max_w(WIDE)
                    .child(
                        ui.input("look-outline", t("名称"), &kit.looks[0])
                            .look(InputLook::Outline)
                            .prefix(t("标题")),
                    )
                    .child(
                        ui.input("look-soft", t("名称"), &kit.looks[1])
                            .look(InputLook::Soft)
                            .icon(IconName::FileText),
                    )
                    .child(
                        ui.input("look-plain", t("名称"), &kit.looks[2])
                            .look(InputLook::Plain)
                            .suffix(t("可编辑")),
                    ),
                keep,
            ),
            story(
                "多行输入",
                "按回车换行，内容超出行数后滚动。",
                "let memo = cx.new(|cx| TextareaState::new(window, cx));\nui.textarea(\"memo\", \"备注\", &memo, 3)",
                div()
                    .w_full()
                    .max_w(WIDE)
                    .child(ui.textarea("memo", t("备注"), &kit.memo, 3)),
                |g, window, cx| {
                    let memo = g.samples.kit.memo.clone();
                    memo.update(cx, |memo, cx| {
                        memo.set_value(t("清晨的河道很安静，适合慢慢走。"), window, cx);
                    });
                },
            ),
        ]
    }

    fn switch_looks(&self, layout: Layout, cx: &Context<Self>) -> Vec<Story> {
        let ui = layout.ui;
        let on = self.samples.kit.is("switch.on", true);
        vec![story(
            "说明、大尺寸与只读",
            "说明文字属于开关，点击也会切换。只读开关保留颜色，但不响应点击。",
            "ui.switch(\"backup\", \"每日备份\", self.backup, change)\n    .description(\"在夜间自动运行\")",
            column(14.)
                .max_w(WIDE)
                .child(
                    ui.switch("switch-note", t("每日备份"), on, flag(cx, "switch.on"))
                        .description(t("在夜间自动运行")),
                )
                .child(ui.sized(ControlSize::Lg).switch(
                    "switch-large",
                    t("大尺寸"),
                    on,
                    flag(cx, "switch.on"),
                ))
                .child(
                    ui.switch("switch-read", t("由管理员开启"), true, |_, _, _| {})
                        .read_only(true),
                ),
            |g, _, _| g.samples.kit.clear("switch."),
        )]
    }

    fn segment_looks(&self, layout: Layout, cx: &Context<Self>) -> Vec<Story> {
        let ui = layout.ui;
        let at = self.samples.kit.index("segments.at", 0);
        let choices = |slot: usize| {
            [
                (t("列表"), IconName::LayoutList),
                (t("网格"), IconName::LayoutGrid),
                (t("看板"), IconName::Columns2),
            ]
            .into_iter()
            .enumerate()
            .map(move |(at, (name, icon))| {
                Choice::new(("shape", slot * 10 + at), at, name).icon(icon)
            })
        };
        let group = |slot: usize| {
            ui.segmented(
                ("segments", slot),
                t("视图"),
                choices(slot),
                &at,
                index(cx, "segments.at"),
            )
        };
        vec![
            story(
                "图标与圆角",
                "三组共用同一个值。只显示图标时，文字改为悬停提示。",
                "ui.segmented(\"view\", \"视图\", choices, &self.view, change)\n    .shape(SegmentShape::Pill)",
                column(12.)
                    .items_center()
                    .child(group(1))
                    .child(group(2).shape(SegmentShape::Pill))
                    .child(group(3).icons_only()),
                |g, _, _| g.samples.kit.clear("segments."),
            ),
            story(
                "纵向排列",
                "适合放在窄侧栏中。",
                "ui.segmented(id, label, choices, &current, change).vertical()",
                div().w(px(140.)).child(group(4).vertical()),
                |g, _, _| g.samples.kit.clear("segments."),
            ),
        ]
    }

    fn radio_looks(&self, layout: Layout, cx: &Context<Self>) -> Vec<Story> {
        let ui = layout.ui;
        let at = self.samples.kit.index("radio.at", 0);
        let plans = [
            (t("标准"), t("适合日常文档"), "plan-standard"),
            (t("高清"), t("图片保留原始分辨率"), "plan-high"),
        ];
        vec![story(
            "带说明的选项",
            "说明文字属于选项，点击也会选中。",
            "Choice::new(\"high\", 1, \"高清\").description(\"图片保留原始分辨率\")",
            div().w_full().max_w(px(260.)).child(
                ui.radio_group(
                    "radio-notes",
                    t("导出质量"),
                    plans
                        .into_iter()
                        .enumerate()
                        .map(|(at, (name, note, id))| Choice::new(id, at, name).description(note)),
                    &at,
                    index(cx, "radio.at"),
                )
                .vertical(),
            ),
            |g, _, _| g.samples.kit.clear("radio."),
        )]
    }
}
