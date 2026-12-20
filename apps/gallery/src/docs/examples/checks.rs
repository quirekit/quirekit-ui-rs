use super::{Guide, Layout};
use crate::words::t;
use gpui_kit::{AnyElement, Context, div, prelude::*, px};
use quirekit_ui::CheckboxState;

impl Guide {
    pub(in crate::docs) fn checkboxes(&self, layout: Layout, cx: &Context<Self>) -> AnyElement {
        use CheckboxState::{Checked, Indeterminate, Unchecked};
        let checks = self.samples.checks;
        let aggregate = match checks {
            [true, true] => Checked,
            [false, false] => Unchecked,
            _ => Indeterminate,
        };
        let ui = layout.ui;
        let items = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(16.))
            .child(
                ui.checkbox("demo-check", t("全选"), aggregate)
                    .on_change(cx.listener(|this, on, _, cx| {
                        this.samples.checks = [*on; 2];
                        cx.notify();
                    })),
            )
            .children(
                [("demo-header", t("页眉")), ("demo-footer", t("页脚"))]
                    .into_iter()
                    .enumerate()
                    .map(|(i, (id, label))| {
                        ui.checkbox(id, label, if checks[i] { Checked } else { Unchecked })
                            .on_change(cx.listener(move |this, on, _, cx| {
                                this.samples.checks[i] = *on;
                                cx.notify();
                            }))
                    }),
            )
            .child(
                ui.checkbox("demo-watermark", t("水印"), Unchecked)
                    .disabled(true),
            );
        let error = (aggregate == Unchecked).then(|| t("请至少选择一项").into());
        let agreed = self.samples.agreed;
        let agreement = ui
            .checkbox(
                "demo-agree",
                t("同意共享条款"),
                if agreed { Checked } else { Unchecked },
            )
            .description(if agreed {
                t("允许项目成员查看导出的文档。")
            } else {
                t("请先同意共享条款。")
            })
            .invalid(!agreed)
            .on_change(cx.listener(|this, checked, _, cx| {
                this.samples.agreed = *checked;
                cx.notify();
            }));
        div()
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(318.))
            .gap(px(16.))
            .child(
                ui.checkbox_group("export-fields", t("导出内容"), error)
                    .child(items),
            )
            .child(agreement)
            .into_any_element()
    }

    pub(in crate::docs) fn switches(&self, layout: Layout, cx: &Context<Self>) -> AnyElement {
        div()
            .w_full()
            .max_w(px(268.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(layout.ui.switch(
                "demo-switch",
                t("自动保存"),
                self.samples.autosave,
                cx.listener(|this, on, _, cx| {
                    this.samples.autosave = *on;
                    cx.notify();
                }),
            ))
            .child(
                layout
                    .ui
                    .switch(
                        "demo-remind",
                        t("显示保存提示"),
                        self.samples.remind,
                        cx.listener(|this, on, _, cx| {
                            this.samples.remind = *on;
                            cx.notify();
                        }),
                    )
                    .disabled(!self.samples.autosave),
            )
            .into_any_element()
    }
}
