use super::super::{Guide, Layout, examples::Story};
use crate::words::{snippet, t};
use gpui_kit::{Context, ElementId, FontWeight, div, prelude::*, px};
use quirekit_ui::{ButtonKind, IconName, copy_text, tool_button};

fn action_id(slot: usize, first: &'static str, rest: &'static str) -> ElementId {
    if slot == 0 {
        first.into()
    } else {
        (rest, slot).into()
    }
}

impl Guide {
    pub(super) fn story(
        &self,
        slot: usize,
        story: Story,
        layout: Layout,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let Layout { ui, narrow, colors } = layout;
        let expanded = self.open_code.contains(&slot);
        let reset = story.reset;
        let heading = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(4.))
            .child(
                div()
                    .min_w_0()
                    .text_size(px(if narrow { 14. } else { 16. }))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t(story.title)),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(4.))
                    .child(
                        tool_button(
                            action_id(slot, "demo-reset", "reset"),
                            t("重置示例"),
                            IconName::RotateCcw,
                        )
                        .when(narrow, |b| b.size(px(44.)))
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                reset(this, window, cx);
                                cx.notify();
                            },
                        )),
                    )
                    // The document around the examples has their code.
                    .when(self.embed.is_none(), |s| {
                        s.child(
                            ui.button(
                                action_id(slot, "demo-code", "code"),
                                if expanded {
                                    t("收起代码")
                                } else {
                                    t("查看代码")
                                },
                                ButtonKind::Ghost,
                            )
                            .icon(IconName::CodeXml)
                            .toggled(expanded)
                            .when(narrow, |b| b.px(px(6.)))
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    if !this.open_code.insert(slot) {
                                        this.open_code.remove(&slot);
                                    }
                                    this.copied = None;
                                    cx.notify();
                                },
                            )),
                        )
                    }),
            );
        div()
            .id((self.current.name, slot))
            .flex()
            .flex_col()
            .mt(px(if slot == 0 { 14. } else { 24. }))
            .child(heading)
            .child(
                div()
                    .mt(px(8.))
                    .bg(colors.choice.page)
                    .border_1()
                    .border_color(colors.line)
                    .rounded(px(8.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .min_h(px(96.))
                    .py(px(if narrow { 16. } else { 22. }))
                    .px(px(if narrow { 10. } else { 22. }))
                    .child(
                        div()
                            .w_full()
                            .max_w(px(430.))
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(story.preview),
                    ),
            )
            .when(expanded, |s| {
                s.child(self.source(slot, &snippet(story.code), layout, cx))
            })
            .child(
                div()
                    .mt(px(8.))
                    .text_size(px(13.))
                    .line_height(px(21.))
                    .text_color(colors.muted)
                    .child(t(story.tip)),
            )
    }

    fn source(
        &self,
        slot: usize,
        code: &str,
        layout: Layout,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let setup = snippet(self.current.setup(layout.narrow));
        let copied = self.copied == Some(slot);
        let source = setup
            .lines()
            .chain(code.lines())
            .collect::<Vec<_>>()
            .join("\n");
        let copy = layout
            .ui
            .button(
                action_id(slot, "copy-code", "copy"),
                if copied {
                    t("已复制")
                } else {
                    t("复制代码")
                },
                ButtonKind::Ghost,
            )
            .icon(if copied {
                IconName::Check
            } else {
                IconName::Copy
            })
            .on_click(cx.listener(move |_, _, window, cx| {
                let guide = cx.weak_entity();
                copy_text(source.clone(), window, cx, move |_, cx| {
                    let _ = guide.update(cx, |this, cx| {
                        this.copied = Some(slot);
                        cx.notify();
                    });
                });
            }));
        div()
            .mt(px(6.))
            .bg(layout.colors.workspace)
            .rounded(px(10.))
            .p(px(14.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mb(px(8.))
                    .child(
                        div()
                            .font_weight(quirekit_ui::MEDIUM)
                            .text_color(layout.colors.muted)
                            .text_size(px(12.))
                            .child(t("Rust · 渲染片段")),
                    )
                    .child(copy),
            )
            .child(
                div()
                    .id("source")
                    .overflow_x_scroll()
                    .font_family(crate::MONO)
                    .text_size(px(12.))
                    .line_height(px(20.))
                    .children(
                        setup
                            .lines()
                            .chain(code.lines())
                            .map(|line| div().whitespace_nowrap().child(line.to_owned())),
                    ),
            )
    }
}
