use super::{super::TITLE, Guide, Layout, Story, stack};
use crate::words::t;
use gpui_kit::{AnyElement, Context, FontWeight, div, prelude::*, px};
use quirekit_ui::{ButtonKind, IconName, Tooltip, toggle_button};

impl Guide {
    pub(in crate::docs::examples) fn named_icons(
        &self,
        layout: Layout,
        cx: &Context<Self>,
    ) -> AnyElement {
        let over = &self.samples.over;
        let tools = layout.tools();
        let bold = toggle_button("demo-tip", t("加粗"), IconName::Bold, over.bold, tools)
            .tooltip(Tooltip::new(t("加粗")).shortcut("⌘B"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.samples.over.bold = !this.samples.over.bold;
                cx.notify();
            }));
        let italic = toggle_button(
            "demo-italic",
            t("斜体"),
            IconName::Italic,
            over.italic,
            tools,
        )
        .tooltip(Tooltip::new(t("斜体")).shortcut("⌘I"))
        .on_click(cx.listener(|this, _, _, cx| {
            this.samples.over.italic = !this.samples.over.italic;
            cx.notify();
        }));
        stack()
            .child(div().flex().gap(px(6.)).child(bold).child(italic))
            .child(
                div()
                    .text_size(px(20.))
                    .when(over.bold, |s| s.font_weight(FontWeight::BOLD))
                    .when(over.italic, |s| s.italic())
                    .child(t(TITLE)),
            )
            .into_any_element()
    }

    pub(in crate::docs::examples) fn tooltip_variants(
        &self,
        layout: Layout,
        _: &Context<Self>,
    ) -> [Story; 2] {
        let locked = layout
            .ui
            .button("tip-publish", t("发布"), ButtonKind::Primary)
            .disabled(true)
            .tooltip(t("填写标题后才能发布"));
        let name = t("苏州平江路与山塘街两日步行路线.docx");
        let file = div()
            .id("tip-file")
            .w(px(168.))
            .px(px(10.))
            .py(px(5.))
            .rounded(px(6.))
            .bg(layout.colors.surface)
            .text_size(px(13.))
            .truncate()
            .child(name)
            .tooltip(Tooltip::new(name).build());
        [
            Story {
                title: "说明不能使用的原因",
                tip: "按钮禁用时仍会显示提示，告诉用户缺少什么条件。",
                code: r#"ui.button("publish", "发布", ButtonKind::Primary)
    .disabled(self.title.is_empty())
    .tooltip("填写标题后才能发布")"#,
                preview: locked.into_any_element(),
                reset: |_, _, _| {},
            },
            Story {
                title: "显示被截断的名称",
                tip: "任何带 id 的 GPUI 元素都可以使用相同的提示。",
                code: r#"div().id("file").truncate()
    .child(self.name.clone())
    .tooltip(Tooltip::new(self.name.clone()).build())"#,
                preview: file.into_any_element(),
                reset: |_, _, _| {},
            },
        ]
    }
}
