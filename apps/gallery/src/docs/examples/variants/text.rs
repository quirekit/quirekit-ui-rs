use super::{Guide, Layout, Story, stack};
use crate::words::t;
use gpui_kit::{Context, div, prelude::*, px};
use quirekit_ui::{ButtonKind, Feedback};

impl Guide {
    pub(in crate::docs) fn input_variants(&self, layout: Layout, cx: &Context<Self>) -> [Story; 2] {
        let more = &self.samples.more;
        let ui = layout.ui;
        let search = ui
            .input("search-title", t("搜索文档标题"), &more.keyword)
            .clearable(true);
        let fill = ui
            .button("fill-search", t("填入示例"), ButtonKind::Neutral)
            .on_click(cx.listener(|g, _, window, cx| {
                g.samples.more.keyword.update(cx, |s, cx| {
                    s.set_value(t("石桥"), window, cx);
                    s.focus(window, cx);
                });
            }));
        let readonly = ui.switch(
            "readonly",
            t("只读模式"),
            more.read_only,
            cx.listener(|g, on, _, cx| {
                g.samples.more.read_only = *on;
                cx.notify();
            }),
        );
        let file = ui
            .input("edit-name", t("文档名称"), &more.file)
            .read_only(more.read_only)
            .clearable(true);
        [
            Story {
                title: "占位文字与清空",
                tip: "填入示例，或直接输入搜索词。点击右侧的清空按钮，输入焦点会留在框内。",
                code: r#"// 在视图初始化时创建一次，保存为 self.query。
let query = cx.new(|cx| InputState::new(window, cx)
    .placeholder("搜索文档标题"));
// 渲染时复用同一个输入状态。
ui.input("query", "搜索文档标题", &self.query).clearable(true)"#,
                preview: div()
                    .w_full()
                    .flex()
                    .gap(px(10.))
                    .items_center()
                    .child(div().flex_1().min_w_0().child(search))
                    .child(fill)
                    .into_any_element(),
                reset: |g, w, cx| {
                    g.samples
                        .more
                        .keyword
                        .update(cx, |s, cx| s.set_value("", w, cx))
                },
            },
            Story {
                title: "动态只读",
                tip: "编辑文档名称再打开只读模式。文字仍能选中复制，清空按钮会隐藏。",
                code: r#"ui.input("file", "文档名称", &self.file)
    .read_only(self.read_only)
    .clearable(true)"#,
                preview: stack().child(readonly).child(file).into_any_element(),
                reset: |g, w, cx| {
                    g.samples.more.read_only = false;
                    g.samples
                        .more
                        .file
                        .update(cx, |s, cx| s.set_value(t("苏州游记"), w, cx));
                },
            },
        ]
    }

    pub(in crate::docs) fn field_variants(&self, layout: Layout, cx: &Context<Self>) -> [Story; 2] {
        let more = &self.samples.more;
        let ui = layout.ui;
        let hint = ui.switch(
            "show-help",
            t("显示填写说明"),
            more.hint,
            cx.listener(|g, on, _, cx| {
                g.samples.more.hint = *on;
                cx.notify();
            }),
        );
        let author = ui
            .input("author", t("作者"), &more.author)
            .field(if more.hint {
                Feedback::Hint(t("显示在文章署名处").into())
            } else {
                Feedback::None
            });
        let path = ui
            .input("file-path", t("所在位置"), &more.path)
            .read_only(true)
            .field(Feedback::Hint(t("在文档目录中修改位置").into()));
        let paper = || {
            div()
                .w_full()
                .bg(layout.colors.surface)
                .rounded(px(8.))
                .p(px(16.))
        };
        [
            Story {
                title: "可选说明",
                tip: "切换开关比较有说明和无说明的布局。点击作者标签可以聚焦输入框。",
                code: r#"let help = if self.show_hint {
    Feedback::Hint("显示在文章署名处".into())
} else {
    Feedback::None
};
ui.input("author", "作者", &self.author).field(help)"#,
                preview: stack()
                    .child(hint)
                    .child(paper().child(author))
                    .into_any_element(),
                reset: |g, w, cx| {
                    g.samples.more.hint = true;
                    g.samples
                        .more
                        .author
                        .update(cx, |s, cx| s.set_value("", w, cx));
                },
            },
            Story {
                title: "只读信息",
                tip: "字段名称可聚焦，路径允许复制。说明告诉读者在哪里修改。",
                code: r#"ui.input("path", "所在位置", &self.path)
    .read_only(true)
    .field(Feedback::Hint("在文档目录中修改位置".into()))"#,
                preview: paper().child(path).into_any_element(),
                reset: |g, w, cx| {
                    g.samples
                        .more
                        .path
                        .update(cx, |s, cx| s.set_value(t("游记 / 苏州"), w, cx))
                },
            },
        ]
    }
}
