//! Discussions beside a text.
use super::*;
use crate::words::{fill, t};
use gpui_kit::{
    AppContext, Entity, Subscription, Task, TestSupportExt, component::input::TextareaState,
};
use quirekit_ui::{
    ChangeEvent, Choice, CommentEvent, CommentMention, CommentMessage, CommentPeople, CommentQuote,
};
use std::time::Duration;

pub(super) const ENTRIES: &[Entry] = &[page(
    &COMMENT,
    "评论",
    "围绕一段原文讨论，可以回复、修改和解决。",
)];

const ME: &str = "林舟";

struct Remark {
    id: usize,
    author: &'static str,
    time: String,
    body: String,
    edited: bool,
}

/// The discussion of the first example, and what is being written.
pub(in crate::docs) struct Comments {
    remarks: Vec<Remark>,
    next: usize,
    editing: Option<usize>,
    reply: Entity<TextareaState>,
    edit: Entity<TextareaState>,
    draft: Entity<TextareaState>,
    line: Entity<TextareaState>,
    lookup: Entity<TextareaState>,
    _events: Vec<Subscription>,
}

fn first() -> Vec<Remark> {
    let remark = |id, author, time: &str, body: &str| Remark {
        id,
        author,
        time: time.into(),
        body: body.into(),
        edited: false,
    };
    vec![
        remark(
            1,
            t("陈思"),
            "2026-10-15T09:20:00Z",
            t("这里的发布时间和公告不一致，需要确认。"),
        ),
        remark(
            2,
            t(ME),
            "2026-10-15T09:32:00Z",
            t("已与 [@周宁](<https://example.com/people/运营>) 核对，以公告为准。"),
        ),
    ]
}

impl Comments {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Guide>) -> Self {
        let mut field =
            |hint: &'static str| cx.new(|cx| TextareaState::new(window, cx).placeholder(hint));
        let reply = field(t("回复…"));
        let edit = field("");
        let draft = field(t("添加评论…"));
        let line = field(t("添加评论…"));
        let lookup = field(t("输入 @ 查找成员…"));
        let all = [&reply, &edit, &draft, &line, &lookup];
        let events = all.map(|field| cx.observe(field, |_, _, cx| cx.notify()));
        Self {
            remarks: first(),
            next: 3,
            editing: None,
            reply,
            edit,
            draft,
            line,
            lookup,
            _events: events.into(),
        }
    }

    fn handle(&mut self, event: &CommentEvent, window: &mut Window, cx: &mut App) {
        match event {
            CommentEvent::Reply => {
                let body = self.reply.read(cx).value().trim().to_owned();
                self.remarks.push(Remark {
                    id: self.next,
                    author: t(ME),
                    time: "2026-10-16T02:00:00Z".into(),
                    body,
                    edited: false,
                });
                self.next += 1;
                empty(&self.reply, window, cx);
            }
            CommentEvent::CancelReply => {
                empty(&self.reply, window, cx);
                window.blur(cx);
            }
            CommentEvent::StartEdit(id) => {
                let Some(remark) = self.remarks.iter().find(|one| is(one, id)) else {
                    return;
                };
                self.editing = Some(remark.id);
                let body = remark.body.clone();
                self.edit.update(cx, |edit, cx| {
                    edit.set_value(body, window, cx);
                    edit.focus(window, cx);
                });
            }
            CommentEvent::SaveEdit => {
                let body = self.edit.read(cx).value().trim().to_owned();
                let editing = self.editing.take();
                if let Some(remark) = self.remarks.iter_mut().find(|one| Some(one.id) == editing) {
                    remark.edited |= remark.body != body;
                    remark.body = body;
                }
            }
            CommentEvent::CancelEdit => self.editing = None,
            CommentEvent::Delete(id) => self.remarks.retain(|one| !is(one, id)),
            _ => {}
        }
    }

    fn reset(&mut self, window: &mut Window, cx: &mut App) {
        self.remarks = first();
        self.editing = None;
        for field in [&self.reply, &self.draft, &self.line, &self.lookup] {
            empty(field, window, cx);
        }
    }
}

fn is(remark: &Remark, id: &SharedString) -> bool {
    id.as_ref() == format!("m{}", remark.id)
}

fn empty(field: &Entity<TextareaState>, window: &mut Window, cx: &mut App) {
    field.update(cx, |field, cx| field.set_value("", window, cx));
}

/// People that can be named.
fn people() -> Vec<CommentMention> {
    [
        (t("陈思"), t("设计")),
        (t("林舟"), t("产品")),
        (t("周宁"), t("运营")),
    ]
    .map(|(name, about)| {
        CommentMention::new(name, format!("https://example.com/people/{about}")).description(about)
    })
    .into()
}

/// Asks a pretended server, which answers as the example says.
fn looked_up(outcome: usize) -> CommentPeople {
    CommentPeople::find(move |name, cx| {
        let name = name.to_lowercase();
        let wait = cx.background_executor().timer(Duration::from_millis(600));
        match outcome {
            2 => Task::ready(None),
            3 => cx.background_spawn(std::future::pending()),
            _ => cx.background_spawn(async move {
                wait.await;
                let found = people()
                    .into_iter()
                    .filter(|one| one.name().contains(&name));
                Some(found.filter(|_| outcome == 0).collect())
            }),
        }
    })
}

static COMMENT: Sheet = Sheet {
    name: "Comment",
    signature: "ui.comment_thread(key, messages, on)\nui.comment_draft(&input, submit, cancel)\nui.comment_rail(id)\nui.change_card(key, author, kind, text, on)",
    usage: "用于文档批注和审阅。与正文无关的对话使用聊天组件。",
    pointer: "点卡片展开讨论并定位原文。悬停时，时间的位置换成可用的操作。",
    keyboard: &[
        ("⌘/Ctrl + Enter", "发送正在写的内容。"),
        ("@", "提到成员。用上下键选择，Enter 或 Tab 填入。"),
        ("Esc", "先收起成员列表，再按取消输入。"),
        ("Enter / Space", "焦点在作者上时展开讨论。"),
    ],
    sizes: "卡片圆角 6，内边距 8 × 12，头像 20。输入框随内容增高，回复最多 4 行，评论最多 6 行。",
    parameters: &[
        ("key", "Into<SharedString>", "必填", "讨论的稳定标识。"),
        (
            "messages",
            "IntoIterator<CommentMessage>",
            "必填",
            "第一条是评论本身，其余是回复。",
        ),
        (
            "on",
            "&CommentEvent",
            "必填",
            "展开、解决、回复、修改、删除或打开成员链接的请求。",
        ),
        (".about", "Option<CommentQuote>", "无", "评论的原文或位置。"),
        (".active", "bool", "false", "展开全部回复和回复框。"),
        (".resolvable", "bool", "false", "可以解决和重新打开。"),
        (".resolved", "bool", "false", "已经解决。"),
        (
            ".reply",
            "Option<Entity<TextareaState>>",
            "不能回复",
            "正在写的回复，由宿主保存。",
        ),
        (
            ".edit",
            "Option<(SharedString, Entity<TextareaState>)>",
            "无",
            "正在修改的一条和它的内容。",
        ),
        (
            ".mentions",
            "Into<CommentPeople>",
            "无",
            "可以提到的成员。可以直接给出，也可以用 CommentPeople::find 在输入后查找。",
        ),
        (
            ".position",
            "at, of",
            "无",
            "第几条，共几条。展开时显示前后切换。",
        ),
        (".plain", "—", "卡片", "不带边框，用于列表。"),
        (
            "draft.refused",
            "Option<SharedString>",
            "无",
            "不能在这里评论的原因。",
        ),
        (
            "draft.asks",
            "title, hint",
            "无",
            "带标题和提示的浮起卡片，用在文档旁。",
        ),
        (
            "change.ink",
            "Rgba",
            "主色",
            "审阅人的颜色，与正文中的标记一致。",
        ),
        (
            "change.selected",
            "bool",
            "false",
            "选中后显示前后切换、接受和拒绝。",
        ),
        (
            "change.fixed",
            "bool",
            "false",
            "只能查看，不能接受或拒绝。",
        ),
        (
            "rail.item",
            "id, top, card",
            "无",
            "按原文的位置放一张卡片，重叠时下移。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let talk = &kit.comments;
        let narrow = || div().w_full().max_w(px(288.)).mx_auto();
        let messages = talk.remarks.iter().enumerate().map(|(at, one)| {
            CommentMessage::new(
                format!("m{}", one.id),
                one.author,
                one.time.clone(),
                one.body.clone(),
            )
            .edited(one.edited)
            .editable(one.author == t(ME))
            .deletable(one.author == t(ME) && at > 0)
        });
        let thread = ui
            .comment_thread(
                "demo",
                messages,
                cx.listener(|g, event: &CommentEvent, window, cx| {
                    let kit = &mut g.samples.kit;
                    match event {
                        CommentEvent::Activate => kit.put("comment.active", 1.),
                        CommentEvent::Resolve => kit.put("comment.resolved", 1.),
                        CommentEvent::Reopen => kit.put("comment.resolved", 0.),
                        CommentEvent::OpenMention(url) => {
                            kit.put_names("comment.opened", std::slice::from_ref(url));
                        }
                        event => kit.comments.handle(event, window, cx),
                    }
                    cx.notify();
                }),
            )
            .about(Some(CommentQuote::Text(
                t("新版本将于 10 月 20 日发布").into(),
            )))
            .active(kit.is("comment.active", true))
            .resolved(kit.is("comment.resolved", false))
            .resolvable(true)
            .mentions(people())
            .reply(Some(talk.reply.clone()))
            .edit(
                talk.editing
                    .map(|id| (format!("m{id}").into(), talk.edit.clone())),
            );
        let clear = |field: &Entity<TextareaState>| {
            let field = field.clone();
            move |window: &mut Window, cx: &mut App| empty(&field, window, cx)
        };
        let draft = ui
            .comment_draft(&talk.draft, clear(&talk.draft), clear(&talk.draft))
            .author(t(ME))
            .about(Some(CommentQuote::Point))
            .mentions(people());
        let line = ui
            .comment_draft(&talk.line, clear(&talk.line), clear(&talk.line))
            .plain()
            .mentions(people());
        let outcome = kit.index("comment.lookup", 0);
        let outcomes = [
            (t("找到"), 0),
            (t("没有匹配"), 1),
            (t("失败"), 2),
            (t("一直查找"), 3),
        ];
        let lookup = div()
            .id("comment-find")
            .test_support()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(row(0.).justify_start().child(ui.segmented(
                "comment-lookup",
                t("模拟结果"),
                outcomes.map(|(name, at)| Choice::new(("comment-lookup", at), at, name)),
                &outcome,
                super::state::index(cx, "comment.lookup"),
            )))
            .child(
                ui.comment_draft(&talk.lookup, clear(&talk.lookup), clear(&talk.lookup))
                    .author(t(ME))
                    .mentions(looked_up(outcome)),
            );
        let opened = kit.names("comment.opened", &[]).first().cloned();
        let opened = opened.map(|url| {
            let url = SharedString::from(fill(t("打开 {}"), &[&url]));
            div()
                .id("comment-opened")
                .test_support()
                .aria_label(url.clone())
                .child(text(ui, url))
        });
        let chosen = kit.index("state.active", usize::MAX);
        let done = kit.is("state.done", true);
        let state = |at: usize, key: &'static str, about: CommentQuote| {
            let message = CommentMessage::new(
                key,
                t("陈思"),
                "2026-09-02T08:00:00Z",
                t("请补充数据来源。"),
            );
            let on = cx.listener(move |g, event: &CommentEvent, _, cx| {
                let kit = &mut g.samples.kit;
                match event {
                    CommentEvent::Activate => kit.put("state.active", at as f32),
                    CommentEvent::Resolve => kit.put("state.done", 1.),
                    CommentEvent::Reopen => kit.put("state.done", 0.),
                    _ => return,
                }
                cx.notify();
            });
            ui.comment_thread(key, [message], on)
                .about(Some(about))
                .active(chosen == at)
        };
        let quoted = || CommentQuote::Text(t("第三季度的增长主要来自海外市场").into());
        let open = kit.index("comment.rail", 0);
        let rail = [
            ("rail-a", 16., t("目标用户"), t("是否包含企业管理员？")),
            ("rail-b", 40., t("核心场景"), t("建议补一个离线场景。")),
            ("rail-c", 260., t("风险"), t("依赖的接口还没有排期。")),
        ];
        let rail = rail.into_iter().enumerate().fold(
            ui.comment_rail("demo-rail").height(320.),
            |rail, (at, (key, top, about, body))| {
                let message = CommentMessage::new(key, t("陈思"), "2026-10-15T09:00:00Z", body);
                let card = ui
                    .comment_thread(
                        key,
                        [message],
                        cx.listener(move |g, _: &CommentEvent, _, cx| {
                            g.samples.kit.put("comment.rail", at as f32);
                            cx.notify();
                        }),
                    )
                    .about(Some(CommentQuote::Text(about.into())))
                    .active(open == at);
                rail.item(format!("{key}-place"), top, card)
            },
        );
        let chosen_change = kit.index("change.chosen", 0);
        let expanded = kit.is("change.expanded", false);
        let long = t(
            "项目分三期交付：第一期完成文档编辑，第二期接入审阅与协作，第三期支持离线使用，并在每期结束后留出两周用于试用和修正。",
        );
        let changes = [
            (t("林舟"), t("插入"), t("第二阶段于 11 月上线"), 0xd13438ff),
            (t("陈思"), t("删除"), long, 0x0078d4ff),
            (t("周宁"), t("格式"), t("字体：加粗"), 0x5c2e91ff),
        ];
        let changes = changes
            .into_iter()
            .enumerate()
            .map(|(at, (author, kind, text, ink))| {
                let on = cx.listener(move |g, event: &ChangeEvent, _, cx| {
                    let kit = &mut g.samples.kit;
                    match event {
                        ChangeEvent::Activate => kit.put("change.chosen", at as f32),
                        ChangeEvent::Previous => kit.put("change.chosen", at as f32 - 1.),
                        ChangeEvent::Next => kit.put("change.chosen", at as f32 + 1.),
                        ChangeEvent::Expand(all) => {
                            kit.put("change.expanded", f32::from(u8::from(*all)));
                        }
                        ChangeEvent::Accept | ChangeEvent::Reject | ChangeEvent::TakeApart => {
                            return;
                        }
                    }
                    cx.notify();
                });
                ui.change_card(
                    format!("demo-{at}"),
                    author,
                    kind,
                    text,
                    move |event, window, cx| on(&event, window, cx),
                )
                .time("2026-10-15T09:00:00Z")
                .ink(gpui_kit::rgba(ink))
                .by_assistant(at == 2)
                .selected(chosen_change == at)
                .expanded(expanded)
                .steps(at > 0, at < 2)
            });
        vec![
            story(
                "回复与解决",
                "输入 @ 可以提到成员。悬停回复，修改或删除自己写的内容。",
                "ui.comment_thread(\"t1\", messages, on_event)\n    .about(Some(CommentQuote::Text(quote)))\n    .active(self.active)\n    .resolvable(true)\n    .reply(Some(self.reply.clone()))",
                narrow()
                    .flex()
                    .flex_col()
                    .gap(px(16.))
                    .child(thread)
                    .children(opened),
                |g, window, cx| {
                    g.samples.kit.clear("comment.");
                    g.samples.kit.comments.reset(window, cx);
                },
            ),
            story(
                "写一条评论",
                "卡片跟随原文；不带边框的放在列表下方，有内容后显示按钮。",
                "ui.comment_draft(&self.draft, submit, cancel)\n    .author(\"林舟\")\n    .about(Some(CommentQuote::Point))",
                narrow()
                    .flex()
                    .flex_col()
                    .gap(px(16.))
                    .child(draft)
                    .child(line),
                |g, window, cx| g.samples.kit.comments.reset(window, cx),
            ),
            story(
                "查找成员",
                "成员由服务端提供时，在输入后查找。失败后点击输入框重试。",
                "ui.comment_draft(&self.draft, submit, cancel)\n    .mentions(CommentPeople::find(|name, cx| {\n        find_members(name, cx) // 返回 Task<Option<Vec<CommentMention>>>\n    }))",
                narrow().max_w(px(352.)).child(lookup),
                |g, window, cx| {
                    g.samples.kit.clear("comment.lookup");
                    g.samples.kit.comments.reset(window, cx);
                },
            ),
            story(
                "状态",
                "已解决、原文已删除，以及不带边框的样子。",
                "ui.comment_thread(\"t2\", messages, on_event)\n    .about(Some(CommentQuote::Deleted))\n    .resolved(true)",
                narrow()
                    .flex()
                    .flex_col()
                    .gap(px(16.))
                    .child(
                        state(0, "state-done", quoted())
                            .resolved(done)
                            .resolvable(true),
                    )
                    .child(state(1, "state-gone", CommentQuote::Deleted))
                    .child(state(2, "state-plain", quoted()).plain()),
                |g, _, _| g.samples.kit.clear("state."),
            ),
            story(
                "排在正文旁",
                "相邻的两条离得太近，第二张会往下移。点开任意一条。",
                "ui.comment_rail(\"rail\")\n    .height(self.document_height)\n    .item(\"a\", 16., first)\n    .item(\"b\", 40., second)",
                div().w(px(240.)).max_w_full().mx_auto().child(rail),
                |g, _, _| g.samples.kit.clear("comment.rail"),
            ),
            story(
                "修订",
                "谁改了什么。左侧的颜色与正文中的标记一致，选中后可以接受或拒绝，较长的文字可以展开。",
                "ui.change_card(\"c1\", \"林舟\", \"插入\", text, on_event)\n    .ink(reviewer_color)\n    .selected(self.chosen)",
                div()
                    .w_full()
                    .max_w(px(316.))
                    .mx_auto()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .children(changes),
                |g, _, _| g.samples.kit.clear("change."),
            ),
        ]
    },
};
