//! Pages of the pieces around a message: actions, requests, processes and the controls.
use super::{samples, shown};
use crate::{Samples, talk::rating};
use gpui_kit::{ClickEvent, div, prelude::*, px};
use quirekit_chat::{ChatControls, Part, Source};
use quirekit_gallery::{Guide, PRESS, Sheet, keep, story, t};
use quirekit_ui::Controls;

fn reset(g: &mut Guide, _: &mut gpui_kit::Window, _: &mut gpui_kit::Context<Guide>) {
    let samples = g.extra_mut::<Samples>();
    samples.messages = samples::all();
    (samples.rated, samples.version, samples.busy) = (None, 1, false);
}

pub static ACTIONS: Sheet = Sheet {
    name: "MessageActions",
    signature: "ui.message_actions(id, actions, select)\nui.branches(id, index, count, change)",
    usage: "消息里的操作由 Message 的 actions 和 branch 给出。在消息之外放置时单独使用这两个组件。",
    pointer: "点击按钮报告操作的标识。次要的操作收在“更多”菜单里，按下的评价再点一次取消。",
    keyboard: PRESS,
    sizes: "按钮 24 × 24，图标 14，按钮间距 4。版本号字号 12。",
    parameters: &[
        (
            "actions",
            "Vec<Action>",
            "必填",
            "Action::new(id, label)，用 .icon、.minor、.pressed、.danger 与 .when 设置。",
        ),
        (
            "select",
            "Fn(&SharedString, …)",
            "必填",
            "收到被点击操作的标识，由宿主执行并更新数据。",
        ),
        (
            ".copy",
            "SharedString",
            "无",
            "在最前面放一个复制按钮。消息里由 Message::copy 控制。",
        ),
        (
            ".live",
            "bool",
            "false",
            "消息还在生成。只显示 When::Live 与 When::Always 的操作。",
        ),
        (
            "index / count",
            "usize",
            "必填",
            "当前版本从零数起，以及版本总数。只有一个版本时不显示。",
        ),
        (
            "Message::branch",
            "(usize, usize)",
            "无",
            "在消息里显示版本切换，点击时报告 ChatEvent::Branch。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let samples = g.extra::<Samples>();
        let rate = cx.listener(|g, id: &gpui_kit::SharedString, _, cx| {
            let samples = g.extra_mut::<Samples>();
            samples.rated = match id.as_ref() {
                "up" if samples.rated != Some(true) => Some(true),
                "down" if samples.rated != Some(false) => Some(false),
                "up" | "down" => None,
                _ => samples.rated,
            };
            cx.notify();
        });
        let change = cx.listener(|g, index: &usize, _, cx| {
            g.extra_mut::<Samples>().version = *index;
            cx.notify();
        });
        vec![
            story(
                "消息里的操作与版本",
                "点赞、切换版本都只报告事件，宿主改了消息之后才变化。",
                "Message::assistant(\"m1\")\n    .part(Part::markdown(\"text\", answer))\n    .actions(vec![Action::new(\"retry\", \"重新回答\").icon(IconName::RefreshCw)])\n    .branch(1, 3)",
                div().w_full().child(shown(g, ui, cx, samples::VERSIONS)),
                reset,
            ),
            story(
                "单独的操作栏",
                "复制在最前面，次要的操作收在“更多”里，危险的操作显示为红色。",
                "ui.message_actions(\"actions\", actions, |id, _, cx| rate(id, cx))\n    .copy(message.text())",
                ui.message_actions("actions", rating(samples.rated), move |id, w, cx| {
                    rate(id, w, cx)
                })
                .copy(t("建议把结论放到第一段。")),
                reset,
            ),
            story(
                "单独的版本切换",
                "第一个版本没有“上一个”，最后一个没有“下一个”。",
                "ui.branches(\"versions\", index, 3, |index, _, cx| show(*index, cx))",
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        ui.branches("versions", samples.version, 3, move |at, w, cx| {
                            change(at, w, cx)
                        }),
                    )
                    .child(versions(ui, samples.version)),
                reset,
            ),
        ]
    },
};

fn versions(ui: Controls, at: usize) -> impl IntoElement {
    const TEXTS: [&str; 3] = ["先写结论。", "结论放在第一段。", "结论和数据都放在第一段。"];
    div()
        .text_size(px(13.))
        .text_color(ui.colors().text)
        .child(t(TEXTS[at.min(2)]))
}

pub static REQUESTS: Sheet = Sheet {
    name: "Confirmation",
    signature: "Part::new(id, Confirmation::new(title))\nPart::new(id, Question::new(fields))",
    usage: "要修改文档、调用外部服务或花费额度之前请读者确认。需要先问清几件事时用提问卡片。",
    pointer: "点击允许或拒绝、提交回答都只报告事件，宿主改了 request 或 asking 之后才显示结果。",
    keyboard: &[
        ("Tab", "在选项、输入框和按钮之间移动。"),
        ("Space / Enter", "选中选项或按下按钮。"),
    ],
    sizes: "卡片内边距 14 × 16，圆角 12。按钮高 28，选项行高 36。",
    parameters: &[
        (
            "Confirmation::new / review",
            "Into<SharedString>",
            "必填",
            "review 用于先读一份方案再批准，按钮显示为“批准”。",
        ),
        (
            ".request",
            "Request",
            "Open",
            "Open、Sending、Allowed、Denied、Expired，或 Failed(原因) 时可以再决定一次。",
        ),
        (
            ".labels / .evidence",
            "—",
            "允许、拒绝",
            "按钮的文字，以及放在说明和按钮之间、供判断的内容。",
        ),
        (
            "Ask::one / many / text",
            "Ask",
            "必填",
            "单选、多选或文字。.custom 加一个“其他”，.optional 允许不答。",
        ),
        (
            ".asking",
            "Asking",
            "Open",
            "Open、Sending、Answered(回答)、Expired，或 Failed(原因) 时保留已填内容。",
        ),
        (
            ".brief",
            "—",
            "展开",
            "只显示一个按钮，点击报告 ChatEvent::OpenQuestion，由宿主在别处显示问题。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        vec![
            story(
                "允许或拒绝",
                "点击后只报告结果，宿主改了 request 之后才变成已允许或已拒绝。",
                "Part::new(\"allow\", Confirmation::new(\"允许修改？\").text(detail))",
                div().w_full().child(shown(g, ui, cx, samples::REQUESTS)),
                reset,
            ),
            story(
                "先读后批准",
                "方案放在说明和按钮之间，按钮按它做的事命名。",
                "Part::new(\"plan\", Confirmation::review(\"按这个提纲改写？\")\n    .labels(\"开始改写\", \"再想想\")\n    .evidence(|_, cx| outline(cx)))",
                div().w_full().child(shown(g, ui, cx, samples::REVIEW)),
                reset,
            ),
            story(
                "确认的状态",
                "发送中不能再点，过期的不再询问，失败时可以重新决定。",
                "Confirmation::new(\"允许修改？\").request(Request::Sending)\nConfirmation::new(\"允许修改？\").request(Request::Failed(reason))",
                div().w_full().child(shown(g, ui, cx, samples::DECIDED)),
                reset,
            ),
            story(
                "提问卡片",
                "选好后提交。收起成按钮的问题点击后在原处展开，已回答的显示选中的内容。",
                "Part::new(\"ask\", Question::new(vec![\n    Ask::one(\"tone\", \"用什么语气？\", options),\n    Ask::text(\"reader\", \"读者是谁？\").optional(),\n]).title(\"改写前想先确认\"))",
                div().w_full().child(shown(g, ui, cx, samples::QUESTIONS)),
                reset,
            ),
            story(
                "同一条消息里的多个请求",
                "确认和提问可以和步骤放在一起，各自报告各自的结果。",
                "Message::assistant(\"m1\")\n    .part(Part::new(\"c1\", Confirmation::new(\"允许修改？\")))\n    .part(Part::new(\"ask\", Question::new(fields)))",
                div().w_full().child(shown(g, ui, cx, samples::ASKED)),
                reset,
            ),
        ]
    },
};

pub static PROCESS: Sheet = Sheet {
    name: "Process",
    signature: "Part::new(id, Process::new(title).steps(steps))\nPart::new(id, sources)",
    usage: "步骤多时收进一个处理过程，只露出一行概要。回答依据的文件或网页放在来源里，读者可以逐个打开。",
    pointer: "点击概要展开或收起步骤，点击步骤查看输入与输出。点击来源报告 ChatEvent::Source。",
    keyboard: PRESS,
    sizes: "概要与步骤行高 28，步骤缩进 20。来源每行高 32，最多先显示 3 个。",
    parameters: &[
        (
            "Process::new",
            "Into<SharedString>",
            "必填",
            "概要的标题，用 .steps 放入 Reasoning、Tool 或更深一层的 Process。",
        ),
        (
            ".progress",
            "Progress",
            "Done",
            "Pending、Running、Waiting、Done、Stopped、Unknown 或 Failed(原因)。",
        ),
        (
            ".preview / .meta / .icon",
            "—",
            "无",
            "标题旁的摘要，行尾的用时或计数，以及标题前的图标。",
        ),
        (
            ".open",
            "bool",
            "false",
            "一开始展开。读者展开或收起后以读者为准。",
        ),
        (
            "Source::new",
            "Into<SharedString>",
            "必填",
            "标识和标题，用 .origin 写出处，.note 写说明，.disabled 表示已不可打开。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        vec![
            story(
                "处理过程与来源",
                "点击概要展开每一步，进行中的过程显示进度。来源排在回答后面。",
                "Part::new(\"work\", Process::new(\"已完成 3 个步骤\")\n    .preview(\"检索资料、读取文档、核对数据\")\n    .steps(vec![think, search, read, check]))\nPart::new(\"sources\", vec![Source::new(\"s1\", \"江南水系年度监测公报\").origin(\"第 4 页\")])",
                div().w_full().child(shown(g, ui, cx, samples::PROCESS)),
                reset,
            ),
            story(
                "单独的来源",
                "不在消息里时也能列出来源，已移除的来源不能打开。",
                "ui.part(Part::new(\"sources\", sources))",
                ui.part(Part::new(
                    "sources",
                    vec![
                        Source::new("s1", t("江南水系年度监测公报"))
                            .origin(t("第 4 页"))
                            .note(t("水质达标率与监测点数量")),
                        Source::new("s2", t("河道治理技术导则")).origin("SL/T 800—2020"),
                        Source::new("s3", t("旧版监测方案"))
                            .origin(t("已移除"))
                            .disabled(true),
                    ],
                )),
                keep,
            ),
        ]
    },
};

pub static CONTROLS: Sheet = Sheet {
    name: "ChatControls",
    signature: "use quirekit_chat::ChatControls;\nui.message_list(&list)\nui.message(message)\nui.part(part)\nui.composer(&composer)\nui.message_actions(id, actions, select)\nui.branches(id, index, count, change)\nui.send_button(id, busy)",
    usage: "引入这个 trait 后，Controls 就能画对话。组件只显示宿主给的数据并报告事件，不连接模型，也不保存对话。",
    pointer: "各方法的交互见对应的页面。",
    keyboard: PRESS,
    sizes: "随 Controls 的密度变化：桌面按钮高 28，触屏高 36。",
    parameters: &[
        (
            "Controls",
            "Controls",
            "必填",
            "Controls::desktop 或 Controls::touch，传入当前主题色。",
        ),
        (
            "ChatEvent",
            "enum",
            "—",
            "Action、Branch、Decide、Answer、OpenQuestion、Attachment、Source、Link、LoadOlder 与 Following。",
        ),
        (
            "ComposerEvent",
            "enum",
            "—",
            "Change、Submit(Draft)、Stop、Files 与 Attachment。",
        ),
        (
            "send_button",
            "bool",
            "必填",
            "busy 为 true 时显示停止，用于生成中的回答。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let busy = g.extra::<Samples>().busy;
        let toggle = cx.listener(|g, _: &ClickEvent, _, cx| {
            let samples = g.extra_mut::<Samples>();
            samples.busy = !samples.busy;
            cx.notify();
        });
        vec![
            story(
                "发送与停止",
                "点击在发送和停止之间切换，宿主据此开始或停止生成。",
                "ui.send_button(\"send\", busy).on_click(|_, _, cx| toggle(cx))",
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(ui.send_button("send", busy).on_click(toggle))
                    .child(div().text_size(px(13.)).text_color(ui.colors().text).child(
                        match busy {
                            true => t("正在生成回答"),
                            false => t("等待发送"),
                        },
                    )),
                reset,
            ),
            story(
                "组合到面板里",
                "一个片段、一行操作和一个输入框，就能拼出侧栏里的小助手。",
                "div()\n    .child(ui.part(Part::markdown(\"text\", answer)))\n    .child(ui.message_actions(\"actions\", actions, select).copy(answer))\n    .child(ui.composer(&composer).compact())",
                div()
                    .w_full()
                    .max_w(px(420.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .p(px(16.))
                    .rounded(px(12.))
                    .border_1()
                    .border_color(ui.colors().choice.border)
                    .child(ui.part(Part::markdown(
                        "text",
                        t("这一节可以删去两处重复的“目前”，句子会更短。"),
                    )))
                    .child(
                        ui.message_actions("panel-actions", rating(None), |_, _, _| {})
                            .copy(t("这一节可以删去两处重复的“目前”，句子会更短。")),
                    )
                    .child(ui.composer(&g.extra::<Samples>().panel).compact()),
                keep,
            ),
        ]
    },
};
