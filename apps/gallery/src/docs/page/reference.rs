use super::super::{Guide, Layout};
use crate::words::t;
use gpui_kit::{Context, FontWeight, TestSupportExt, div, prelude::*, px};

fn subtitle(text: &'static str) -> impl IntoElement {
    div()
        .mt(px(20.))
        .mb(px(8.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(15.))
        .child(text)
}

impl Guide {
    pub(super) fn api(&self, layout: Layout) -> impl IntoElement + use<> {
        let Layout { colors, narrow, .. } = layout;
        let sheet = self.current.sheet;
        let columns = !narrow;
        let signature = div()
            .id("signature")
            .test_support()
            .bg(colors.workspace)
            .rounded(px(8.))
            .p(px(14.))
            .font_family(crate::MONO)
            .text_size(px(12.))
            .line_height(px(20.))
            .child(t(sheet.signature));
        let params = sheet
            .parameters
            .iter()
            .map(move |&(name, ty, default, help)| {
                let identity = div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .when(columns, |s| s.flex_none().w(px(172.)))
                    .child(
                        div()
                            .font_family(crate::MONO)
                            .text_color(colors.accent)
                            .text_size(px(12.))
                            .child(name),
                    )
                    .child(
                        div()
                            .text_color(colors.muted)
                            .text_size(px(12.))
                            .child(t(ty)),
                    );
                div()
                    .flex()
                    .py(px(10.))
                    .gap(px(10.))
                    .line_height(px(20.))
                    .text_size(px(13.))
                    .when(narrow, |s| s.flex_col().gap(px(5.)))
                    .child(
                        div()
                            .flex()
                            .gap(px(8.))
                            .justify_between()
                            .child(identity)
                            .child(
                                div()
                                    .text_color(colors.muted)
                                    .text_size(px(12.))
                                    .when(columns, |s| s.w(px(66.)))
                                    .child(t(default)),
                            ),
                    )
                    .child(div().when(columns, |s| s.flex_1().min_w_0()).child(t(help)))
            });
        let header = div()
            .flex()
            .justify_between()
            .rounded(px(5.))
            .bg(colors.workspace)
            .text_color(colors.muted)
            .text_size(px(12.))
            .py(px(6.))
            .child(
                div()
                    .pl(px(6.))
                    .when(columns, |s| s.w(px(180.)))
                    .child(t("名称 / 类型")),
            )
            .child(
                div()
                    .when(columns, |s| s.w(px(76.)))
                    .when(narrow, |s| s.pr(px(6.)))
                    .child(t("默认值")),
            )
            .when(columns, |s| s.child(div().flex_1().child(t("说明"))));
        let note = div()
            .mt(px(12.))
            .text_size(px(12.))
            .text_color(colors.muted)
            .line_height(px(20.))
            .child(t("回调类型列出事件或新值。使用 cx.listener 时，参数依次是视图、事件或新值、window 和 cx。"));
        div()
            .flex()
            .flex_col()
            .child(subtitle(t("调用方式")))
            .child(signature)
            .child(subtitle(t("参数与方法")))
            .child(header)
            .children(params)
            .child(note)
    }

    pub(super) fn interactions(
        &self,
        layout: Layout,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let colors = layout.colors;
        let sheet = self.current.sheet;
        let touch = self.preview_touch.unwrap_or(layout.narrow);
        let preview = Layout::new(colors, touch);
        let size_picker = layout.ui.segmented(
            "preview-density",
            t("预览尺寸"),
            [
                quirekit_ui::Choice::new("preview-desktop", false, t("桌面")),
                quirekit_ui::Choice::new("preview-touch", true, t("触控")),
            ],
            &touch,
            cx.listener(|this, value, _, cx| {
                this.preview_touch = Some(*value);
                cx.notify();
            }),
        );
        let body = || {
            div()
                .line_height(px(22.))
                .text_color(colors.muted)
                .text_size(px(13.))
        };
        div()
            .flex()
            .flex_col()
            .child(subtitle(t("使用场景")))
            .child(body().child(t(sheet.usage)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mt(px(18.))
                    .mb(px(10.))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(15.))
                            .child(t("鼠标与触控")),
                    )
                    .child(size_picker),
            )
            .child(
                body()
                    .id("pointer-guide")
                    .test_support()
                    .child(t(sheet.pointer)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .rounded(px(10.))
                    .bg(colors.workspace)
                    .mt(px(12.))
                    .px(px(if layout.narrow { 10. } else { 20. }))
                    .py(px(18.))
                    .child(
                        div()
                            .w_full()
                            .max_w(px(430.))
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(self.stories(preview, cx).remove(0).preview),
                    ),
            )
            .child(subtitle(t("键盘操作")))
            .children(sheet.keyboard.iter().map(|&(key, action)| {
                div()
                    .flex()
                    .items_start()
                    .py(px(5.))
                    .gap(px(12.))
                    .child(
                        div()
                            .flex_none()
                            .w(px(108.))
                            .text_size(px(12.))
                            .text_center()
                            .py(px(4.))
                            .bg(colors.workspace)
                            .rounded(px(5.))
                            .child(t(key)),
                    )
                    .child(body().flex_1().min_w_0().child(t(action)))
            }))
            .child(subtitle(t("尺寸与点击范围")))
            .child(body().child(t(sheet.sizes)))
    }
}
