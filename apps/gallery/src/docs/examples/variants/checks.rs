use super::{Guide, Layout, Story, stack};
use crate::words::t;
use gpui_kit::{Context, div, prelude::*, px};
use quirekit_ui::{
    CheckboxState::{Checked, Indeterminate, Unchecked},
    ControlSize, Controls,
};

impl Guide {
    pub(in crate::docs) fn checkbox_variants(
        &self,
        layout: Layout,
        cx: &Context<Self>,
    ) -> Vec<Story> {
        let more = &self.samples.more;
        let ui = layout.ui;
        let accept = ui
            .checkbox(
                "accept-terms",
                t("我已阅读使用说明"),
                if more.accept { Checked } else { Unchecked },
            )
            .invalid(!more.accept)
            .on_change(cx.listener(|g, on, _, cx| {
                g.samples.more.accept = *on;
                cx.notify();
            }));
        let enabled = ui.switch(
            "allow-edits",
            t("允许修改"),
            more.available,
            cx.listener(|g, on, _, cx| {
                g.samples.more.available = *on;
                cx.notify();
            }),
        );
        let options = div().flex().flex_wrap().gap_x(px(16.)).children(
            [
                (t("空白"), Unchecked),
                (t("选中"), Checked),
                (t("半选"), Indeterminate),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (label, initial))| {
                let state = more.checks[i].unwrap_or(initial);
                ui.checkbox(("status", i), label, state)
                    .disabled(!more.available)
                    .on_change(cx.listener(move |g, on, _, cx| {
                        g.samples.more.checks[i] = Some(if *on { Checked } else { Unchecked });
                        cx.notify();
                    }))
            }),
        );
        let sizes = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_center()
            .gap_x(px(16.))
            .children(
                [
                    (ControlSize::Xs, t("特小")),
                    (ControlSize::Sm, t("小")),
                    (ControlSize::Md, t("默认")),
                    (ControlSize::Lg, t("大")),
                    (ControlSize::Xl, t("特大")),
                ]
                .into_iter()
                .enumerate()
                .map(|(i, (size, label))| {
                    let state = if more.sized[i] { Checked } else { Unchecked };
                    ui.checkbox(("sized", i), label, state)
                        .size(size)
                        .on_change(cx.listener(move |g, on, _, cx| {
                            g.samples.more.sized[i] = *on;
                            cx.notify();
                        }))
                }),
            );
        vec![
            Story {
                title: "五档尺寸",
                tip: "方框、文字和行高一起变化。反复点击可以看到勾号淡入并放大。",
                code: r#"ui.checkbox("compact", "特小", state)
    .size(ControlSize::Xs)
    .on_change(set_compact)"#,
                preview: sizes.into_any_element(),
                reset: |g, _, _| g.samples.more.sized = [true; 5],
            },
            Story {
                title: "无说明的校验",
                tip: "没有辅助说明时，校验信息由标签的颜色表达。勾选后标签恢复常规颜色。",
                code: r#"ui.checkbox("accept", "我已阅读使用说明", state)
    .invalid(!self.accepted)
    .on_change(set_accepted)"#,
                preview: accept.into_any_element(),
                reset: |g, _, _| g.samples.more.accept = false,
            },
            Story {
                title: "禁用与三态",
                tip: "允许修改后可以逐一操作。半选项第一次激活会变为选中。",
                code: r#"ui.checkbox("summary", "半选", CheckboxState::Indeterminate)
    .disabled(!self.available)
    .on_change(update_all)"#,
                preview: stack().child(enabled).child(options).into_any_element(),
                reset: |g, _, _| {
                    g.samples.more.available = false;
                    g.samples.more.checks = [None; 3];
                },
            },
        ]
    }

    pub(in crate::docs) fn switch_variants(
        &self,
        layout: Layout,
        cx: &Context<Self>,
    ) -> [Story; 2] {
        let more = &self.samples.more;
        let ui = layout.ui;
        let sync = |ui: Controls, id, label| {
            ui.switch(
                id,
                label,
                more.synced,
                cx.listener(|g, on, _, cx| {
                    g.samples.more.synced = *on;
                    cx.notify();
                }),
            )
        };
        let sizes = stack()
            .child(sync(
                Controls::desktop(layout.colors),
                "sync-desktop",
                t("桌面　28 × 16"),
            ))
            .child(sync(
                Controls::touch(layout.colors),
                "sync-touch",
                t("触控　32 × 18"),
            ));
        let protected = stack()
            .child(ui.switch(
                "protect",
                t("锁定归档设置"),
                more.archive,
                cx.listener(|g, on, _, cx| {
                    g.samples.more.archive = *on;
                    cx.notify();
                }),
            ))
            .child(
                ui.switch(
                    "archive",
                    t("自动归档"),
                    more.auto_archive,
                    cx.listener(|g, on, _, cx| {
                        g.samples.more.auto_archive = *on;
                        cx.notify();
                    }),
                )
                .disabled(more.archive),
            )
            .child(
                ui.switch(
                    "archive-copy",
                    t("备份副本"),
                    more.copy,
                    cx.listener(|g, on, _, cx| {
                        g.samples.more.copy = *on;
                        cx.notify();
                    }),
                )
                .disabled(more.archive),
            );
        [
            Story {
                title: "尺寸与点击范围",
                tip: "两种尺寸共用一个值。触控布局保留 44 个逻辑像素的行高，点击标签也能切换。",
                code: r#"let desktop = Controls::desktop(Colors::current(cx));
let touch = Controls::touch(Colors::current(cx));
touch.switch("sync", "同步设置", self.synced, set_synced)"#,
                preview: sizes.into_any_element(),
                reset: |g, _, _| g.samples.more.synced = false,
            },
            Story {
                title: "禁用时保留原值",
                tip: "取消锁定即可修改两项设置。重新锁定后仍能分辨开启和关闭。",
                code: r#"ui.switch("archive", "自动归档", self.enabled, set_enabled)
    .disabled(self.locked)"#,
                preview: protected.into_any_element(),
                reset: |g, _, _| {
                    g.samples.more.archive = true;
                    g.samples.more.auto_archive = true;
                    g.samples.more.copy = false;
                },
            },
        ]
    }
}
