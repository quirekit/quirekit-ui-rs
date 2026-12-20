use super::{Guide, Layout, TITLE};
use crate::words::{fill, t};
use gpui_kit::{AnyElement, Context, FontWeight, div, prelude::*, px};
use quirekit_ui::{ButtonKind, IconName, toggle_button, tool_button};

impl Guide {
    pub(in crate::docs) fn buttons(&self, layout: Layout, cx: &Context<Self>) -> AnyElement {
        use ButtonKind::*;
        let buttons = [
            ("demo-button", t("保存"), Primary),
            ("demo-cancel", t("取消"), Neutral),
            ("demo-more", t("更多"), Ghost),
            ("demo-delete", t("删除"), Danger),
        ];
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.))
                    .justify_center()
                    .children(buttons.map(|(id, label, kind)| {
                        layout.ui.button(id, label, kind).on_click(cx.listener(
                            move |this, _, _, cx| {
                                this.samples.action = label;
                                cx.notify();
                            },
                        ))
                    }))
                    .child(
                        layout
                            .ui
                            .button("demo-inactive", t("禁用"), Neutral)
                            .disabled(true),
                    ),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(layout.colors.muted)
                    .child(fill(t("上次点击　{}"), &[&self.samples.action])),
            )
            .into_any_element()
    }

    pub(in crate::docs) fn zoom(&self, layout: Layout, cx: &Context<Self>) -> AnyElement {
        let zoom = self.samples.zoom;
        let action = |id: &'static str, name: &'static str, icon, next| {
            tool_button(id, name, icon)
                .size(layout.tools().target())
                .disabled(zoom == next)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.samples.zoom = next;
                    cx.notify();
                }))
        };
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(action(
                "zoom-out",
                t("缩小"),
                IconName::Minus,
                (zoom - 10).max(50),
            ))
            .child(div().text_center().w(px(58.)).child(format!("{zoom}%")))
            .child(action(
                "zoom-in",
                t("放大"),
                IconName::Plus,
                (zoom + 10).min(150),
            ))
            .child(action(
                "zoom-reset",
                t("恢复原始比例"),
                IconName::RotateCcw,
                100,
            ))
            .into_any_element()
    }

    pub(in crate::docs) fn toggles(&self, layout: Layout, cx: &Context<Self>) -> AnyElement {
        let style = self.samples.style;
        let tools = layout.tools();
        let buttons = div()
            .flex()
            .gap(px(6.))
            .child(
                toggle_button("demo-bold", t("加粗"), IconName::Bold, style.bold, tools).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.samples.style.bold = !this.samples.style.bold;
                        cx.notify();
                    }),
                ),
            )
            .child(
                toggle_button(
                    "demo-underline",
                    t("下划线"),
                    IconName::Underline,
                    style.underline,
                    tools,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.samples.style.underline = !this.samples.style.underline;
                    cx.notify();
                })),
            )
            .child(
                toggle_button(
                    "demo-strike",
                    t("删除线"),
                    IconName::Strike,
                    style.strike,
                    tools,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.samples.style.strike = !this.samples.style.strike;
                    cx.notify();
                })),
            );
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(14.))
            .child(buttons)
            .child(
                div()
                    .text_size(px(22.))
                    .when(style.bold, |s| s.font_weight(FontWeight::BOLD))
                    .when(style.underline, |s| s.underline())
                    .when(style.strike, |s| s.line_through())
                    .child(t(TITLE)),
            )
            .into_any_element()
    }
}
