mod example;
mod reference;

use super::{Guide, Layout};
use crate::words::t;
use gpui_kit::{
    Context, FontWeight, TestSupportExt, component::scroll::Scrollbar, div, prelude::*, px,
};
use quirekit_ui::Choice;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Section {
    Examples,
    Api,
    Interaction,
}

impl Guide {
    pub(super) fn page(
        &self,
        layout: Layout,
        pin_header: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let Layout { colors, narrow, .. } = layout;
        let entry = self.current;
        let title = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .text_size(px(if narrow { 24. } else { 28. }))
                    .font_weight(FontWeight::BOLD)
                    .child(entry.name),
            )
            .child(
                div()
                    .text_color(colors.muted)
                    .text_size(px(16.))
                    .child(t(entry.label)),
            );
        let column = || {
            div()
                .flex()
                .flex_col()
                .w_full()
                .max_w(px(864.))
                .px(px(if narrow { 16. } else { 36. }))
        };
        let header = column()
            .flex_none()
            .pt(px(if narrow { 8. } else { 22. }))
            .pb(px(6.))
            .child(title)
            .child(
                div()
                    .mt(px(4.))
                    .line_height(px(22.))
                    .text_color(colors.muted)
                    .child(t(entry.summary)),
            )
            .child(self.tabs(layout, cx));
        // Preserve the full viewport for the content in short or phone-sized windows.
        let (fixed, inline) = if self.embed.is_some() {
            (None, None)
        } else if pin_header {
            (Some(header), None)
        } else {
            (None, Some(header))
        };
        let content = column().pb(px(if self.embed.is_some() { 16. } else { 36. }));
        let content = match self.section {
            Section::Examples => content.children(
                self.stories(layout, cx)
                    .into_iter()
                    .enumerate()
                    .map(|(i, story)| self.story(i, story, layout, cx)),
            ),
            Section::Api => content.child(self.api(layout)),
            Section::Interaction => content.child(self.interactions(layout, cx)),
        };
        let body = div()
            .id("guide-page")
            .test_support()
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.page_scroll)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .children(inline)
                    .child(content),
            );
        div()
            .flex()
            .flex_col()
            .items_center()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .children(fixed)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .w_full()
                    .min_h_0()
                    .child(body)
                    .child(Scrollbar::vertical(&self.page_scroll).viewport_from_layout()),
            )
    }

    fn tabs(&self, layout: Layout, cx: &Context<Self>) -> impl IntoElement + use<> {
        let tabs = layout.ui.tabs(
            "guide-tabs",
            t("组件文档"),
            [
                Choice::new("tab-examples", Section::Examples, t("示例")),
                Choice::new("tab-api", Section::Api, "API"),
                Choice::new("tab-interaction", Section::Interaction, t("交互指南")),
            ],
            &self.section,
            cx.listener(|this, section, _, cx| {
                this.section = *section;
                this.page_scroll.set_offset(Default::default());
                this.copied = None;
                cx.notify();
            }),
        );
        // Align the first label with the title above it.
        div()
            .mt(px(if layout.narrow { 8. } else { 14. }))
            .ml(px(-8.))
            .child(tabs)
    }
}
