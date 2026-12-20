use super::{Guide, Layout, Story, stack};
use crate::words::t;
use gpui_kit::{Context, prelude::*};
use quirekit_ui::Choice;

impl Guide {
    pub(in crate::docs) fn radio_variants(&self, layout: Layout, cx: &Context<Self>) -> [Story; 2] {
        let more = &self.samples.more;
        let ui = layout.ui;
        let radio = ui
            .radio_group(
                "permission",
                t("共享权限"),
                [
                    Choice::new("can-view", Some(0), t("查看")),
                    Choice::new("can-edit", Some(1), t("编辑")),
                ],
                &more.mode,
                cx.listener(|g, mode, _, cx| {
                    g.samples.more.mode = *mode;
                    cx.notify();
                }),
            )
            .justify_center();
        let initial = stack().child(radio).child(match more.mode {
            None => t("尚未选择权限"),
            Some(0) => t("可以阅读文档"),
            Some(_) => t("可以修改文档"),
        });
        let formats = ui
            .radio_group(
                "file-type",
                t("导出格式"),
                [
                    Choice::new("docx", 0, t("Word 文档")),
                    Choice::new("pdf", 1, t("PDF 文件")),
                    Choice::new("txt", 2, t("纯文本")),
                ],
                &more.format,
                cx.listener(|g, n, _, cx| {
                    g.samples.more.format = *n;
                    cx.notify();
                }),
            )
            .justify_center();
        [
            Story {
                title: "无初始选项",
                tip: "传入可选值，初次打开时不预选。选择后始终保留一项，可用重置回到空状态。",
                code: r#"ui.radio_group("permission", "共享权限", [
    Choice::new("view", Some(0), "查看"),
    Choice::new("edit", Some(1), "编辑"),
], &self.permission, on_change)"#,
                preview: initial.into_any_element(),
                reset: |g, _, _| g.samples.more.mode = None,
            },
            Story {
                title: "不同长度的标签",
                tip: "标签按内容排布。缩窄窗口时选项可以换行，焦点仍按原顺序移动。",
                code: r#"ui.radio_group("format", "导出格式", [
    Choice::new("docx", 0, "Word 文档"),
    Choice::new("pdf", 1, "PDF 文件"),
    Choice::new("txt", 2, "纯文本"),
], &self.format, on_change)"#,
                preview: stack()
                    .child(formats)
                    .child([t("游记.docx"), t("游记.pdf"), t("游记.txt")][more.format])
                    .into_any_element(),
                reset: |g, _, _| g.samples.more.format = 1,
            },
        ]
    }

    pub(in crate::docs) fn segment_variants(
        &self,
        layout: Layout,
        cx: &Context<Self>,
    ) -> [Story; 2] {
        let more = &self.samples.more;
        let ui = layout.ui;
        let full = ui
            .segmented(
                "period",
                t("统计周期"),
                [
                    Choice::new("weekly", 0, t("本周")),
                    Choice::new("monthly", 1, t("本月")),
                    Choice::new("yearly", 2, t("全年")),
                ],
                &more.period,
                cx.listener(|g, n, _, cx| {
                    g.samples.more.period = *n;
                    cx.notify();
                }),
            )
            .w_full();
        let modes = ui
            .segmented(
                "mode",
                t("显示方式"),
                [
                    Choice::new("reading", 0, t("阅读")),
                    Choice::new("review", 1, t("审阅")).disabled(true),
                    Choice::new("editing", 2, t("编辑")),
                ],
                &more.view,
                cx.listener(|g, n, _, cx| {
                    g.samples.more.view = *n;
                    cx.notify();
                }),
            )
            .self_center();
        [
            Story {
                title: "填满容器",
                tip: "设置 .w_full() 后各项平均分配可用宽度，适合固定宽度的侧栏。",
                code: r#"ui.segmented("period", "统计周期", [
    Choice::new("week", 0, "本周"),
    Choice::new("month", 1, "本月"),
    Choice::new("year", 2, "全年"),
], &self.period, set_period).w_full()"#,
                preview: stack()
                    .child(full)
                    .child(
                        [t("本周新增 3 篇"), t("本月新增 12 篇"), t("全年新增 76 篇")][more.period],
                    )
                    .into_any_element(),
                reset: |g, _, _| g.samples.more.period = 0,
            },
            Story {
                title: "跳过禁用项",
                tip: "审阅暂不可用。点击或用左右方向键在阅读和编辑之间切换。",
                code: r#"ui.segmented("mode", "显示方式", [
    Choice::new("read", 0, "阅读"),
    Choice::new("review", 1, "审阅").disabled(true),
    Choice::new("edit", 2, "编辑"),
], &self.view, set_view)"#,
                preview: modes.into_any_element(),
                reset: |g, _, _| g.samples.more.view = 0,
            },
        ]
    }
}
