//! The page of Markdown to read.
use crate::{Samples, answer as sample};
use gpui_kit::{Context, div, prelude::*, px};
use quirekit_gallery::t;
use quirekit_gallery::{Entry, Guide, ID, Sheet, keep, page, story};
use quirekit_prose::ProseControls;
use quirekit_ui::ButtonKind;
use std::time::Duration;

pub const ENTRIES: &[Entry] = &[page(
    &PROSE,
    "富文本",
    "显示 Markdown 内容和带语法颜色的代码。",
)];

static PROSE: Sheet = Sheet {
    name: "Prose",
    signature: "ui.prose(id, markdown)\nui.code_block(id, language, code)\nui.markdown(&entity)",
    usage: "用于帮助文档、更新说明、代码示例和模型的回答。需要编辑时使用编辑器。",
    pointer: "文字可以跨段落拖选，双击选词，三击选段。链接显示手形，点击后打开。代码和宽表格可以横向滚动。",
    keyboard: &[("⌘C", "复制选中的文字。"), ("⌘A", "点击文字后选中全部。")],
    sizes: "正文字号 14，行高 22。标题 28、20、16。代码块标题栏 37，圆角 6。",
    parameters: &[
        ID,
        (
            "markdown",
            "Into<SharedString>",
            "必填",
            "Markdown 源文本，支持列表、任务、表格、提示、脚注、公式和代码。",
        ),
        (
            "entity",
            "Entity<Markdown>",
            "长文必填",
            "由宿主创建，用 append 追加文字，用 update 替换全文，用 set_streaming 说明是否还有后文。",
        ),
        (
            "language",
            "&str",
            "必填",
            "代码语言，例如 rust。未知语言按纯文本显示。",
        ),
        (
            ".on_link",
            "Fn(&str, &mut Window, &mut App)",
            "系统浏览器",
            "点击 http、https 或 mailto 链接后调用。",
        ),
        (
            ".images",
            "Fn(&str, …) -> Option<ImageSource>",
            "替代文字",
            "按地址提供图片。不提供时只显示文中自带的图片。",
        ),
        (
            ".track_scroll",
            "&ScrollHandle",
            "无",
            "所在滚动区。拖选到边缘和点击脚注时会滚动。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = g.extra::<Samples>();
        let arriving = kit.arriving.is_some();
        vec![
            story(
                "说明文字",
                "标题、列表、引用和行内代码使用同一套间距。",
                "ui.prose(\"notes\", markdown)",
                ui.prose(
                    "demo-prose",
                    t("### 更新说明\n\n这次更新改善了**长文档**的滚动，并增加了 `⌘K` 搜索。\n\n- 打开 200 页文档更快\n- 表格可以按列排序\n\n> 旧版文档会自动升级。"),
                ),
                keep,
            ),
            story(
                "代码块",
                "颜色随明暗主题变化，长行在代码块内滚动。",
                "ui.code_block(\"sample\", \"rust\", source)",
                ui.code_block(
                    "demo-code-block",
                    "rust",
                    t("fn title(pages: usize) -> String {\n    // 空文档也显示一页。\n    format!(\"共 {} 页\", pages.max(1))\n}"),
                ),
                keep,
            ),
            story(
                "陆续到达的回答",
                "只重排变化的部分，没写完的粗体、代码、表格和公式不会跳动。",
                "let answer = cx.new(Markdown::new);\nanswer.update(cx, |answer, cx| {\n    answer.set_streaming(true, cx);\n    answer.append(chunk, cx);\n});\nui.markdown(&answer)",
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(16.))
                    .child(ui.markdown(&kit.answer))
                    .child(
                        ui.button(
                            "demo-answer",
                            if arriving { t("直接显示全部") } else { t("重新回答") },
                            ButtonKind::Neutral,
                        )
                        .on_click(cx.listener(move |g, _, _, cx| match arriving {
                            true => answer_at_once(g, cx),
                            false => answer_again(g, cx),
                        })),
                    ),
                |g, _, cx| answer_at_once(g, cx),
            ),
            story(
                "全部样式",
                "文档中会用到的各种内容。",
                "let text = cx.new(|cx| {\n    let mut text = Markdown::new(cx);\n    text.update(source, cx);\n    text\n});\nui.markdown(&text)",
                ui.markdown(&kit.reading),
                keep,
            ),
        ]
    },
};

/// Lets the answer arrive again, a few characters at a time.
fn answer_again(guide: &mut Guide, cx: &mut Context<Guide>) {
    let samples = guide.extra_mut::<Samples>();
    let answer = samples.answer.clone();
    answer.update(cx, |answer, cx| {
        answer.update("", cx);
        answer.set_streaming(true, cx);
    });
    samples.arriving = Some(cx.spawn(async move |guide, cx| {
        let mut rest = sample();
        while !rest.is_empty() {
            let end = rest.char_indices().nth(6).map_or(rest.len(), |(at, _)| at);
            let (chunk, after) = rest.split_at(end);
            rest = after;
            answer.update(cx, |answer, cx| answer.append(chunk, cx));
            let pause = Duration::from_millis(30);
            cx.background_executor().timer(pause).await;
        }
        answer.update(cx, |answer, cx| answer.set_streaming(false, cx));
        let _ = guide.update(cx, |guide, cx| {
            guide.extra_mut::<Samples>().arriving = None;
            cx.notify();
        });
    }));
    cx.notify();
}

/// Shows the whole answer.
fn answer_at_once(guide: &mut Guide, cx: &mut Context<Guide>) {
    let samples = guide.extra_mut::<Samples>();
    samples.arriving = None;
    samples.answer.update(cx, |answer, cx| {
        answer.update(sample(), cx);
        answer.set_streaming(false, cx);
    });
    cx.notify();
}
