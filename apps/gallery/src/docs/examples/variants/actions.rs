use super::{Guide, Layout, Story, stack};
use crate::words::{fill, t};
use gpui_kit::{Context, div, prelude::*, px};
use quirekit_ui::{ButtonKind, IconName, toggle_button, tool_button};

impl Guide {
    pub(in crate::docs) fn button_variants(
        &self,
        layout: Layout,
        cx: &Context<Self>,
    ) -> [Story; 2] {
        let more = &self.samples.more;
        let ui = layout.ui;
        let saved = more.saved;
        let busy = more.busy;
        let save = ui
            .button(
                "save-copy",
                if saved {
                    t("已保存副本")
                } else {
                    t("保存副本")
                },
                ButtonKind::Primary,
            )
            .icon(if saved {
                IconName::Check
            } else {
                IconName::Copy
            })
            .w_full()
            .disabled(saved)
            .on_click(cx.listener(|this, _, _, cx| {
                this.samples.more.saved = true;
                cx.notify();
            }));
        let pending = ui
            .button(
                "submit-job",
                if busy { t("提交中") } else { t("提交") },
                ButtonKind::Primary,
            )
            .w(px(100.))
            .loading(busy)
            .on_click(cx.listener(|this, _, _, cx| {
                this.samples.more.busy = true;
                cx.notify();
            }));
        let done = ui
            .button("finish-job", t("完成任务"), ButtonKind::Neutral)
            .disabled(!busy)
            .on_click(cx.listener(|this, _, _, cx| {
                this.samples.more.busy = false;
                cx.notify();
            }));
        [
            Story {
                title: "图标与通栏按钮",
                tip: "点击保存后，图标和文字同步更新，按钮进入禁用状态。重置后可再次操作。",
                code: r#"ui.button("save", "保存副本", ButtonKind::Primary)
    .icon(IconName::Copy).w_full()
    .disabled(self.saved)
    .on_click(cx.listener(|this, _, _, cx| {
        this.saved = true;
        cx.notify();
    }))"#,
                preview: stack().child(save).into_any_element(),
                reset: |g, _, _| g.samples.more.saved = false,
            },
            Story {
                title: "加载与防重复提交",
                tip: "点击提交模拟等待，再点完成任务。加载时仍保留按钮的位置。",
                code: r#"let label = if self.busy { "提交中" } else { "提交" };
ui.button("submit", label, ButtonKind::Primary)
    .w(px(100.)).loading(self.busy)
    .on_click(cx.listener(|this, _, _, cx| {
        this.busy = true;
        cx.notify();
    }))"#,
                preview: div()
                    .flex()
                    .gap(px(10.))
                    .child(pending)
                    .child(done)
                    .into_any_element(),
                reset: |g, _, _| g.samples.more.busy = false,
            },
        ]
    }

    pub(in crate::docs) fn tool_variants(&self, layout: Layout, cx: &Context<Self>) -> [Story; 2] {
        let size = layout.tools().target();
        let pages = self.samples.more.pages;
        let expanded = self.samples.more.expanded;
        let actions = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                tool_button("remove-sheet", t("移除一页"), IconName::Minus)
                    .size(size)
                    .disabled(pages == 1)
                    .on_click(cx.listener(|g, _, _, cx| {
                        g.samples.more.pages -= 1;
                        cx.notify();
                    })),
            )
            .child(fill(t("共 {} 页"), &[&pages]))
            .child(
                tool_button("add-sheet", t("添加一页"), IconName::Plus)
                    .size(size)
                    .disabled(pages == 5)
                    .on_click(cx.listener(|g, _, _, cx| {
                        g.samples.more.pages += 1;
                        cx.notify();
                    })),
            );
        let directory = tool_button("show-contents", t("切换目录"), IconName::DocumentOutline)
            .h(size)
            .label(if expanded {
                t("收起目录")
            } else {
                t("展开目录")
            })
            .toggled(expanded)
            .on_click(cx.listener(|g, _, _, cx| {
                g.samples.more.expanded = !g.samples.more.expanded;
                cx.notify();
            }));
        [
            Story {
                title: "成组操作与禁用",
                tip: "页数范围为 1 至 5。达到限制后，只有对应方向的图标会禁用。",
                code: r#"tool_button("add", "添加一页", IconName::Plus)
    .disabled(self.pages == 5)
    .on_click(cx.listener(|this, _, _, cx| {
        this.pages += 1;
        cx.notify();
    }))"#,
                preview: actions.into_any_element(),
                reset: |g, _, _| g.samples.more.pages = 1,
            },
            Story {
                title: "图标配文字",
                tip: "不常用的图标可以搭配可见文字，悬停仍会显示提示。",
                code: r#"tool_button("contents", "切换目录", IconName::DocumentOutline)
    .label("展开目录").toggled(self.expanded)
    .on_click(toggle_contents)"#,
                preview: stack()
                    .child(directory)
                    .when(expanded, |s| s.child(t("序言　　平江路　　石桥")))
                    .into_any_element(),
                reset: |g, _, _| g.samples.more.expanded = false,
            },
        ]
    }

    pub(in crate::docs) fn toggle_variants(
        &self,
        layout: Layout,
        cx: &Context<Self>,
    ) -> [Story; 2] {
        let more = &self.samples.more;
        let pressed = more.show_marks;
        let show = toggle_button(
            "show-marks",
            t("显示列表"),
            IconName::DocumentOutline,
            pressed,
            layout.tools(),
        )
        .on_click(cx.listener(|g, _, _, cx| {
            g.samples.more.show_marks = !g.samples.more.show_marks;
            cx.notify();
        }));
        let lock = layout.ui.switch(
            "lock-bold",
            t("锁定格式"),
            more.locked,
            cx.listener(|g, on, _, cx| {
                g.samples.more.locked = *on;
                cx.notify();
            }),
        );
        let bold = toggle_button(
            "locked-bold",
            t("加粗"),
            IconName::Bold,
            more.locked_bold,
            layout.tools(),
        )
        .disabled(more.locked)
        .on_click(cx.listener(|g, _, _, cx| {
            g.samples.more.locked_bold = !g.samples.more.locked_bold;
            cx.notify();
        }));
        [
            Story {
                title: "独立切换",
                tip: "点击列表图标切换预览。再次点击同一图标即可关闭。",
                code: r#"toggle_button("list", "显示列表", IconName::DocumentOutline, self.list, tools)
    .on_click(toggle_list)"#,
                preview: stack()
                    .child(show)
                    .child(if pressed {
                        t("• 河岸\n• 石桥")
                    } else {
                        t("河岸\n石桥")
                    })
                    .into_any_element(),
                reset: |g, _, _| g.samples.more.show_marks = false,
            },
            Story {
                title: "锁定已选状态",
                tip: "关闭锁定后可切换加粗。再次锁定会保留当前格式。",
                code: r#"toggle_button("bold", "加粗", IconName::Bold, self.bold, tools)
    .disabled(self.locked).on_click(toggle_bold)"#,
                preview: stack()
                    .child(lock)
                    .child(div().flex().items_center().gap(px(10.)).child(bold).child(
                        if more.locked_bold {
                            t("已加粗")
                        } else {
                            t("常规")
                        },
                    ))
                    .into_any_element(),
                reset: |g, _, _| {
                    g.samples.more.locked = true;
                    g.samples.more.locked_bold = true;
                },
            },
        ]
    }
}
