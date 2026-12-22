//! The pages of the conversation.
use super::{parts, shown};
use crate::{Samples, pages::samples};
use gpui_kit::{ClickEvent, Context, Entity, Window, div, prelude::*, px};
use quirekit_chat::{ChatControls, Composer, ComposerEvent, ComposerLook, Reasoning};
use quirekit_gallery::t;
use quirekit_gallery::{Entry, Guide, PRESS, Sheet, keep, page, picture, story};
use quirekit_ui::{AttachmentAction, AttachmentItem, AttachmentState, ButtonKind, Controls};

pub const ENTRIES: &[Entry] = &[
    page(&LIST, "消息列表", "显示一段对话，新内容到达时停在末尾。"),
    page(
        &MESSAGE,
        "消息与片段",
        "消息由文字、思考、工具、附件和提示等片段组成。",
    ),
    page(
        &COMPOSER,
        "消息输入框",
        "写消息，带附件、提及、指令和草稿。",
    ),
    page(
        &parts::ACTIONS,
        "操作与分支",
        "复制、评价、重新回答，以及在几个版本之间切换。",
    ),
    page(
        &parts::REQUESTS,
        "确认与提问",
        "执行前请读者允许，或先问清几个问题。",
    ),
    page(
        &parts::PROCESS,
        "处理过程与来源",
        "把多个步骤收在一行里，并列出回答依据的来源。",
    ),
    page(
        &parts::CONTROLS,
        "对话控件",
        "Controls 上画对话的方法，单独使用时也能组合。",
    ),
];

static LIST: Sheet = Sheet {
    name: "MessageList",
    signature: "ui.message_list(&list)",
    usage: "用于任何长度的对话。只排可见的消息，离开较远的会释放。消息、发送和历史都由宿主提供。",
    pointer: "向上滚动后不再跟随，点击“回到最新”恢复。历史消息的操作在悬停时出现。",
    keyboard: PRESS,
    sizes: "内容宽 768，消息间距 24，用户气泡最宽 640，圆角 12。",
    parameters: &[
        (
            "list",
            "Entity<MessageList>",
            "必填",
            "由宿主创建。用 set、push、prepend、update 和 append 修改消息，用 cx.subscribe 接收 ChatEvent。",
        ),
        (
            "set_history",
            "History",
            "Complete",
            "More 时在顶部显示“加载更早消息”，Loading 时显示进度。",
        ),
        (
            "scroll_to",
            "&str",
            "无",
            "把指定标识的消息滚到顶部。scroll_to_latest 回到末尾。",
        ),
    ],
    stories: |g, _, _| {
        let talk = g.extra::<Samples>().talk.clone();
        vec![story(
            "完整对话",
            "发送一句话，看思考、工具、确认和回答依次到达。内容是预先写好的，没有连接模型。",
            "let list = cx.new(MessageList::new);\nlist.update(cx, |list, cx| list.push(message, cx));\nlist.update(cx, |list, cx| list.append(\"m2\", \"text\", chunk, cx));\nui.message_list(&list)",
            div().w_full().h(px(420.)).child(talk),
            |g, window, cx| {
                let talk = g.extra::<Samples>().talk.clone();
                talk.update(cx, |talk, cx| talk.restart(window, cx));
            },
        )]
    },
};

static MESSAGE: Sheet = Sheet {
    name: "Message",
    signature: "ui.message(message)\nui.part(part)",
    usage: "单独放进面板或卡片时使用。对话使用消息列表。",
    pointer: "点击步骤展开详情，文字可以选中。",
    keyboard: PRESS,
    sizes: "片段间距 12，步骤之间 4。步骤字号 12，确认和提问的内边距 14 × 16。",
    parameters: &[
        (
            "message",
            "Message",
            "必填",
            "Message::user 或 Message::assistant，用 .part 按顺序加入片段。",
        ),
        (
            "Part",
            "Part::new(id, content)",
            "必填",
            "内容可以是 Text、Reasoning、Tool、Process、Notice、附件、来源、Confirmation、Question，或 Part::custom 自己画。",
        ),
        (
            ".latest",
            "bool",
            "true",
            "操作是否一直显示。否则在悬停时出现。",
        ),
        (
            ".on_event",
            "Fn(ChatEvent, …)",
            "无",
            "点击操作、允许、提交回答、打开来源等都从这里报告。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        vec![
            story(
                "片段的种类",
                "附件、格式文字、提示和宿主自己画的内容，按加入的顺序排列。",
                "Message::assistant(\"m1\")\n    .part(Part::new(\"files\", vec![file]))\n    .part(Part::markdown(\"text\", \"**结论**放在第一段。\"))\n    .part(Part::new(\"notice\", Notice::new(\"回答被截断\").tone(Tone::Warning)))\n    .part(Part::custom(\"chart\", |_, _| chart()))",
                div().w_full().child(shown(g, ui, cx, samples::KINDS)),
                |g, _, _| g.extra_mut::<Samples>().messages = samples::all(),
            ),
            story(
                "步骤的状态",
                "失败和等待会改变颜色与图标，错误在收起时也能看到。",
                "Message::assistant(\"m1\")\n    .part(Part::new(\"think\", Reasoning::new(text)))\n    .part(Part::new(\"read\", Tool::new(\"读取文档\").progress(Progress::Running)))",
                div().w_full().child(shown(g, ui, cx, samples::STATES)),
                |g, _, _| g.extra_mut::<Samples>().messages = samples::all(),
            ),
            story(
                "单个片段",
                "不需要消息时直接放置。",
                "ui.part(Part::new(\"think\", Reasoning::new(text)))",
                ui.part(quirekit_chat::Part::new(
                    "think",
                    Reasoning::new(t("先核对数据，再改写结论。")).meta("3 s"),
                )),
                keep,
            ),
        ]
    },
};

pub fn draft(window: &mut Window, cx: &mut Context<Composer>) -> Composer {
    let mut composer = Composer::new(window, cx);
    composer.set_attachments(draft_files(), cx);
    composer
}

fn draft_files() -> Vec<AttachmentItem> {
    let item = |id: &'static str, name: &'static str, size| {
        AttachmentItem::new(id, name)
            .size(size)
            .actions([AttachmentAction::Retry, AttachmentAction::Remove])
    };
    vec![
        item("draft-photo", t("平江路.png"), 96_256).picture(picture(0)),
        item("draft-ready", t("监测数据.xlsx"), 86_528),
        item(
            "draft-part",
            t("江南水系年度调查报告（终稿）.docx"),
            1_258_291,
        )
        .state(AttachmentState::Uploading)
        .progress(0.6),
        item("draft-wait", t("河道治理方案.pdf"), 482_304).state(AttachmentState::Uploading),
        item("draft-failed", t("现场录像.mov"), 31_457_280)
            .state(AttachmentState::Failed)
            .status(t("超过 20 MB")),
    ]
}

pub fn on_draft(
    _: &mut Guide,
    composer: &Entity<Composer>,
    event: &ComposerEvent,
    window: &mut Window,
    cx: &mut Context<Guide>,
) {
    if let ComposerEvent::Submit(_) = event {
        return composer.update(cx, |composer, cx| composer.clear(window, cx));
    }
    let ComposerEvent::Attachment { id, act } = event else {
        return;
    };
    composer.update(cx, |composer, cx| {
        let mut files = composer.attachments().to_vec();
        match act {
            AttachmentAction::Remove => files.retain(|it| it.id != *id),
            _ => {
                for file in files.iter_mut().filter(|it| it.id == *id) {
                    (file.state, file.status) = (AttachmentState::Uploading, None);
                }
            }
        }
        composer.set_attachments(files, cx);
    });
}

static COMPOSER: Sheet = Sheet {
    name: "Composer",
    signature: "ui.composer(&composer)\nui.send_button(id, busy)",
    usage: "写消息并发送。草稿由组件保留，发送成功后由宿主清空。",
    pointer: "点击空白处开始输入。可以拖入文件。",
    keyboard: &[
        ("Enter", "发送。输入法组字时只确认候选字，生成中只换行。"),
        ("Shift Enter", "换行。"),
        ("@ 或 /", "打开候选，上下键选择，Enter 插入。"),
        ("Esc", "关闭候选，或停止生成。"),
    ],
    sizes: "最大宽 768，默认 2 行，最多 8 行。发送按钮高 28，紧凑时 26。",
    parameters: &[
        (
            "composer",
            "Entity<Composer>",
            "必填",
            "由宿主创建，用 cx.subscribe 接收 ComposerEvent。",
        ),
        (
            "complete",
            "Fn(char, &str, &mut App) -> Task<Vec<Candidate>>",
            "无",
            "触发符后的候选，由宿主查找。",
        ),
        (
            ".look",
            "ComposerLook",
            "Outline",
            "描边 Outline，浮起 Raised，或浅底 Soft。",
        ),
        (
            "draft / set_draft",
            "Draft",
            "空",
            "读出或放回文字与其中的提及，提及以字节范围和标识表示。",
        ),
        (".inline", "—", "多行", "文字与按钮放在同一行。"),
        (".compact", "—", "宽松", "减少上下留白。"),
        (
            ".tool / .action",
            "impl IntoElement",
            "无",
            "左侧的工具，以及发送按钮前的操作。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let [outline, soft, inline] = &g.extra::<Samples>().composers;
        vec![
            story(
                "描边",
                "没有内容时不能发送，发送后清空。",
                "let composer = cx.new(|cx| Composer::new(window, cx));\nui.composer(&composer)",
                ui.composer(outline)
                    .footer(t("内容由 AI 生成，请核对后使用")),
                keep,
            ),
            story(
                "附件",
                "文件排成一行，放不下时横向滚动。失败的可以重试，图片可以点开查看。",
                "composer.update(cx, |it, cx| it.set_attachments(vec![\n    AttachmentItem::new(\"report\", \"报告.docx\")\n        .state(AttachmentState::Uploading)\n        .progress(0.6)\n        .actions([AttachmentAction::Remove]),\n], cx));",
                ui.composer(&g.extra::<Samples>().draft),
                |g, _, cx| {
                    let files = draft_files();
                    g.extra::<Samples>()
                        .draft
                        .update(cx, |it, cx| it.set_attachments(files, cx));
                },
            ),
            story(
                "提及与指令",
                "输入 @ 引用文档，输入 / 选择指令。候选由宿主查找，没有权限的不能选。",
                "let composer = cx.new(|cx| {\n    Composer::new(window, cx).complete(\"@/\", |sign, query, cx| find(sign, query, cx))\n});\nui.composer(&composer)",
                ui.composer(&g.extra::<Samples>().mention),
                keep,
            ),
            story(
                "草稿",
                "draft 读出文字和其中的提及，set_draft 放回去，用于切换对话或重新编辑。",
                "let draft = composer.read(cx).draft(cx);\ncomposer.update(cx, |it, cx| it.set_draft(draft, window, cx));",
                drafts(g, ui, cx),
                |g, window, cx| {
                    let kept = g.extra::<Samples>().kept.clone();
                    kept.update(cx, |it, cx| {
                        it.set_draft(super::samples::draft(), window, cx)
                    });
                    g.extra_mut::<Samples>().saved = None;
                },
            ),
            story(
                "浅底",
                "放在已有边框的面板里。",
                "ui.composer(&composer).look(ComposerLook::Soft)",
                ui.composer(soft).look(ComposerLook::Soft),
                keep,
            ),
            story(
                "单行",
                "空间有限时使用，先用 set_rows 设为一行。",
                "composer.update(cx, |it, cx| it.set_rows(1, 8, cx));\nui.composer(&composer).inline()",
                ui.composer(inline).inline(),
                keep,
            ),
        ]
    },
};

/// A composer with buttons that keep its draft and bring it back.
fn drafts(g: &Guide, ui: Controls, cx: &Context<Guide>) -> impl IntoElement {
    let samples = g.extra::<Samples>();
    let save = cx.listener(|g, _: &ClickEvent, _, cx| {
        let draft = g.extra::<Samples>().kept.read(cx).draft(cx);
        g.extra_mut::<Samples>().saved = Some(draft);
        cx.notify();
    });
    let restore = cx.listener(|g, _: &ClickEvent, window, cx| {
        let samples = g.extra::<Samples>();
        let (kept, saved) = (samples.kept.clone(), samples.saved.clone());
        if let Some(draft) = saved {
            kept.update(cx, |it, cx| it.set_draft(draft, window, cx));
        }
    });
    let clear = cx.listener(|g, _: &ClickEvent, window, cx| {
        let kept = g.extra::<Samples>().kept.clone();
        kept.update(cx, |it, cx| it.clear(window, cx));
    });
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(ui.composer(&samples.kept))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .child(
                    ui.button("save-draft", t("保存草稿"), ButtonKind::Neutral)
                        .on_click(save),
                )
                .child(
                    ui.button("clear-draft", t("清空"), ButtonKind::Neutral)
                        .on_click(clear),
                )
                .child(
                    ui.button("restore-draft", t("恢复草稿"), ButtonKind::Primary)
                        .disabled(samples.saved.is_none())
                        .on_click(restore),
                ),
        )
}
