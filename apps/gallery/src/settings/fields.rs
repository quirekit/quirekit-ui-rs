use super::{Draft, Spacing};
use crate::Gallery;
use crate::words::t;
use gpui_kit::{Context, TextAlign, div, prelude::*, px};
use quirekit_ui::{CheckboxState, Choice, Controls, Feedback};

fn group(label: &'static str, control: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(div().font_weight(quirekit_ui::MEDIUM).child(label))
        .child(control)
}

fn check(value: bool) -> CheckboxState {
    if value {
        CheckboxState::Checked
    } else {
        CheckboxState::Unchecked
    }
}

impl Gallery {
    pub(super) fn settings_fields(
        &self,
        draft: &Draft,
        ui: Controls,
        compact: bool,
        show_preview: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let style = draft.style;
        let feedback = match draft.problem(cx) {
            Some(text) => Feedback::Error(text.into()),
            None => Feedback::Hint(t("显示在正文上方").into()),
        };
        let name = ui
            .input("draft-title", t("文档标题"), &draft.title)
            .clearable(!compact)
            .field(feedback);
        let align = ui.segmented(
            "draft-align",
            t("标题对齐"),
            [
                Choice::new("align-left", TextAlign::Left, t("左对齐")),
                Choice::new("align-center", TextAlign::Center, t("居中")),
                Choice::new("align-right", TextAlign::Right, t("右对齐")),
            ],
            &style.align,
            cx.listener(|this, align, _, cx| this.edit_draft(cx, |d| d.style.align = *align)),
        );
        let spacing = ui.radio_group(
            "draft-spacing",
            t("正文行距"),
            [
                Choice::new("spacing-tight", Spacing::Tight, t("紧凑")),
                Choice::new("spacing-normal", Spacing::Normal, t("标准")),
                Choice::new("spacing-loose", Spacing::Loose, t("宽松")),
            ],
            &style.spacing,
            cx.listener(|this, spacing, _, cx| this.edit_draft(cx, |d| d.style.spacing = *spacing)),
        );

        // Derive the aggregate state from the two values, including after a reset.
        let all = if style.section == style.page_number {
            check(style.section)
        } else {
            CheckboxState::Indeterminate
        };
        let header = div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().font_weight(quirekit_ui::MEDIUM).child(t("页眉内容")))
                    .child(
                        ui.checkbox("folio-all", t("全选"), all)
                            .on_change(cx.listener(|this, on, _, cx| {
                                this.edit_draft(cx, |d| {
                                    d.style.section = *on;
                                    d.style.page_number = *on;
                                });
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(px(24.))
                    .items_center()
                    .child(
                        ui.checkbox("folio-section", t("栏目名称"), check(style.section))
                            .on_change(cx.listener(|this, on, _, cx| {
                                this.edit_draft(cx, |d| d.style.section = *on)
                            })),
                    )
                    .child(
                        ui.checkbox("folio-number", t("页码"), check(style.page_number))
                            .on_change(cx.listener(|this, on, _, cx| {
                                this.edit_draft(cx, |d| d.style.page_number = *on)
                            })),
                    ),
            );
        let live = ui.switch(
            "live",
            t("实时预览"),
            draft.live,
            cx.listener(|this, on, _, cx| this.edit_draft(cx, |d| d.live = *on)),
        );
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(name)
            .child(group(t("标题对齐"), align))
            .child(group(t("正文行距"), spacing))
            .child(header)
            .when(show_preview, |s| s.child(live))
    }
}
