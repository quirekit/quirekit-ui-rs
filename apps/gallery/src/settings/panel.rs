use super::Draft;
use crate::words::t;
use crate::{Gallery, page::Preview};
use gpui_kit::{Context, Pixels, div, prelude::*, px};
use quirekit_ui::{ButtonKind, Colors, Controls};

impl Gallery {
    pub(crate) fn settings_panel(
        &self,
        draft: &Draft,
        colors: Colors,
        compact: bool,
        height: Pixels,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let ui = if compact {
            Controls::touch(colors)
        } else {
            Controls::desktop(colors)
        };
        let footer = div()
            .flex_none()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(8.))
            .px(px(20.))
            .py(px(16.))
            .bg(colors.surface)
            .child(
                ui.button("cancel", t("取消"), ButtonKind::Neutral)
                    .when(compact, |b| b.flex_1())
                    .on_click(cx.listener(|this, _, w, cx| this.finish_settings(false, w, cx))),
            )
            .child(
                ui.button("apply", t("应用"), ButtonKind::Primary)
                    .when(compact, |b| b.flex_1())
                    .disabled(!draft.can_apply(self, cx))
                    .on_click(cx.listener(|this, _, w, cx| this.finish_settings(true, w, cx))),
            );
        // Leave space for at least a title and one choice group above the software keyboard.
        let show_preview = !compact || height >= px(500.);
        let form = div()
            .id("settings-body")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .bg(colors.surface)
            .text_size(px(if compact { 14. } else { 13. }))
            .child(div().p(px(20.)).child(self.settings_fields(
                draft,
                ui,
                compact,
                show_preview,
                cx,
            )));
        let panel = div()
            .id("settings-panel")
            .track_focus(&draft.focus)
            .flex()
            .flex_1()
            .min_h_0()
            .when(compact, |s| s.flex_col());
        if compact {
            return panel
                .when(show_preview, |s| {
                    s.child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_none()
                            .h((height - px(604.)).clamp(px(148.), px(310.)))
                            .child(self.preview(Preview::Thumbnail, cx)),
                    )
                })
                .child(form)
                .child(footer);
        }
        panel
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .p(px(12.))
                    .child(self.preview(Preview::Scroll { show_folio: true }, cx)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .w(px(320.))
                    .flex_none()
                    .child(form)
                    .child(footer),
            )
    }
}
