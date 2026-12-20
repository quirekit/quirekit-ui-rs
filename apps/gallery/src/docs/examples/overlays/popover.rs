use super::{Guide, Layout, Story, note, stack};
use crate::INKS;
use crate::words::{fill, named, t};
use gpui_kit::{Anchor, AnyElement, Context, div, prelude::*, px, rgb};
use quirekit_ui::{ButtonKind, Choice, IconName, swatches};

impl Guide {
    pub(in crate::docs::examples) fn page_options(
        &self,
        layout: Layout,
        cx: &Context<Self>,
    ) -> AnyElement {
        let over = &self.samples.over;
        let ui = layout.ui;
        let trigger = ui
            .button("demo-page", t("页面设置"), ButtonKind::Neutral)
            .icon(IconName::SlidersHorizontal);
        let direction = ui
            .segmented(
                "demo-direction",
                t("纸张方向"),
                [
                    Choice::new("demo-portrait", false, t("纵向")),
                    Choice::new("demo-landscape", true, t("横向")),
                ],
                &over.landscape,
                cx.listener(|this, value, _, cx| {
                    this.samples.over.landscape = *value;
                    cx.notify();
                }),
            )
            .w_full();
        let columns = ui.select(
            "demo-columns",
            t("分栏"),
            [
                Choice::new("columns-1", 1, t("一栏")),
                Choice::new("columns-2", 2, t("两栏")),
                Choice::new("columns-3", 3, t("三栏")),
            ],
            &over.columns,
            cx.listener(|this, value, _, cx| {
                this.samples.over.columns = *value;
                cx.notify();
            }),
        );
        let number = ui.switch(
            "demo-page-number",
            t("显示页码"),
            over.page_number,
            cx.listener(|this, on, _, cx| {
                this.samples.over.page_number = *on;
                cx.notify();
            }),
        );
        let summary = fill(
            t("{}，{} 栏，{}"),
            &[
                &if over.landscape {
                    t("横向")
                } else {
                    t("纵向")
                },
                &over.columns,
                &if over.page_number {
                    t("显示页码")
                } else {
                    t("隐藏页码")
                },
            ],
        );
        stack()
            .child(
                ui.popover("demo-popover", trigger)
                    .title(t("页面设置"))
                    .description(t("修改会立即应用到当前文档。"))
                    .child(direction)
                    .child(columns)
                    .child(number),
            )
            .child(note(layout, summary))
            .into_any_element()
    }

    pub(in crate::docs::examples) fn popover_variants(
        &self,
        layout: Layout,
        cx: &Context<Self>,
    ) -> [Story; 2] {
        let over = &self.samples.over;
        let ui = layout.ui;
        let hint = ui
            .popover(
                "new-feature",
                ui.button("open-feature", t("了解目录"), ButtonKind::Ghost),
            )
            .open(over.guide_open)
            .on_open_change(cx.listener(|this, open, _, cx| {
                this.samples.over.guide_open = *open;
                cx.notify();
            }))
            .title(t("自动生成目录"))
            .width(260.)
            .child(
                div()
                    .text_size(px(13.))
                    .line_height(px(21.))
                    .child(t("为段落设置标题样式后，目录会自动收集并更新页码。")),
            )
            .child(
                div().flex().justify_end().child(
                    ui.button("finish-feature", t("知道了"), ButtonKind::Primary)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.samples.over.guide_open = false;
                            cx.notify();
                        })),
                ),
            );
        let trigger = ui
            .button("open-ink", t("文字颜色"), ButtonKind::Neutral)
            .caret();
        let ink = ui
            .popover("ink-popover", trigger)
            .anchor(Anchor::TopRight)
            .width(if layout.narrow { 296. } else { 224. })
            .open(over.ink_open)
            .on_open_change(cx.listener(|this, open, _, cx| {
                this.samples.over.ink_open = *open;
                cx.notify();
            }))
            .child(swatches(
                "popover-ink",
                &named(INKS),
                over.ink,
                layout.tools(),
                cx.listener(|this, value, _, cx| {
                    this.samples.over.ink = *value;
                    this.samples.over.ink_open = false;
                    cx.notify();
                }),
            ));
        [
            Story {
                title: "由宿主控制",
                tip: "显示状态保存在宿主中，完成操作后可以主动收起面板。",
                code: r#"ui.popover("guide", trigger)
    .title("自动生成目录")
    .open(self.guide_open)
    .on_open_change(cx.listener(|this, open, _, cx| {
        this.guide_open = *open;
        cx.notify();
    }))
    .child(body)"#,
                preview: hint.into_any_element(),
                reset: |g, _, _| g.samples.over.guide_open = false,
            },
            Story {
                title: "右侧对齐与选择后关闭",
                tip: "面板右边缘与按钮对齐。选定颜色后自动收起。",
                code: r#"ui.popover("ink", trigger)
    .anchor(Anchor::TopRight)
    .width(224.)
    .open(self.ink_open)
    .on_open_change(set_open)
    .child(swatches("colors", &INKS, self.ink, tools, choose))"#,
                preview: stack()
                    .child(ink)
                    .child(
                        div()
                            .px(px(12.))
                            .py(px(6.))
                            .rounded(px(5.))
                            .bg(rgb(0xffffff))
                            .text_color(rgb(over.ink))
                            .child(t("石桥边的清晨")),
                    )
                    .into_any_element(),
                reset: |g, _, _| {
                    g.samples.over.ink = INKS[1].rgb;
                    g.samples.over.ink_open = false;
                },
            },
        ]
    }
}
