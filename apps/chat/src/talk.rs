//! A conversation that answers by itself, to show the chat components without a model.
mod files;

use quirekit_gallery::{fill, t};
use std::time::Duration;

use gpui_kit::{
    App, AsyncApp, Context, Entity, SharedString, Subscription, Task, WeakEntity, Window, div,
    prelude::*, px,
};
use quirekit_chat::{
    Action, Answer, Ask, AskOption, Asking, Author, Candidate, ChatControls, ChatEvent, Code,
    Composer, ComposerEvent, ComposerLook, Confirmation, Content, History, Message, MessageList,
    Notice, Part, Process, Progress, Question, Reasoning, Request, Source, Text, Tool,
};
use quirekit_ui::{
    AttachmentAction, AttachmentItem, AttachmentState, ButtonKind, Colors, ControlSize, Controls,
    IconName,
};

const THOUGHT: &str = "需要先弄清这份报告的结构，再决定改哪里。\n标题用了三种字号，二级标题有的加粗、有的没有；表格的边框也不一致。\n正文是宋体小四，行距 1.5 倍，可以保留。\n先读出全部标题和表格，列出不一致的地方，再请对方确认要不要统一。";
fn answer() -> &'static str {
    crate::in_language(
        include_str!("../assets/chat/answer.md"),
        include_str!("../assets/chat/answer.en.md"),
    )
}
const SHORT: &str = "可以。建议把**结论**放到第一段，再补两组数据：\n\n| 指标 | 2025 年 | 2026 年 |\n| --- | ---: | ---: |\n| 水质达标率 | 91.2% | 94.6% |\n| 监测点 | 128 | 143 |\n\n数据来自附件第 4 页和第 12 页。";

/// The reply on its way, and the decision it waits for.
struct Reply {
    id: SharedString,
    decided: Option<bool>,
    _task: Task<()>,
}

pub struct Talk {
    pub list: Entity<MessageList>,
    pub composer: Entity<Composer>,
    files: files::Files,
    reply: Option<Reply>,
    count: usize,
    older: usize,
    _events: [Subscription; 2],
}

pub fn rating(up: Option<bool>) -> Vec<Action> {
    vec![
        Action::new("retry", t("重新回答")).icon(IconName::RefreshCw),
        Action::new("up", t("有帮助"))
            .icon(IconName::ThumbsUp)
            .pressed(up == Some(true)),
        Action::new("down", t("没有帮助"))
            .icon(IconName::ThumbsDown)
            .pressed(up == Some(false)),
        Action::new("insert", t("插入文档"))
            .icon(IconName::FileInput)
            .minor(),
        Action::new("remove", t("删除"))
            .icon(IconName::Trash)
            .minor()
            .danger(),
    ]
}

pub fn sources() -> Vec<Source> {
    vec![
        Source::new("s1", t("江南水系年度监测公报")).origin(t("第 4 页")),
        Source::new("s2", t("河道治理技术导则")).origin("SL/T 800—2020"),
        Source::new("s3", t("旧版监测方案"))
            .origin(t("已移除"))
            .disabled(true),
    ]
}

/// What a few messages of every kind look like.
pub fn sample() -> Vec<Message> {
    let report = AttachmentItem::new("a1", t("2026 年度江南水系调查报告终稿.docx")).size(1_258_291);
    let table = AttachmentItem::new("a2", t("监测数据.xlsx")).size(86_528);
    let read = Part::new(
        "read",
        Tool::new(t("读取文档"))
            .icon(IconName::FileSearch)
            .preview(t("共 38 页、14 个表格"))
            .meta("1.2 s")
            .input(Code::new(
                "json",
                t("{\n  \"file\": \"调查报告终稿.docx\",\n  \"parts\": [\"headings\", \"tables\"]\n}"),
            ))
            .output(Code::new(
                "json",
                t("{\n  \"headings\": 46,\n  \"tables\": 14,\n  \"fonts\": [\"宋体\", \"黑体\"]\n}"),
            )),
    );
    let check = Part::new(
        "check",
        Tool::new(t("检查表格"))
            .meta("0.8 s")
            .progress(Progress::Failed(
                t("第 9 个表格有合并单元格，没有检查。").into(),
            )),
    );
    let think = Part::new("think", Reasoning::new(t(THOUGHT)).meta("6 s"));
    let asked = Question::new(vec![Ask::one(
        "scope",
        t("要统一哪些内容？"),
        vec![
            AskOption::new("headings", t("只统一标题")),
            AskOption::new("all", t("标题和表格")),
        ],
    )])
    .title(t("开始前确认一下范围"))
    .asking(Asking::Answered(vec![Answer {
        ask: "scope".into(),
        chosen: vec!["all".into()],
        text: None,
    }]));
    vec![
        Message::new("m1", Author::User)
            .part(Part::new("files", vec![report, table]))
            .part(Part::plain(
                "text",
                t("帮我看看这份报告的格式有没有问题，标题和表格要统一。"),
            )),
        Message::assistant("m2")
            .mark("AI")
            .name(t("文档助手"))
            .part(Part::new(
                "work",
                Process::new(t("已完成 3 个步骤"))
                    .preview(t("读取文档、检查表格"))
                    .meta("8 s")
                    .steps(vec![think, read, check]),
            ))
            .part(Part::new("ask", asked))
            .part(Part::markdown("text", t(SHORT)))
            .part(Part::new("sources", sources()))
            .actions(rating(Some(true)))
            .branch(1, 2)
            .meta("14:02"),
        Message::user("m3", t("把结论放到最前面")),
        Message::assistant("m4")
            .mark("AI")
            .name(t("文档助手"))
            .part(Part::markdown("text", t("已经移动了")))
            .progress(Progress::Failed(t("网络中断，回答没有写完。").into()))
            .actions(rating(None)),
    ]
}

/// Every state of the steps, the requests and the questions.
pub fn states() -> Vec<Message> {
    let tool = |id: &str, title: &str, progress| {
        Part::new(
            id.to_owned(),
            Tool::new(title.to_owned()).progress(progress),
        )
    };
    let json = |text: &str| Code::new("json", text.to_owned());
    let read = Tool::new(t("读取文档"))
        .icon(IconName::FileSearch)
        .preview(t("共 38 页、14 个表格"))
        .meta("1.2 s")
        .input(json(t(
            "{\n  \"file\": \"调查报告终稿.docx\",\n  \"parts\": [\"headings\", \"tables\"]\n}",
        )))
        .output(json(t(
            "{\n  \"headings\": 46,\n  \"tables\": 14,\n  \"fonts\": [\"宋体\", \"黑体\"]\n}",
        )));
    let failed = Progress::Failed(t("第 9 个表格有合并单元格，没有检查。").into());
    let change = || {
        Confirmation::new(t("允许修改文档中的 5 处格式？"))
            .text(t("只改标题字号和表格边框，不改文字。可以随时撤销。"))
    };
    let scope = vec![
        AskOption::new("headings", t("只统一标题")).note(t("字号、加粗与段前距")),
        AskOption::new("all", t("标题和表格")),
    ];
    let keep = vec![
        AskOption::new("cover", t("封面")),
        AskOption::new("toc", t("目录")),
    ];
    let questions = Question::new(vec![
        Ask::one("scope", t("要统一哪些内容？"), scope),
        Ask::many("keep", t("哪些地方保持原样？"), keep)
            .note(t("可以多选"))
            .custom(t("其他"))
            .optional()
            .placeholder(t("写明章节")),
        Ask::text("note", t("还有什么要说明？"))
            .optional()
            .placeholder(t("例如：图表编号不要变")),
    ])
    .title(t("开始前确认一下范围"));
    vec![
        Message::assistant("p1")
            .name(t("文档助手"))
            .part(Part::new("think", Reasoning::new(t(THOUGHT)).meta("6 s")))
            .part(Part::new("read", read))
            .part(tool("check", t("检查表格"), failed))
            .part(tool("run", t("改写段落"), Progress::Running))
            .part(tool("wait", t("写入文档"), Progress::Waiting))
            .part(Part::new(
                "notice",
                Notice::new(t("已切换到离线词典")).text(t("网络恢复后会自动更新。")),
            ))
            .part(Part::new("sources", sources()))
            .actions(rating(None))
            .meta("14:02"),
        Message::assistant("q1")
            .name(t("文档助手"))
            .part(Part::new("c1", change()))
            .part(Part::new("c2", change().request(Request::Allowed)))
            .part(Part::new("ask", questions))
            .actions(rating(None))
            .meta("14:02"),
    ]
}

/// One long conversation, for measuring.
pub fn many(count: usize) -> Vec<Message> {
    let message = |at: usize| {
        let id = format!("n{at}");
        if at.is_multiple_of(2) {
            let text = fill(t("第 {} 个问题：这一段应该怎么改？"), &[&(at / 2 + 1)]);
            return Message::user(id, text);
        }
        let tool = Tool::new(t("检索资料"))
            .meta("0.6 s")
            .output(Code::new("json", "{ \"found\": 12 }"));
        let text = match at % 10 {
            1 => answer(),
            5 => t(SHORT),
            _ => t(
                "这一段的意思已经清楚，只要把“进行了调查”改成“调查了”，句子会更短。\n\n- 保留数字\n- 去掉重复的“目前”",
            ),
        };
        Message::assistant(id)
            .part(Part::new("think", Reasoning::new(t(THOUGHT)).meta("3 s")))
            .part(Part::new("tool", tool))
            .part(Part::markdown("text", text))
            .actions(rating(None))
            .meta("09:41")
    };
    (0..count).map(message).collect()
}

/// Things that can be mentioned, found after a short wait as a search would take.
pub fn find(sign: char, text: &str, cx: &mut App) -> Task<Vec<Candidate>> {
    let all = match sign {
        '/' => vec![
            Candidate::new("polish", t("润色")).note(t("让句子更通顺")),
            Candidate::new("shorten", t("缩写")).note(t("保留要点")),
            Candidate::new("translate", t("翻译")).note(t("译成英文")),
        ],
        _ => vec![
            Candidate::new("doc:1", t("调查报告终稿"))
                .icon(IconName::FileText)
                .note(t("今天")),
            Candidate::new("doc:2", t("监测数据"))
                .icon(IconName::FileSpreadsheet)
                .note(t("昨天")),
            Candidate::new("doc:3", t("会议记录"))
                .icon(IconName::NotebookPen)
                .note(t("没有权限"))
                .disabled(true),
            Candidate::new("doc:4", t("治理方案"))
                .icon(IconName::FileText)
                .note(t("上周")),
        ],
    };
    let text = text.to_owned();
    let found = all.into_iter().filter(move |it| it.name.contains(&text));
    let found: Vec<_> = found.collect();
    cx.background_executor().spawn(async move { found })
}

/// Shows what was rated, decided or answered in the message itself.
pub fn respond(message: &mut Message, event: &ChatEvent) {
    match event {
        ChatEvent::Action { action, .. } if matches!(action.as_ref(), "up" | "down") => {
            for it in &mut message.actions {
                if it.pressed.is_some() {
                    it.pressed = Some(it.id == *action && it.pressed != Some(true));
                }
            }
        }
        ChatEvent::Decide { place, allow } => {
            let part = message.part_mut(&place.part).map(|it| &mut it.content);
            if let Some(Content::Confirmation(it)) = part {
                it.request = match allow {
                    true => Request::Allowed,
                    false => Request::Denied,
                };
            }
        }
        ChatEvent::Answer { place, answers } => {
            let part = message.part_mut(&place.part).map(|it| &mut it.content);
            if let Some(Content::Question(it)) = part {
                it.asking = Asking::Answered(answers.clone());
            }
        }
        _ => {}
    }
}

impl Talk {
    pub fn new(messages: Vec<Message>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let list = cx.new(|cx| {
            let mut list = MessageList::new(cx);
            list.set(messages, cx);
            list.set_history(History::More, cx);
            list
        });
        let composer = cx.new(|cx| Composer::new(window, cx).complete("@/", find));
        let events = [
            cx.subscribe(&list, Self::on_chat),
            cx.subscribe_in(&composer, window, Self::on_composer),
        ];
        Self {
            list,
            composer,
            files: files::Files::default(),
            reply: None,
            count: 0,
            older: 0,
            _events: events,
        }
    }

    /// Starts over with the messages it opened with.
    pub fn restart(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.stop(cx);
        self.older = 0;
        self.list.update(cx, |list, cx| {
            list.set(sample(), cx);
            list.set_history(History::More, cx);
        });
        self.composer
            .update(cx, |composer, cx| composer.clear(window, cx));
    }

    fn update(&self, id: &str, change: impl FnOnce(&mut Message), cx: &mut Context<Self>) {
        self.list.update(cx, |list, cx| {
            list.update(id, change, cx);
        });
    }

    fn on_chat(&mut self, _: Entity<MessageList>, event: &ChatEvent, cx: &mut Context<Self>) {
        match event {
            ChatEvent::Attachment {
                attachment,
                act: AttachmentAction::Open,
                ..
            } => self.open_file(attachment, cx),
            ChatEvent::LoadOlder => self.load(cx),
            ChatEvent::Branch { message, index } => {
                let index = *index;
                let text = if index == 0 {
                    t("前一个版本：先写结论，再写数据。")
                } else {
                    t(SHORT)
                };
                self.update(
                    message,
                    |message| {
                        message.branch = Some((index, 2));
                        if let Some(part) = message.part_mut("text") {
                            part.content = Text::markdown(text).into();
                        }
                    },
                    cx,
                );
            }
            ChatEvent::Decide { place, allow } => {
                self.update(&place.message, |message| respond(message, event), cx);
                if let Some(reply) = &mut self.reply {
                    reply.decided = Some(*allow);
                }
            }
            ChatEvent::Answer { place, .. } => {
                self.update(&place.message, |message| respond(message, event), cx);
            }
            ChatEvent::Action { place, action } => {
                self.update(&place.message, |message| respond(message, event), cx);
                self.act(&place.message, action, cx);
            }
            _ => {}
        }
    }

    fn act(&mut self, message: &str, action: &str, cx: &mut Context<Self>) {
        let at = self.list.read(cx).messages();
        let Some(at) = at.iter().position(|it| it.id.as_ref() == message) else {
            return;
        };
        match action {
            "remove" => self.list.update(cx, |list, cx| list.remove(at..at + 1, cx)),
            "retry" => {
                let end = self.list.read(cx).messages().len();
                self.list.update(cx, |list, cx| list.remove(at..end, cx));
                self.answer(cx);
            }
            _ => {}
        }
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        self.list
            .update(cx, |list, cx| list.set_history(History::Loading, cx));
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(500))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.older += 1;
                let page = this.older;
                let mut older = many(10);
                for message in &mut older {
                    message.id = format!("older-{page}-{}", message.id).into();
                }
                this.list.update(cx, |list, cx| {
                    list.prepend(older, cx);
                    let more = if page < 3 {
                        History::More
                    } else {
                        History::Complete
                    };
                    list.set_history(more, cx);
                });
            });
        })
        .detach();
    }

    fn on_composer(
        &mut self,
        composer: &Entity<Composer>,
        event: &ComposerEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            ComposerEvent::Submit(draft) => {
                let files = composer.read(cx).attachments().to_vec();
                self.count += 1;
                let mut message = Message::new(format!("u{}", self.count), Author::User);
                if !files.is_empty() {
                    let files = files.into_iter().map(|mut it| {
                        it.actions.retain(|act| *act == AttachmentAction::Open);
                        it.state(AttachmentState::Ready)
                    });
                    message = message.part(Part::new("files", files.collect::<Vec<_>>()));
                }
                if !draft.text.trim().is_empty() {
                    message = message.part(Part::plain("text", draft.text.trim().to_owned()));
                }
                composer.update(cx, |composer, cx| composer.clear(window, cx));
                self.list.update(cx, |list, cx| {
                    list.push(message, cx);
                    list.scroll_to_latest(cx);
                });
                self.answer(cx);
            }
            ComposerEvent::Stop => self.stop(cx),
            ComposerEvent::Files(files) => self.add_files(files, cx),
            ComposerEvent::Attachment { id, act } => self.on_file(id, *act, cx),
            _ => {}
        }
    }

    /// Lets an answer arrive in steps: thought, a tool, a request, then the text.
    pub fn answer(&mut self, cx: &mut Context<Self>) {
        self.count += 1;
        let id: SharedString = format!("r{}", self.count).into();
        let message = Message::assistant(id.clone())
            .mark("AI")
            .name(t("文档助手"))
            .progress(Progress::Pending)
            .actions(rating(None));
        self.list.update(cx, |list, cx| list.push(message, cx));
        self.composer
            .update(cx, |composer, cx| composer.set_busy(true, cx));
        let reply = id.clone();
        let task = cx.spawn(async move |this, cx| {
            let _ = play(&this, &reply, cx).await;
        });
        self.reply = Some(Reply {
            id,
            decided: None,
            _task: task,
        });
        cx.notify();
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        if let Some(reply) = self.reply.take() {
            self.update(
                &reply.id,
                |message| {
                    message.progress = Progress::Stopped;
                    for part in &mut message.parts {
                        match &mut part.content {
                            Content::Reasoning(it) if it.progress.is_live() => {
                                it.progress = Progress::Stopped;
                            }
                            Content::Tool(it) if it.progress.is_live() => {
                                it.progress = Progress::Stopped;
                            }
                            Content::Confirmation(it) if it.request == Request::Open => {
                                it.request = Request::Expired;
                            }
                            Content::Text(it) => it.arriving = false,
                            _ => {}
                        }
                    }
                },
                cx,
            );
        }
        self.composer
            .update(cx, |composer, cx| composer.set_busy(false, cx));
    }
}

async fn pause(millis: u64, cx: &AsyncApp) {
    let wait = Duration::from_millis(millis);
    cx.background_executor().timer(wait).await;
}

/// Adds `text` to a part a few characters at a time.
async fn arrive(
    this: &WeakEntity<Talk>,
    id: &str,
    part: &str,
    text: &str,
    cx: &mut AsyncApp,
) -> Option<()> {
    let letters: Vec<char> = text.chars().collect();
    for chunk in letters.chunks(6) {
        let chunk: String = chunk.iter().collect();
        this.update(cx, |this, cx| {
            this.list
                .update(cx, |list, cx| list.append(id, part, &chunk, cx));
        })
        .ok()?;
        pause(30, cx).await;
    }
    Some(())
}

async fn play(this: &WeakEntity<Talk>, id: &str, cx: &mut AsyncApp) -> Option<()> {
    async fn change(
        this: &WeakEntity<Talk>,
        id: &str,
        cx: &mut AsyncApp,
        change: impl FnOnce(&mut Message),
    ) -> Option<()> {
        this.update(cx, |this, cx| this.update(id, change, cx)).ok()
    }
    pause(700, cx).await;
    change(this, id, cx, |message| {
        message.progress = Progress::Running;
        let thought = Reasoning::new("").progress(Progress::Running);
        message.parts.push(Part::new("think", thought));
    })
    .await?;
    arrive(this, id, "think", t(THOUGHT), cx).await?;
    change(this, id, cx, |message| {
        let thought = Reasoning::new(t(THOUGHT)).meta("5 s");
        message.part_mut("think").unwrap().content = thought.into();
        let tool = Tool::new(t("读取文档"))
            .icon(IconName::FileSearch)
            .progress(Progress::Running)
            .input(Code::new("json", t("{ \"file\": \"调查报告终稿.docx\" }")));
        message.parts.push(Part::new("tool", tool));
    })
    .await?;
    pause(1600, cx).await;
    change(this, id, cx, |message| {
        let tool = Tool::new(t("读取文档"))
            .icon(IconName::FileSearch)
            .preview(t("找到 5 处不一致"))
            .meta("1.6 s")
            .input(Code::new("json", t("{ \"file\": \"调查报告终稿.docx\" }")))
            .output(Code::new("json", "{ \"headings\": 3, \"tables\": 2 }"));
        message.part_mut("tool").unwrap().content = tool.into();
        let ask = Confirmation::new(t("允许修改文档中的 5 处格式？"))
            .text(t("只改标题字号和表格边框，不改文字。可以随时撤销。"));
        message.parts.push(Part::new("allow", ask));
        message.progress = Progress::Waiting;
    })
    .await?;
    let allowed = loop {
        let decided = this.read_with(cx, |this, _| this.reply.as_ref()?.decided);
        if let Some(allowed) = decided.ok()? {
            break allowed;
        }
        pause(100, cx).await;
    };
    change(this, id, cx, |message| {
        message.progress = Progress::Running;
        message
            .parts
            .push(Part::new("text", Text::markdown("").arriving(true)));
    })
    .await?;
    let text = if allowed {
        answer()
    } else {
        t("好的，没有改动文档。需要时再告诉我。")
    };
    arrive(this, id, "text", text, cx).await?;
    change(this, id, cx, |message| {
        message.part_mut("text").unwrap().content = Text::markdown(text).into();
        if allowed {
            message.parts.push(Part::new("sources", sources()));
        }
        message.progress = Progress::Done;
        message.meta = Some(t("刚刚").into());
    })
    .await?;
    this.update(cx, |this, cx| {
        this.reply = None;
        this.composer
            .update(cx, |composer, cx| composer.set_busy(false, cx));
    })
    .ok()
}

impl Render for Talk {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::current(cx);
        let ui = match gpui_kit::is_mobile() {
            true => Controls::touch(colors),
            false => Controls::desktop(colors),
        };
        let quiet = ui.sized(ControlSize::Md);
        let mention = {
            let composer = self.composer.clone();
            quiet
                .icon_button(
                    "mention",
                    t("引用文档"),
                    IconName::AtSign,
                    ButtonKind::Ghost,
                )
                .on_click(move |_, window, cx| {
                    composer.update(cx, |it, cx| it.start_mention('@', window, cx));
                })
        };
        let clip = quiet
            .icon_button(
                "attach",
                t("添加附件"),
                IconName::Paperclip,
                ButtonKind::Ghost,
            )
            .on_click(cx.listener(|this, _, window, cx| this.pick(window, cx)));
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(div().flex_1().min_h_0().child(ui.message_list(&self.list)))
            .child(
                div().flex().justify_center().px(px(16.)).pb(px(16.)).child(
                    ui.composer(&self.composer)
                        .look(ComposerLook::Raised)
                        .compact()
                        .tool(clip)
                        .tool(mention),
                ),
            )
    }
}
