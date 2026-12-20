use super::{Guide, Layout, TITLE};
use crate::words::{is_english, t};
use gpui_kit::{AnyElement, Context, TextAlign, div, prelude::*, px};
use quirekit_ui::{Choice, Feedback};

impl Guide {
    pub(in crate::docs) fn inputs(&self, layout: Layout) -> AnyElement {
        let Layout { colors, ui, narrow } = layout;
        let row = |text: &'static str, control: quirekit_ui::TextInput| {
            div()
                .flex()
                .w_full()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .flex_none()
                        // The English names are longer.
                        .w(px(if is_english() { 62. } else { 46. }))
                        .text_size(px(13.))
                        .text_color(colors.muted)
                        .child(text),
                )
                .child(div().flex_1().min_w_0().child(control))
        };
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(if narrow { 10. } else { 14. }))
            .child(row(
                t("可编辑"),
                ui.input("demo-input", t("文档标题"), &self.samples.title)
                    .clearable(true),
            ))
            .child(row(
                t("只读"),
                ui.input("demo-readonly", t("只读标题"), &self.samples.read_only)
                    .read_only(true),
            ))
            .child(row(
                t("禁用"),
                ui.input("demo-disabled", t("禁用标题"), &self.samples.disabled)
                    .disabled(true),
            ))
            .into_any_element()
    }

    pub(in crate::docs) fn field(&self, layout: Layout, cx: &Context<Self>) -> AnyElement {
        let title = &self.samples.field;
        let feedback = if title.read(cx).value().trim().is_empty() {
            Feedback::Error(t("请输入文档标题").into())
        } else {
            Feedback::Hint(t("显示在正文上方").into())
        };
        div()
            .w_full()
            .p(px(16.))
            .rounded(px(8.))
            .bg(layout.colors.surface)
            .child(
                layout
                    .ui
                    .input("demo-field", t("文档标题"), title)
                    .clearable(true)
                    .field(feedback),
            )
            .into_any_element()
    }

    pub(in crate::docs) fn radios(&self, layout: Layout, cx: &Context<Self>) -> AnyElement {
        let spacing = self.samples.spacing;
        let group = layout
            .ui
            .radio_group(
                "demo-radio",
                t("行距"),
                [
                    Choice::new("demo-radio-0", 0, t("紧凑")),
                    Choice::new("demo-radio-1", 1, t("标准")),
                    Choice::new("demo-radio-2", 2, t("宽松")),
                    Choice::new("demo-radio-3", 3, t("自定义")).disabled(true),
                ],
                &spacing,
                cx.listener(|this, value, _, cx| {
                    this.samples.spacing = *value;
                    cx.notify();
                }),
            )
            .justify_center();
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(group)
            .child(
                div()
                    .text_center()
                    .text_size(px(14.))
                    .line_height(px([20., 26., 32.][spacing]))
                    .child(t("沿河的店铺还没开门。\n石桥旁，一只摇橹船缓缓驶过。")),
            )
            .into_any_element()
    }

    pub(in crate::docs) fn segments(&self, layout: Layout, cx: &Context<Self>) -> AnyElement {
        let align = self.samples.align;
        let group = layout.ui.segmented(
            "demo-segment",
            t("标题对齐"),
            [
                Choice::new("demo-segment-0", 0, t("左对齐")),
                Choice::new("demo-segment-1", 1, t("居中")),
                Choice::new("demo-segment-2", 2, t("右对齐")),
            ],
            &align,
            cx.listener(|this, value, _, cx| {
                this.samples.align = *value;
                cx.notify();
            }),
        );
        div()
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(276.))
            .gap(px(16.))
            .child(group.self_center())
            .child(
                div()
                    .w_full()
                    .text_size(px(18.))
                    .text_align([TextAlign::Left, TextAlign::Center, TextAlign::Right][align])
                    .child(t(TITLE)),
            )
            .into_any_element()
    }
}
