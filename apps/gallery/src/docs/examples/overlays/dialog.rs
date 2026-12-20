use super::{Guide, Layout, Story, note, run, stack};
use crate::words::{fill, t};
use gpui_kit::{AnyElement, Context, Focusable, Window, prelude::*};
use quirekit_ui::{ButtonKind, DialogSize};

impl Guide {
    fn start_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let over = &mut self.samples.over;
        let title = over.title.clone();
        over.name.update(cx, |input, cx| {
            input.set_value(title, window, cx);
            input.select_all(window, cx);
        });
        over.renaming = true;
    }

    fn finish_rename(&mut self, cx: &mut Context<Self>) {
        let over = &mut self.samples.over;
        let name = over.name.read(cx).value();
        if !name.trim().is_empty() {
            over.title = name;
            over.renaming = false;
        }
    }

    pub(in crate::docs::examples) fn rename(
        &self,
        layout: Layout,
        cx: &Context<Self>,
    ) -> AnyElement {
        let over = &self.samples.over;
        let ui = layout.ui;
        let empty = over.name.read(cx).value().trim().is_empty();
        let dialog = ui
            .dialog(
                "demo-dialog",
                t("重命名文档"),
                over.renaming,
                run(cx, |this, _, _| this.samples.over.renaming = false),
            )
            .size(DialogSize::Mini)
            .initial_focus(&over.name.focus_handle(cx))
            .on_confirm(run(cx, |this, _, cx| this.finish_rename(cx)))
            .child(
                ui.input("demo-name", t("文档名称"), &over.name)
                    .clearable(true),
            )
            .action(
                ui.button("demo-dialog-cancel", t("取消"), ButtonKind::Neutral)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.samples.over.renaming = false;
                        cx.notify();
                    })),
            )
            .action(
                ui.button("demo-dialog-save", t("保存"), ButtonKind::Primary)
                    .disabled(empty)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.finish_rename(cx);
                        cx.notify();
                    })),
            );
        stack()
            .child(
                ui.button("demo-dialog-open", t("重命名"), ButtonKind::Neutral)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.start_rename(window, cx);
                        cx.notify();
                    })),
            )
            .child(note(layout, fill(t("当前名称　{}"), &[&over.title])))
            .child(dialog)
            .into_any_element()
    }

    pub(in crate::docs::examples) fn dialog_variants(
        &self,
        layout: Layout,
        cx: &Context<Self>,
    ) -> [Story; 2] {
        let over = &self.samples.over;
        let ui = layout.ui;
        let confirm = ui
            .dialog(
                "remove-dialog",
                t("移到回收站？"),
                over.confirming,
                run(cx, |this, _, _| this.samples.over.confirming = false),
            )
            .size(DialogSize::Mini)
            .persistent(true)
            .description(t("《苏州游记》会保留 30 天，期间可以随时恢复。"))
            .action(
                ui.button("remove-cancel", t("取消"), ButtonKind::Neutral)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.samples.over.confirming = false;
                        cx.notify();
                    })),
            )
            .action(
                ui.button("remove-confirm", t("移到回收站"), ButtonKind::Danger)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.samples.over.confirming = false;
                        this.samples.over.removed = true;
                        cx.notify();
                    })),
            );
        let remove = ui
            .button(
                "open-remove",
                if over.removed {
                    t("已移到回收站")
                } else {
                    t("删除文档")
                },
                ButtonKind::Neutral,
            )
            .disabled(over.removed)
            .on_click(cx.listener(|this, _, _, cx| {
                this.samples.over.confirming = true;
                cx.notify();
            }));
        let notes = [
            t("第一天从平江路北口进入，沿河向南步行约一小时。"),
            t("途中经过五座石桥，河道两侧都能通行。"),
            t("中午在茶馆休息，听一段评弹。"),
            t("下午参观拙政园，建议提前预约入园时间。"),
            t("傍晚前往山塘街，灯光在天黑后亮起。"),
            t("第二天上午游览虎丘，塔身略有倾斜，可以绕塔一周。"),
            t("午后返回古城，在观前街挑选伴手礼。"),
            t("雨天路面较滑，请选择防滑的鞋子。"),
        ];
        let long = ui
            .dialog(
                "read-dialog",
                t("步行路线"),
                over.reading,
                run(cx, |this, _, _| this.samples.over.reading = false),
            )
            .description(t("两日行程，全程约 14 公里。"))
            .children(
                (0..3)
                    .flat_map(|_| notes)
                    .map(|text| gpui_kit::div().pb(gpui_kit::px(12.)).child(text)),
            )
            .action(
                ui.button("read-done", t("完成"), ButtonKind::Primary)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.samples.over.reading = false;
                        cx.notify();
                    })),
            );
        [
            Story {
                title: "确认危险操作",
                tip: "点击外部不会关闭，需要明确选择。按 Esc 等同于取消。",
                code: r#"ui.dialog("remove", "移到回收站？", self.confirming, cancel)
    .size(DialogSize::Mini)
    .persistent(true)
    .description("文档会保留 30 天，期间可以随时恢复。")
    .action(cancel_button)
    .action(ui.button("confirm", "移到回收站", ButtonKind::Danger)
        .on_click(remove))"#,
                preview: stack().child(remove).child(confirm).into_any_element(),
                reset: |g, _, _| {
                    g.samples.over.confirming = false;
                    g.samples.over.removed = false;
                },
            },
            Story {
                title: "较长的内容",
                tip: "正文单独滚动，标题和按钮始终可见。",
                code: r#"ui.dialog("route", "步行路线", self.reading, close)
    .description("两日行程，全程约 14 公里。")
    .children(paragraphs)
    .action(done_button)"#,
                preview: stack()
                    .child(
                        ui.button("open-reading", t("查看路线"), ButtonKind::Neutral)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.samples.over.reading = true;
                                cx.notify();
                            })),
                    )
                    .child(long)
                    .into_any_element(),
                reset: |g, _, _| g.samples.over.reading = false,
            },
        ]
    }
}
