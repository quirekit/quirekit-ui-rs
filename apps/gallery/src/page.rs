use crate::Gallery;
use crate::words::t;
use gpui_kit::{App, FontWeight, div, prelude::*, px, rgb};

pub(super) enum Preview {
    Desktop,
    Scroll { show_folio: bool },
    Thumbnail,
}

impl Gallery {
    /// The paper keeps its own ink and white point when the chrome switches theme.
    pub(super) fn preview(&self, layout: Preview, cx: &App) -> impl IntoElement + use<> {
        let (title, style) = self.preview_values(cx);
        let compact = !matches!(layout, Preview::Desktop);
        let thumbnail = matches!(layout, Preview::Thumbnail);
        let show_folio = !matches!(layout, Preview::Scroll { show_folio: false });
        // A smaller paper preview preserves the proportions of document type and line spacing.
        let scale = if thumbnail { 0.8 } else { 1.0 };
        let heading = div()
            .w_full()
            .when(!compact, |s| s.h(px(68.)).truncate().line_height(px(68.)))
            .when(compact, |s| {
                s.line_height(px(f32::from(style.points) * 1.8 * scale))
            })
            .text_align(style.align)
            .text_size(px(f32::from(style.points) * 96. / 72. * scale))
            .text_color(rgb(style.ink))
            .font_family(style.font)
            .when(style.bold, |s| s.font_weight(FontWeight::BOLD))
            .when(style.underline, |s| s.underline())
            .when(style.strike, |s| s.line_through())
            .child(title);
        let folio = div()
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .text_size(px(12.))
            .text_color(rgb(0x656e7d))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(div().w(px(22.)).h(px(2.)).bg(rgb(0x425be1)))
                    .child(t("城市漫步"))
                    .when(!style.section, |v| v.invisible()),
            )
            .when(style.page_number, |v| v.child("SUZHOU    /    01"));
        let body = div().w_full().text_color(rgb(0x485161))
            .text_size(px(16. * scale)).line_height(px(style.spacing.line_height() * scale))
            .child(t("清晨，沿河的店铺还没开门。石桥旁，一只摇橹船从白墙的倒影里穿过。拐进窄巷，隔着半扇木窗，能听见茶馆里传来的第一声琵琶。"));
        let paper = div()
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(740.))
            .justify_center()
            .gap(px(if thumbnail { 8. } else { 16. }))
            .when(!thumbnail, |s| {
                s.bg(rgb(0xffffff)).shadow_sm().rounded(px(4.))
            })
            .when(
                show_folio && (style.section || style.page_number),
                |paper| paper.child(folio),
            )
            .child(heading)
            .child(body);
        let frame = div().flex().flex_col().items_center().flex_1().min_h_0();
        if thumbnail {
            // Keep the paper edge fixed so only the content scrolls on a short screen.
            return frame
                .p(px(12.))
                .child(
                    div()
                        .id("preview")
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .max_w(px(740.))
                        .bg(rgb(0xffffff))
                        .shadow_sm()
                        .rounded(px(4.))
                        .overflow_y_scroll()
                        .track_scroll(&self.paper_scroll)
                        .child(paper.min_h_full().px(px(16.)).py(px(12.))),
                )
                .into_any_element();
        }
        if compact {
            return div()
                .id("preview")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&self.paper_scroll)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .min_h_full()
                        .p(px(12.))
                        .child(
                            paper
                                .flex_1()
                                .flex_shrink_0()
                                .px(px(20.))
                                .py(px(if show_folio { 24. } else { 10. })),
                        ),
                )
                .into_any_element();
        }
        div()
            .id("preview")
            .flex()
            .flex_1()
            .items_center()
            .justify_center()
            .px(px(40.))
            .py(px(24.))
            .child(paper.h_full().max_h(px(344.)).px(px(56.)))
            .into_any_element()
    }
}
