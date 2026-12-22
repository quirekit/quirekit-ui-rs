//! Messages of the pages, each in every state it can be in.
use crate::talk::{self, rating, sources};
use gpui_kit::{IntoElement, ParentElement, Styled, div, px};
use quirekit_chat::{
    Answer, Ask, AskOption, Asking, ChatEvent, Code, Confirmation, Content, Draft, Mention,
    Message, Notice, Part, Process, Progress, Question, Reasoning, Request, Text, Tool,
};
use quirekit_gallery::{picture, t};
use quirekit_ui::{AttachmentItem, Colors, IconName, Tone};

pub const STATES: usize = 0;
pub const ASKED: usize = 1;
pub const KINDS: usize = 2;
pub const REQUESTS: usize = 3;
pub const QUESTIONS: usize = 4;
pub const PROCESS: usize = 5;
pub const VERSIONS: usize = 6;
pub const REVIEW: usize = 7;
pub const DECIDED: usize = 8;

/// The text of each version of the answer that can be switched.
const ANSWERS: [&str; 3] = [
    "可以先写结论，再写数据。",
    "建议把**结论**放到第一段，再用两组数据说明变化。",
    "结论放在第一段，数据集中到一张表里，正文只引用表号。",
];

pub fn all() -> Vec<Message> {
    let mut messages = talk::states();
    let [request, review, decided] = requests();
    messages.extend([
        kinds(),
        request,
        questions(),
        process(),
        versions(),
        review,
        decided,
    ]);
    messages
}

/// A draft with a mention in it.
pub fn draft() -> Draft {
    let before = t("请按 ");
    let name = t("@调查报告终稿");
    let text = format!("{before}{name}{}", t(" 的格式改写这一节。"));
    Draft {
        text: text.into(),
        mentions: vec![Mention {
            range: before.len()..before.len() + name.len(),
            id: "doc:1".into(),
        }],
    }
}

fn kinds() -> Message {
    let photo = AttachmentItem::new("k-photo", t("平江路.png"))
        .size(96_256)
        .picture(picture(0));
    let table = AttachmentItem::new("k-table", t("监测数据.xlsx")).size(86_528);
    let chart = Part::custom("chart", |_, cx| {
        let colors = Colors::current(cx);
        let bar = |label: &'static str, value: f32| {
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(div().w(px(56.)).text_size(px(12.)).child(t(label)))
                .child(
                    div()
                        .h(px(10.))
                        .w(px(value * 2.))
                        .rounded(px(3.))
                        .bg(colors.accent),
                )
                .child(div().text_size(px(12.)).child(format!("{value}%")))
        };
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(bar("2025 年", 91.2))
            .child(bar("2026 年", 94.6))
            .into_any_element()
    });
    Message::assistant("kinds")
        .mark("AI")
        .name(t("文档助手"))
        .part(Part::new("files", vec![photo, table]))
        .part(Part::markdown(
            "text",
            t("两年的**水质达标率**都在九成以上，2026 年高出 3.4 个百分点："),
        ))
        .part(chart)
        .part(Part::new(
            "notice",
            Notice::new(t("回答被截断"))
                .text(t("达到了长度上限，可以让它接着写。"))
                .tone(Tone::Warning),
        ))
        .actions(rating(None))
}

fn requests() -> [Message; 3] {
    let change = || {
        Confirmation::new(t("允许修改文档中的 5 处格式？"))
            .text(t("只改标题字号和表格边框，不改文字。可以随时撤销。"))
    };
    let plan = Confirmation::review(t("按这个提纲改写？"))
        .text(t("批准后逐节改写，每节完成后会再给你看。"))
        .labels(t("开始改写"), t("再想想"))
        .evidence(|_, cx| {
            let colors = Colors::current(cx);
            let line = |text: &'static str| div().child(t(text));
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .p(px(12.))
                .rounded(px(8.))
                .border_1()
                .border_color(colors.choice.border)
                .text_size(px(13.))
                .child(line("1. 结论：水质达标率提高"))
                .child(line("2. 数据：两年的监测结果"))
                .child(line("3. 建议：继续扩大监测范围"))
                .into_any_element()
        });
    let assistant = |id: &str| Message::assistant(id.to_owned()).name(t("文档助手"));
    [
        assistant("requests").part(Part::new("open", change())),
        assistant("review").part(Part::new("plan", plan)),
        assistant("decided")
            .part(Part::new("sending", change().request(Request::Sending)))
            .part(Part::new("denied", change().request(Request::Denied)))
            .part(Part::new("expired", change().request(Request::Expired)))
            .part(Part::new(
                "failed",
                change().request(Request::Failed(t("网络中断，决定没有送达。").into())),
            )),
    ]
}

fn questions() -> Message {
    let tone = vec![
        AskOption::new("formal", t("正式")).note(t("用于对外发布")),
        AskOption::new("plain", t("口语")),
    ];
    let open = Question::new(vec![
        Ask::one("tone", t("用什么语气？"), tone.clone()),
        Ask::text("reader", t("读者是谁？"))
            .optional()
            .placeholder(t("例如：区里的居民")),
    ])
    .title(t("改写前想先确认"))
    .note(t("回答后才会继续。"));
    let brief = Question::new(vec![Ask::one("tone", t("用什么语气？"), tone.clone())])
        .title(t("还有一个问题"))
        .brief();
    let answered = Question::new(vec![Ask::one("tone", t("用什么语气？"), tone)])
        .title(t("改写前想先确认"))
        .asking(Asking::Answered(vec![Answer {
            ask: "tone".into(),
            chosen: vec!["formal".into()],
            text: None,
        }]));
    Message::assistant("questions")
        .name(t("文档助手"))
        .part(Part::new("open", open))
        .part(Part::new("brief", brief))
        .part(Part::new("answered", answered))
}

fn process() -> Message {
    let step = |id: &str, title: &str, progress, meta: &str| {
        let tool = Tool::new(title.to_owned()).progress(progress);
        let tool = match meta.is_empty() {
            true => tool,
            false => tool.meta(meta.to_owned()),
        };
        Part::new(id.to_owned(), tool)
    };
    let done = Process::new(t("已完成 3 个步骤"))
        .preview(t("检索资料、读取文档、核对数据"))
        .meta("8 s")
        .icon(IconName::ListTodo)
        .steps(vec![
            Part::new(
                "think",
                Reasoning::new(t("先找到监测公报，再核对两年的数据。")).meta("2 s"),
            ),
            step("search", t("检索资料"), Progress::Done, "0.6 s"),
            Part::new(
                "read",
                Tool::new(t("读取文档"))
                    .icon(IconName::FileSearch)
                    .meta("1.2 s")
                    .output(Code::new("json", "{ \"pages\": 38, \"tables\": 14 }")),
            ),
            step("check", t("核对数据"), Progress::Done, "0.4 s"),
        ]);
    let running = Process::new(t("正在处理"))
        .progress(Progress::Running)
        .meta("2 / 4")
        .steps(vec![
            step("search", t("检索资料"), Progress::Done, "0.6 s"),
            step("read", t("读取文档"), Progress::Running, ""),
            step("write", t("改写段落"), Progress::Pending, ""),
            step("save", t("写入文档"), Progress::Pending, ""),
        ]);
    Message::assistant("process")
        .mark("AI")
        .name(t("文档助手"))
        .part(Part::new("done", done))
        .part(Part::new("running", running))
        .part(Part::markdown(
            "text",
            t("监测点从 128 个增加到 143 个，水质达标率提高了 3.4 个百分点。"),
        ))
        .part(Part::new("sources", sources()))
}

fn versions() -> Message {
    Message::assistant("versions")
        .mark("AI")
        .name(t("文档助手"))
        .part(Part::markdown("text", t(ANSWERS[1])))
        .actions(rating(None))
        .branch(1, ANSWERS.len())
        .meta("14:02")
}

/// Shows in the message what was rated, decided, answered or chosen.
pub fn respond(message: &mut Message, event: &ChatEvent) {
    match event {
        ChatEvent::Branch { index, .. } => {
            let index = (*index).min(ANSWERS.len() - 1);
            message.branch = Some((index, ANSWERS.len()));
            if let Some(part) = message.part_mut("text") {
                part.content = Text::markdown(t(ANSWERS[index])).into();
            }
        }
        ChatEvent::OpenQuestion(place) => {
            let part = message.part_mut(&place.part).map(|it| &mut it.content);
            if let Some(Content::Question(it)) = part {
                it.brief = false;
            }
        }
        _ => talk::respond(message, event),
    }
}
