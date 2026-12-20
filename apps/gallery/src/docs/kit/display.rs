use super::*;
use crate::words::t;
use gpui_kit::Axis;
use quirekit_ui::{ButtonKind, CardLook, ControlSize, Fill, IconName, Presence, Tone, tool_button};

pub(super) const ENTRIES: &[Entry] = &[
    page(&BADGE, "徽标", "显示数量或简短状态。"),
    page(&TAG, "标签", "标记关键词，可以带图标，也可以移除。"),
    page(&KBD, "按键", "用键帽表示快捷键。"),
    page(&AVATAR, "头像", "显示成员头像、在线状态和成员组。"),
    page(&CARD, "卡片", "把属于同一主题的内容放在一起。"),
    page(&STATISTIC, "统计数值", "突出一个数字，并说明它的变化。"),
    page(
        &DESCRIPTIONS,
        "描述列表",
        "成对展示名称和内容，适合文件属性。",
    ),
    page(&TIMELINE, "时间线", "按先后顺序展示发生过的事。"),
    page(&CAROUSEL, "轮播", "在同一位置逐页查看内容。"),
];

const TONES: [(Tone, &str); 6] = [
    (Tone::Neutral, "草稿"),
    (Tone::Primary, "审阅中"),
    (Tone::Info, "有更新"),
    (Tone::Success, "已发布"),
    (Tone::Warning, "即将到期"),
    (Tone::Danger, "已拒绝"),
];

static BADGE: Sheet = Sheet {
    name: "Badge",
    signature: "ui.badge(t(text))\nui.count(value, limit)",
    usage: "用于未读数量和文档状态。需要点击或移除时使用标签。",
    pointer: "徽标不响应点击，指针保持不变。",
    keyboard: STILL,
    sizes: "桌面高 18，小尺寸 16，大尺寸 20。字号 12。",
    parameters: &[
        (
            "text",
            "Into<SharedString>",
            "必填",
            "状态文字，尽量不超过四个字。",
        ),
        (
            "limit",
            "usize",
            "必填",
            "数量超过上限时显示为“99+”的形式。",
        ),
        TONE,
        FILL,
        (".dot", "—", "无", "在文字前显示圆点，适合与列表混排。"),
        SIZED,
    ],
    stories: |_, l, _| {
        let ui = l.ui;
        let line = |fill| {
            row(8.).children(TONES.map(|(tone, text)| ui.badge(t(text)).tone(tone).fill(fill)))
        };
        vec![
            story(
                "状态颜色",
                "三行依次是浅底、描边和实底。一处界面只用一种，重要状态才用实底。",
                "ui.badge(\"已发布\").tone(Tone::Success)\nui.badge(\"已发布\").tone(Tone::Success).fill(Fill::Solid)",
                column(12.)
                    .child(line(Fill::Soft))
                    .child(line(Fill::Outline))
                    .child(line(Fill::Solid)),
                keep,
            ),
            story(
                "数量与圆点",
                "数量超过上限时显示加号。圆点与文字一起出现，不单靠颜色表达状态。",
                "ui.count(128, 99)\nui.badge(\"在线\").tone(Tone::Success).dot()",
                row(14.)
                    .child(ui.count(3, 99))
                    .child(ui.count(128, 99))
                    .child(ui.badge(t("在线")).tone(Tone::Success).dot())
                    .child(ui.badge(t("同步中")).tone(Tone::Info).dot())
                    .child(ui.sized(ControlSize::Lg).count(24, 99)),
                keep,
            ),
        ]
    },
};

static TAG: Sheet = Sheet {
    name: "Tag",
    signature: "ui.tag(id, label)",
    usage: "用于文档分类和筛选条件。只显示状态时使用徽标。",
    pointer: "标签本身不响应点击。移除按钮显示手形，悬停时加深。",
    keyboard: &[
        ("Tab", "聚焦移除按钮。没有移除按钮的标签不接收焦点。"),
        ("Space / Enter", "移除当前标签。"),
    ],
    sizes: "高度比同尺寸控件小 4，默认 24。文字过长时截断。",
    parameters: &[
        ID,
        LABEL,
        TONE,
        FILL,
        (".icon", "IconName", "无", "在文字前添加图标。"),
        (".pill", "—", "圆角 5", "改为两端全圆。"),
        (
            ".on_close",
            "Fn",
            "未绑定",
            "显示移除按钮，由宿主从列表中删除。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let gone = g.samples.kit.set("tag.closed", &[]);
        let words = [t("苏州"), t("园林"), t("清晨"), t("散步")];
        vec![
            story(
                "移除标签",
                "点击叉号移除标签，重置后恢复。",
                "ui.tag((\"tag\", at), word)\n    .on_close(move |window, cx| remove(at, window, cx))",
                row(8.).min_h(px(28.)).children(
                    words
                        .into_iter()
                        .enumerate()
                        .filter(|(at, _)| !gone.contains(at))
                        .map(|(at, word)| {
                            ui.tag(("demo-tag", at), word)
                                .on_close(act(cx, move |g, _, _| {
                                    g.samples.kit.toggle("tag.closed", &[], at);
                                }))
                        }),
                ),
                |g, _, _| g.samples.kit.clear("tag."),
            ),
            story(
                "颜色、图标与圆角",
                "颜色用来区分类别。同一组标签保持相同的圆角和填充方式。",
                "ui.tag(\"place\", \"苏州\").icon(IconName::Flag).tone(Tone::Info)\nui.tag(\"done\", \"已完成\").tone(Tone::Success).pill()",
                column(12.)
                    .child(
                        row(8.)
                            .child(
                                ui.tag("place", t("苏州"))
                                    .icon(IconName::Flag)
                                    .tone(Tone::Info),
                            )
                            .child(ui.tag("topic", t("摄影")).icon(IconName::Camera))
                            .child(
                                ui.tag("day", t("两日"))
                                    .icon(IconName::Clock)
                                    .tone(Tone::Warning),
                            ),
                    )
                    .child(row(8.).children(TONES.into_iter().enumerate().map(
                        |(at, (tone, text))| ui.tag(("pill", at), t(text)).tone(tone).pill(),
                    ))),
                keep,
            ),
        ]
    },
};

static KBD: Sheet = Sheet {
    name: "Kbd",
    signature: "ui.kbd([key, …])",
    usage: "用于帮助说明和命令列表。按钮的快捷键写进悬停提示。",
    pointer: "键帽不响应点击，指针保持不变。",
    keyboard: STILL,
    sizes: "键帽高 21，大尺寸 25。底部较深的一线表示厚度。",
    parameters: &[
        (
            "keys",
            "IntoIterator",
            "必填",
            "每个按键一项，按按下的顺序排列。",
        ),
        SIZED,
    ],
    stories: |_, l, _| {
        let ui = l.ui;
        let help = [
            (t("搜索"), vec!["⌘", "K"]),
            (t("粘贴为纯文本"), vec!["⇧", "⌘", "V"]),
            (t("插入换行"), vec!["Shift", "Enter"]),
        ];
        vec![
            story(
                "快捷键列表",
                "说明在左，按键在右，方便对照。",
                "ui.kbd([\"⇧\", \"⌘\", \"V\"])",
                column(10.).max_w(WIDE).children(help.map(|(name, keys)| {
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .text_size(px(13.))
                        .child(name)
                        .child(ui.kbd(keys))
                })),
                keep,
            ),
            story(
                "不同尺寸",
                "键帽跟随当前控件尺寸，可以直接放进说明文字。",
                "ui.sized(ControlSize::Lg).kbd([\"⌘\", \"S\"])",
                row(16.)
                    .child(ui.sized(ControlSize::Sm).kbd(["⌘", "S"]))
                    .child(ui.sized(ControlSize::Lg).kbd(["⌘", "S"]))
                    .child(ui.kbd(["Esc"])),
                keep,
            ),
        ]
    },
};

const PEOPLE: [&str; 6] = ["林知夏", "周远", "Mia", "陈默", "苏禾", "Alex"];

static AVATAR: Sheet = Sheet {
    name: "Avatar",
    signature: "ui.avatar(t(name))\nui.avatar_group(people, limit)",
    usage: "用于评论、协作者和成员列表。没有照片时，中文显示姓名的末两个字，英文显示前两个词的首字母。",
    pointer: "头像本身不响应点击。需要操作时放进按钮，详细资料可用悬停卡片。",
    keyboard: STILL,
    sizes: "默认 32，可用 .side 设置任意边长。在线标记约为边长的三成。",
    parameters: &[
        (
            "name",
            "Into<SharedString>",
            "必填",
            "用于读屏和缩写。同一姓名的底色始终相同。",
        ),
        (
            ".image",
            "Into<ImageSource>",
            "无",
            "显示照片，裁切后填满头像。",
        ),
        (".presence", "Presence", "无", "在线、离开、忙碌或离线。"),
        (".side", "f32", "32", "头像边长。"),
        (".square", "—", "圆形", "改为圆角方形，适合团队和空间。"),
        (
            "limit",
            "usize",
            "必填",
            "成员组最多显示的人数，其余合并为数字。",
        ),
    ],
    stories: |_, l, _| {
        let ui = l.ui;
        vec![
            story(
                "在线状态",
                "圆点表示在线、离开、忙碌与离线，读屏软件会一起读出。",
                "ui.avatar(\"林知夏\").presence(Presence::Online)\nui.avatar(\"设计组\").square()",
                row(16.)
                    .child(ui.avatar(t("林知夏")).side(40.).presence(Presence::Online))
                    .child(ui.avatar(t("周远")).side(40.).presence(Presence::Away))
                    .child(ui.avatar("Mia").side(40.).presence(Presence::Busy))
                    .child(ui.avatar(t("陈默")).side(40.).presence(Presence::Offline))
                    .child(ui.avatar(t("设计组")).side(40.).square()),
                keep,
            ),
            story(
                "成员组",
                "超过上限的成员合并为一个数字。",
                "ui.avatar_group(people, 4)",
                row(24.)
                    .child(ui.avatar_group(PEOPLE.map(|name| ui.avatar(t(name))), 4))
                    .child(ui.avatar_group(PEOPLE.map(|name| ui.avatar(t(name)).side(24.)), 5)),
                keep,
            ),
        ]
    },
};

static CARD: Sheet = Sheet {
    name: "Card",
    signature: "ui.card(id).title(title).child(content)",
    usage: "用于并列的条目和设置分组。页面上只有一块内容时不需要卡片。",
    pointer: "绑定点击后，整张卡片是一个按钮，悬停时略微加深。卡片内不再放其他按钮。",
    keyboard: PRESS,
    sizes: "内边距 16，圆角 10，标题字号 15。底栏高度随按钮变化。",
    parameters: &[
        ID,
        (".title", "Into<SharedString>", "无", "卡片标题。"),
        (
            ".description",
            "Into<SharedString>",
            "无",
            "标题下方的说明。",
        ),
        (
            ".look",
            "CardLook",
            "Outline",
            "描边 Outline，浅底 Soft，或浮起 Raised。",
        ),
        (".action", "IntoElement", "无", "放在标题右侧的操作。"),
        (".footer", "IntoElement", "无", "放在底栏的按钮。"),
        (".flush", "—", "有内边距", "内容贴到边缘，适合图片和表格。"),
        (".selected", "bool", "false", "显示选中底色。"),
        (".on_click", "Fn", "未绑定", "让整张卡片可以点击。"),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let chosen = g.samples.kit.index("card.pick", 0);
        let state = g.samples.kit.index("card.sync", 0);
        let sync = [
            t("3 篇文档等待上传"),
            t("已全部上传"),
            t("一小时后再提醒"),
            t("已暂停，3 篇文档等待上传"),
        ][state];
        let plans = [
            (t("横向"), t("适合表格和演示")),
            (t("纵向"), t("适合正文和打印")),
        ];
        vec![
            story(
                "标题、操作与底栏",
                "常用操作放在标题右侧，确认类操作放在底栏。",
                "ui.card(\"sync\").title(\"云端同步\").description(\"3 篇文档等待上传\")\n    .action(more).child(content).footer(upload)",
                ui.card("demo-card")
                    .w_full()
                    .max_w(px(360.))
                    .title(t("云端同步"))
                    .description(sync)
                    .action(
                        ui.menu(
                            "card-menu",
                            tool_button("card-more", t("更多"), IconName::MoreHorizontal)
                                .size(ui.height()),
                            [quirekit_ui::MenuItem::new(t("暂停同步"))
                                .chosen(state == 3)
                                .on_select(act(cx, move |g, _, _| {
                                    let next = if state == 3 { 0. } else { 3. };
                                    g.samples.kit.put("card.sync", next);
                                }))],
                        ),
                    )
                    .child(text(ui, t("连接网络后自动继续，也可以现在上传。")))
                    .footer(
                        ui.button("card-later", t("稍后"), ButtonKind::Ghost)
                            .disabled(state == 1)
                            .on_click(press(cx, |g, _, _| g.samples.kit.put("card.sync", 2.))),
                    )
                    .footer(
                        ui.button("card-now", t("立即上传"), ButtonKind::Primary)
                            .disabled(state == 1)
                            .on_click(press(cx, |g, _, _| g.samples.kit.put("card.sync", 1.))),
                    ),
                |g, _, _| g.samples.kit.clear("card.sync"),
            ),
            story(
                "选择卡片",
                "整张卡片可以点击。选中状态由宿主保存。",
                "ui.card((\"layout\", at)).title(name)\n    .selected(self.layout == at)\n    .on_click(move |window, cx| choose(at, window, cx))",
                div().w_full().max_w(px(348.)).flex().gap(px(12.)).children(
                    plans.into_iter().enumerate().map(|(at, (name, note))| {
                        ui.card(("card-pick", at))
                            .flex_1()
                            .title(name)
                            .selected(chosen == at)
                            .on_click(act(cx, move |g, _, _| {
                                g.samples.kit.put("card.pick", at as f32)
                            }))
                            .child(text(ui, note))
                    }),
                ),
                |g, _, _| g.samples.kit.clear("card."),
            ),
            story(
                "三种层次",
                "描边用于一般内容，浅底用于次级分组，浮起用于需要突出的内容。",
                "ui.card(\"note\").look(CardLook::Soft).child(content)",
                row(12.).children(
                    [
                        (t("描边"), CardLook::Outline),
                        (t("浅底"), CardLook::Soft),
                        (t("浮起"), CardLook::Raised),
                    ]
                    .map(|(name, look)| {
                        ui.card(name)
                            .look(look)
                            .w(px(112.))
                            .child(div().font_weight(quirekit_ui::MEDIUM).child(name))
                    }),
                ),
                keep,
            ),
        ]
    },
};

static STATISTIC: Sheet = Sheet {
    name: "Statistic",
    signature: "ui.statistic(label, value)",
    usage: "用于概览页。数字由宿主格式化，包括千分位和小数。",
    pointer: "数值不响应点击，指针保持不变。",
    keyboard: STILL,
    sizes: "数字字号 26，小尺寸 20，大尺寸 34。",
    parameters: &[
        ("label", "Into<SharedString>", "必填", "数值的名称。"),
        ("value", "Into<SharedString>", "必填", "已经格式化的数字。"),
        (".unit", "Into<SharedString>", "无", "跟在数字后的单位。"),
        (
            ".trend",
            "f32, bool",
            "无",
            "变化百分比。第二项表示上升是否为好消息。",
        ),
        (
            ".note",
            "Into<SharedString>",
            "无",
            "变化的比较对象，例如“较上周”。",
        ),
        (
            ".loading",
            "bool",
            "false",
            "用占位图形代替数字，保持高度不变。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let loading = g.samples.kit.is("statistic.loading", true);
        vec![
            story(
                "变化趋势",
                "箭头表示升降，颜色表示好坏。处理时长上升显示为红色。",
                "ui.statistic(\"本周新增文档\", \"1,284\").unit(\"篇\")\n    .trend(12.4, true).note(\"较上周\")",
                row(36.)
                    .items_start()
                    .child(
                        ui.statistic(t("本周新增文档"), "1,284")
                            .unit(t("篇"))
                            .trend(12.4, true)
                            .note(t("较上周")),
                    )
                    .child(
                        ui.statistic(t("平均处理时长"), "3.6")
                            .unit(t("分钟"))
                            .trend(8.1, false)
                            .note(t("较上周")),
                    ),
                keep,
            ),
            story(
                "加载状态",
                "占位图形与数字同高，加载完成时页面不会跳动。",
                "ui.statistic(\"存储空间\", \"48.2\").unit(\"GB\")\n    .loading(self.loading)",
                column(12.)
                    .max_w(px(180.))
                    .child(
                        ui.statistic(t("存储空间"), "48.2")
                            .unit("GB")
                            .loading(loading),
                    )
                    .child(ui.switch(
                        "statistic-loading",
                        t("正在加载"),
                        loading,
                        super::state::flag(cx, "statistic.loading"),
                    )),
                |g, _, _| g.samples.kit.clear("statistic."),
            ),
        ]
    },
};

static DESCRIPTIONS: Sheet = Sheet {
    name: "Descriptions",
    signature: "ui.descriptions([(name, value), …])\nui.separator(axis, label)",
    usage: "用于查看一条记录的多项属性。多条记录对比时使用表格。",
    pointer: "内容不响应点击，指针保持不变。",
    keyboard: STILL,
    sizes: "名称宽 80，行高 20，行距 8。",
    parameters: &[
        (
            "items",
            "IntoIterator",
            "必填",
            "名称和内容。内容为空时显示短横线。",
        ),
        (".columns", "u16", "1", "列数。窄窗口应改为一列。"),
        (".divided", "—", "无", "在各行之间添加分隔线。"),
        (".stacked", "—", "左右排列", "名称放在内容上方。"),
    ],
    stories: |_, l, _| {
        let ui = l.ui;
        let items = [
            (t("文件名"), t("苏州两日行程.docx")),
            (t("大小"), "248 KB"),
            (t("作者"), t("林知夏")),
            (t("修改时间"), t("今天 09:32")),
            (t("审阅人"), ""),
        ];
        vec![
            story(
                "文件属性",
                "没有填写的项目显示短横线，不会留下空白。",
                "ui.descriptions([\n    (\"文件名\", \"苏州两日行程.docx\"),\n    (\"审阅人\", \"\"),\n]).divided()",
                div()
                    .w_full()
                    .max_w(px(340.))
                    .child(ui.descriptions(items).divided()),
                keep,
            ),
            story(
                "两列与上下排列",
                "横向空间充足时使用两列，名称放在内容上方。",
                "ui.descriptions(items).columns(2).stacked()",
                ui.descriptions(items.into_iter().take(4))
                    .columns(if l.narrow { 1 } else { 2 })
                    .stacked(),
                keep,
            ),
            story(
                "分隔线",
                "分隔线中间可以放一个词，说明下一组内容。",
                "ui.separator(Axis::Horizontal, Some(\"更早\".into()))",
                column(14.)
                    .max_w(WIDE)
                    .child(ui.separator(Axis::Horizontal, None))
                    .child(ui.separator(Axis::Horizontal, Some(t("更早").into()))),
                keep,
            ),
        ]
    },
};

static TIMELINE: Sheet = Sheet {
    name: "Timeline",
    signature: "ui.timeline([TimelineItem::new(title), …])",
    usage: "用于版本记录和审批过程。需要标出当前进度时使用步骤条。",
    pointer: "内容不响应点击，指针保持不变。",
    keyboard: STILL,
    sizes: "图标圆底 24，圆点 9，连线宽 2，每项间隔 16。",
    parameters: &[
        ("title", "Into<SharedString>", "必填", "发生了什么。"),
        (".time", "Into<SharedString>", "无", "显示在右侧的时间。"),
        (".description", "Into<SharedString>", "无", "补充说明。"),
        (".icon", "IconName", "圆点", "用图标代替圆点。"),
        TONE,
    ],
    stories: |_, l, _| {
        use quirekit_ui::TimelineItem as Item;
        let ui = l.ui;
        vec![
            story(
                "审批过程",
                "图标说明动作，颜色只强调结果。",
                "ui.timeline([\n    TimelineItem::new(\"审阅通过\").time(\"10:24\")\n        .icon(IconName::Check).tone(Tone::Success),\n])",
                div().w_full().max_w(px(360.)).child(
                    ui.timeline([
                        Item::new(t("审阅通过"))
                            .time("10:24")
                            .description(t("周远：行程安排合理，可以发布。"))
                            .icon(IconName::Check)
                            .tone(Tone::Success),
                        Item::new(t("退回修改"))
                            .time("09:50")
                            .description(t("补充第二天的交通方式。"))
                            .icon(IconName::Undo)
                            .tone(Tone::Warning),
                        Item::new(t("提交审阅")).time("09:12").icon(IconName::Send),
                    ]),
                ),
                keep,
            ),
            story(
                "简洁版本",
                "只记录时间和标题时，用圆点更轻。",
                "ui.timeline([TimelineItem::new(\"保存版本 3\").time(\"今天 14:02\")])",
                div().w_full().max_w(px(300.)).child(ui.timeline([
                    Item::new(t("当前版本")).time(t("刚刚")).tone(Tone::Primary),
                    Item::new(t("保存版本 3")).time(t("今天 14:02")),
                    Item::new(t("创建文档")).time(t("昨天")),
                ])),
                keep,
            ),
        ]
    },
};

fn slides(ui: quirekit_ui::Controls) -> impl Iterator<Item = Div> {
    [
        (IconName::Edit, t("直接在页面上编辑")),
        (IconName::Users, t("邀请同伴一起修改")),
        (IconName::History, t("随时回到旧版本")),
    ]
    .into_iter()
    .map(move |(icon, title)| {
        div()
            .h(px(132.))
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .rounded(px(10.))
            .bg(ui.colors().raised_face())
            .child(gpui_kit::component::Icon::new(icon).text_color(ui.colors().accent))
            .child(title)
    })
}

static CAROUSEL: Sheet = Sheet {
    name: "Carousel",
    signature: "ui.carousel(id, label, &state, slides)",
    usage: "用于新手引导和图片浏览。重要内容不要只放在后面的页里。",
    pointer: "可以左右拖动，也可以点击箭头和圆点。到达两端时箭头禁用。",
    keyboard: &[
        ("Tab", "聚焦内容区、箭头。"),
        ("← / →", "查看上一页或下一页。"),
        ("Home / End", "跳到第一页或最后一页。"),
    ],
    sizes: "圆点 6，当前页为 18 × 6。箭头按钮 28，触控时 44。",
    parameters: &[
        ID,
        LABEL,
        (
            "state",
            "&Entity<CarouselState>",
            "必填",
            "由宿主创建，页数必须与内容一致。",
        ),
        (
            "slides",
            "IntoIterator",
            "必填",
            "每页内容，高度应保持一致。",
        ),
    ],
    stories: |g, l, _| {
        let state = &g.samples.kit.slides;
        vec![story(
            "功能引导",
            "拖动内容、点击箭头或圆点都能翻页。",
            "let state = cx.new(|_| CarouselState::new(3));\nui.carousel(\"guide\", \"功能引导\", &state, slides)",
            div().w_full().max_w(px(340.)).child(l.ui.carousel(
                "demo-carousel",
                t("功能引导"),
                state,
                slides(l.ui),
            )),
            |g, _, cx| {
                let state = g.samples.kit.slides.clone();
                state.update(cx, |state, cx| state.set_selected_index(0, cx));
            },
        )]
    },
};
