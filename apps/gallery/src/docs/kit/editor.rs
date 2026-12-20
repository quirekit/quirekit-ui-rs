use super::{
    selecting::{GESTURE, HANDLES},
    state::{flag, index},
    *,
};
use crate::words::{fill, is_english, t};
use gpui_kit::TestSupportExt;
use quirekit_ui::{
    BarLook, BlockTone, ButtonKind, Choice, EditEntry, EditRequest, IconName, SheetAction,
    ToolStyle, Toolbar, action_button, toolbar,
};

pub(super) const ENTRIES: &[Entry] = &[
    page(
        &TOOLBAR,
        "工具栏",
        "一组编辑工具，可以滚动、换行或收进“更多”。",
    ),
    page(&INSPECTOR, "设置面板", "文档一侧的设置，顶部统一说明状态。"),
    page(
        &EDIT_BAR,
        "编辑栏",
        "键盘上方的一行入口，面板占用键盘的位置。",
    ),
    page(
        &PRESET_PICKER,
        "预设选择器",
        "在单独的面板里比较几种样式，确认后生效。",
    ),
    page(
        &BLOCK_HANDLE,
        "块手柄",
        "标明段落类型，用来拖动和打开菜单。",
    ),
    page(&HANDLES, "选区手柄", "用手指调整光标和选区两端。"),
    page(&GESTURE, "长按选择", "长按正文开始选择，拖动扩大。"),
];

const TOOLS: [(&str, &str, IconName); 6] = [
    ("bar-page", "空白页", IconName::File),
    ("bar-break", "分页符", IconName::PageBreak),
    ("bar-link", "链接", IconName::Link),
    ("bar-bookmark", "书签", IconName::Bookmark),
    ("bar-image", "图片", IconName::Image),
    ("bar-chart", "图表", IconName::ChartColumn),
];

/// Formatting in three groups, with a line between each two.
fn writing(bar: Toolbar, style: ToolStyle, g: &Guide, cx: &Context<Guide>) -> Toolbar {
    let marks = g.samples.kit.set("bar.marks", &[0]);
    let side = g.samples.kit.index("bar.side", 0);
    let mark = |at: usize, id, label, icon| {
        quirekit_ui::toggle_button(id, label, icon, marks.contains(&at), style)
            .on_click(press(cx, move |g, _, _| {
                g.samples.kit.toggle("bar.marks", &[0], at)
            }))
    };
    let align = |at: usize, id, label, icon| {
        quirekit_ui::toggle_button(id, label, icon, side == at, style)
            .on_click(press(cx, move |g, _, _| {
                g.samples.kit.put("bar.side", at as f32)
            }))
    };
    let add = |id, label, icon| insert(id, t(label), icon, style, cx);
    bar.group(
        t("文字"),
        [
            mark(0, "bar-bold", t("加粗"), IconName::Bold),
            mark(1, "bar-italic", t("斜体"), IconName::Italic),
            mark(2, "bar-underline", t("下划线"), IconName::Underline),
        ],
    )
    .separator()
    .group(
        t("对齐"),
        [
            align(0, "bar-start", t("左对齐"), IconName::AlignStart),
            align(1, "bar-center", t("居中"), IconName::AlignCenter),
            align(2, "bar-end", t("右对齐"), IconName::AlignEnd),
        ],
    )
    .separator()
    .group(
        t("插入"),
        [
            add("bar-add-link", t("链接"), IconName::Link),
            add("bar-add-image", t("图片"), IconName::Image),
        ],
    )
}

/// A tool that adds its name to the list under the toolbar.
fn insert(
    id: &'static str,
    label: &'static str,
    icon: IconName,
    style: ToolStyle,
    cx: &Context<Guide>,
) -> quirekit_ui::Button {
    action_button(id, t(label), icon, style).on_click(press(cx, move |g, _, _| {
        let mut added = g.samples.kit.names("bar.added", &[]);
        added.push(label.into());
        let from = added.len().saturating_sub(4);
        g.samples.kit.put_names("bar.added", &added[from..]);
    }))
}

/// What the insert tools added, the newest last.
fn added(ui: quirekit_ui::Controls, g: &Guide) -> AnyElement {
    let names = g.samples.kit.names("bar.added", &[]);
    text(
        ui,
        match names.is_empty() {
            true => t("还没有插入内容").to_owned(),
            false => fill(t("已插入：{}"), &[&names.join(t("、"))]),
        },
    )
}

/// The line the formatting tools act on.
fn written(g: &Guide) -> Div {
    let marks = g.samples.kit.set("bar.marks", &[0]);
    let line = div()
        .w_full()
        .when(marks.contains(&0), |s| s.font_weight(quirekit_ui::MEDIUM))
        .when(marks.contains(&1), |s| s.italic())
        .when(marks.contains(&2), |s| s.underline())
        .child(t("平江路的清晨 Suzhou"));
    match g.samples.kit.index("bar.side", 0) {
        0 => line,
        1 => line.text_center(),
        _ => line.text_right(),
    }
}

static TOOLBAR: Sheet = Sheet {
    name: "Toolbar",
    signature: "toolbar(id, label, tools)",
    usage: "用于编辑器的工具。常驻的放在顶部，跟随对象出现的用 `ui.beside` 浮在对象旁。",
    pointer: "放不下时点两端的按钮滚动，也可以换行或收进“更多”。",
    keyboard: &[
        ("Tab", "整行只停留一次，再按离开。"),
        ("← / →", "在工具间移动，到头后回到另一端。竖排时用上下键。"),
        ("Home / End", "跳到第一个或最后一个工具。"),
    ],
    sizes: "各部分间距 6，组内和行间 4，分隔线 1 × 20。有底色时四周留 6，圆角 8。",
    parameters: &[
        ID,
        LABEL,
        (
            "tools",
            "Into<ToolStyle>",
            "必填",
            "与其中工具相同的尺寸和颜色。",
        ),
        (".group", "label, tools", "无", "加入一组有名称的工具。"),
        (".separator", "—", "无", "在下一组前画线；位于行首时省略。"),
        (".line_break", "—", "一行", "另起一行。"),
        (
            ".look",
            "BarLook",
            "Plain",
            "Outlined 有边线，Elevated 浮在内容上方。",
        ),
        (
            ".wrap / .collapse",
            "—",
            "滚动",
            "放不下时换行，或收进“更多”。",
        ),
        (".vertical", "—", "横排", "从上到下排列。"),
        (".centered", "—", "靠左", "在较宽的位置里居中。"),
    ],
    stories: |g, l, cx| {
        let style = l.tools();
        let labeled = style.labeled();
        let ui = l.ui;
        let names = TOOLS.map(|(id, label, icon)| insert(id, t(label), icon, labeled, cx));
        vec![
            story(
                "分组",
                "用方向键在工具间移动。",
                "toolbar(\"format\", \"格式\", tools)\n    .look(BarLook::Outlined)\n    .group(\"文字\", [bold, italic, underline])\n    .separator()\n    .group(\"对齐\", [start, center, end])",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(
                        writing(toolbar("demo-bar", t("格式"), style), style, g, cx)
                            .look(BarLook::Outlined),
                    )
                    .child(written(g))
                    .child(added(ui, g)),
                |g, _, _| g.samples.kit.clear("bar."),
            ),
            story(
                "浮在内容上方",
                "用阴影和内容分开。",
                "toolbar(\"format\", \"格式\", tools).look(BarLook::Elevated)",
                row(16.).child(
                    writing(toolbar("demo-bar-raised", t("格式"), style), style, g, cx)
                        .look(BarLook::Elevated),
                ),
                |g, _, _| g.samples.kit.clear("bar."),
            ),
            story(
                "滚动",
                "两端的按钮每次滚动约一屏。",
                "toolbar(\"insert\", \"插入\", tools.labeled()).children(tools)",
                div()
                    .w(px(300.))
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(toolbar("demo-bar-scroll", t("插入"), labeled).children(names))
                    .child(added(ui, g)),
                |g, _, _| g.samples.kit.clear("bar."),
            ),
            story(
                "收进更多",
                "放不下的整组移到末尾的按钮里。",
                "toolbar(\"format\", \"格式\", tools).collapse()",
                div().w(px(260.)).child(
                    writing(toolbar("demo-bar-more", t("格式"), style), style, g, cx).collapse(),
                ),
                |g, _, _| g.samples.kit.clear("bar."),
            ),
            story(
                "竖排",
                "用上下键移动。",
                "toolbar(\"shapes\", \"图形\", tools).vertical().look(BarLook::Outlined)",
                row(16.).child(
                    toolbar("demo-bar-vertical", t("图形"), style)
                        .vertical()
                        .look(BarLook::Outlined)
                        .children(
                            TOOLS[..4]
                                .iter()
                                .map(|&(id, label, icon)| insert(id, t(label), icon, style, cx)),
                        ),
                ),
                |g, _, _| g.samples.kit.clear("bar."),
            ),
        ]
    },
};

const LINES: [&str; 3] = ["无", "单线", "双线"];

static INSPECTOR: Sheet = Sheet {
    name: "Inspector",
    signature: "ui.inspector(title).child(ui.inspector_section(title).child(control))",
    usage: "用于所选对象的设置。改动立即生效；正在更新、失败或不能修改时，在顶部说明一次。",
    pointer: "标题和按钮固定，中间的设置可以滚动。",
    keyboard: &[("Tab", "跳过标题，依次访问其中的控件。")],
    sizes: "宽 288，四周留 16；控件为 Sm 或更小时留 12。组内间距 12，组间有一条线。",
    parameters: &[
        (
            "title",
            "Into<SharedString>",
            "必填",
            "面板标题，也供辅助功能读取。",
        ),
        (
            ".description",
            "Into<SharedString>",
            "不显示",
            "标题下的说明。",
        ),
        (".action", "IntoElement", "无", "标题右侧的按钮。"),
        (
            ".heading",
            "IntoElement",
            "标题",
            "用标签页等内容代替标题。",
        ),
        (
            ".error",
            "Into<SharedString>",
            "不显示",
            "说明上次改动没有生效，优先于其他状态。",
        ),
        (
            ".busy",
            "Into<SharedString>",
            "不显示",
            "说明正在进行的事。",
        ),
        (
            ".disabled",
            "Into<SharedString>",
            "不显示",
            "说明为什么不能修改。",
        ),
        (".mixed", "bool", "false", "说明所选的几个对象不一致。"),
        (".footer", "IntoElement", "无", "固定在底部的按钮。"),
        (".width", "f32", "288", "面板宽度。"),
        (".on_left", "—", "在右侧", "位于文档左侧，边线画在右边。"),
        (
            ".embedded",
            "—",
            "单独的面板",
            "作为其他面板的一部分，不画底色、边线和标题。",
        ),
        (
            "section.status",
            "Into<SharedString>",
            "不显示",
            "分组标题旁的当前值。",
        ),
        (
            "section.description",
            "Into<SharedString>",
            "不显示",
            "分组标题下的说明。",
        ),
        (
            "section.action",
            "IntoElement",
            "无",
            "分组标题右侧的按钮。",
        ),
        ("section.first", "—", "有分隔线", "第一组不画上方的线。"),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let state = kit.index("inspector.state", 0);
        let line = kit.index("inspector.line", 0);
        let locked = state == 2 || state == 3;
        let choose = ui
            .select(
                "demo-inspector-line",
                t("下划线"),
                LINES
                    .into_iter()
                    .enumerate()
                    .map(|(at, label)| Choice::new(("line", at), at, t(label))),
                &line,
                index(cx, "inspector.line"),
            )
            .disabled(locked);
        let mut panel = ui
            .inspector(t("文字设置"))
            .description(t("应用于所选文字"))
            .mixed(state == 1)
            .child(
                ui.inspector_section(t("字体")).first().child(
                    ui.field(t("字号"))
                        .meta(t("磅"))
                        .child(ui.number_input(t("字号"), &kit.price).disabled(locked)),
                ),
            )
            .child(
                ui.inspector_section(t("下划线"))
                    .status(t(LINES[line]))
                    .child(choose),
            )
            .footer(
                ui.button("demo-inspector-reset", t("恢复默认"), ButtonKind::Neutral)
                    .disabled(locked)
                    .on_click(press(cx, |g, _, _| g.samples.kit.clear("inspector.line"))),
            );
        panel = match state {
            2 => panel.busy(t("正在更新…")),
            3 => panel.disabled(t("文档为只读，不能修改。")),
            4 => panel.error(t("未应用，请检查编辑权限。")),
            _ => panel,
        };
        // “Read-only” does not fit in a fifth of the width.
        let read_only = if is_english() { "Locked" } else { "只读" };
        let states = [t("正常"), t("不一致"), t("更新中"), read_only, t("失败")];
        vec![story(
            "文字设置",
            "切换状态，查看顶部的说明。",
            "ui.inspector(\"文字设置\").description(\"应用于所选文字\")\n    .error(\"未应用，请检查编辑权限。\")\n    .child(ui.inspector_section(\"字体\").first().child(size))\n    .child(ui.inspector_section(\"下划线\").status(\"单线\").child(line))\n    .footer(reset)",
            column(16.)
                .items_center()
                .child(
                    ui.segmented(
                        "demo-inspector-state",
                        t("状态"),
                        states
                            .into_iter()
                            .enumerate()
                            .map(|(at, label)| Choice::new(("state", at), at, label)),
                        &state,
                        index(cx, "inspector.state"),
                    ),
                )
                .child(div().h(px(420.)).max_w_full().child(panel)),
            |g, _, _| g.samples.kit.clear("inspector"),
        )]
    },
};

const PANELS: [&str; 2] = ["edit-text", "edit-insert"];

static EDIT_BAR: Sheet = Sheet {
    name: "EditBar",
    signature: "ui.edit_bar(id, label, entries, on)",
    usage: "用于手机和平板。放最常用的入口，其余放进“更多”。键盘由宿主打开和收起。",
    pointer: "点入口打开面板并收起键盘，再点一次回到键盘。点另一个入口直接换面板。",
    keyboard: &[("← / →", "在入口间移动。"), ("Enter / Space", "激活入口。")],
    sizes: "栏高 48，按钮 36，可以点的范围 44。面板固定四行，每行 40；窗口高度不足 560 时三行。",
    parameters: &[
        ID,
        LABEL,
        (
            "entries",
            "IntoIterator<EditEntry>",
            "必填",
            "入口：用 .panel 打开面板，或用 .on_select 执行命令。",
        ),
        (
            "on",
            "&EditRequest",
            "必填",
            "请求打开哪个面板，以及显示或收起键盘。",
        ),
        (".open", "Option<SharedString>", "无", "面板打开的入口。"),
        (
            ".keyboard",
            "bool",
            "false",
            "键盘是否显示。弹出时关闭面板。",
        ),
        (
            ".more",
            "IntoIterator<SheetAction>",
            "无",
            "加到“更多”面板里的命令。",
        ),
        ("entry.in_more", "—", "在栏上", "把入口放进“更多”面板。"),
    ],
    stories: |g, l, cx| {
        let ui = quirekit_ui::Controls::touch(l.colors);
        let kit = &g.samples.kit;
        let style = ToolStyle::compact_touch(l.colors);
        let open = kit.index("edit.open", 0).checked_sub(1);
        let keyboard = kit.is("edit.keyboard", true);
        let tools = |tools: &[(&'static str, &'static str, IconName)]| {
            let tools = tools.iter();
            tools
                .map(|&(id, label, icon)| action_button(id, t(label), icon, style))
                .collect::<Vec<_>>()
        };
        let text_tools = tools(&[
            ("edit-bold", t("加粗"), IconName::Bold),
            ("edit-italic", t("斜体"), IconName::Italic),
            ("edit-underline", t("下划线"), IconName::Underline),
            ("edit-start", t("左对齐"), IconName::AlignStart),
            ("edit-center", t("居中"), IconName::AlignCenter),
            ("edit-end", t("右对齐"), IconName::AlignEnd),
        ]);
        let entries = [
            EditEntry::new(PANELS[0], t("文字"), IconName::TextColor).panel(text_tools),
            EditEntry::new(PANELS[1], t("插入"), IconName::Plus).panel(tools(&TOOLS)),
            EditEntry::new("edit-undo", t("撤销"), IconName::Undo),
            EditEntry::new("edit-comment", t("批注"), IconName::MessageSquareText).in_more(),
        ];
        let bar = ui
            .edit_bar(
                "demo-edit-bar",
                t("编辑"),
                entries,
                cx.listener(|g, request: &EditRequest, _, cx| {
                    let kit = &mut g.samples.kit;
                    match request {
                        EditRequest::Panel(open) => {
                            let at = PANELS.iter().position(|id| open.as_deref() == Some(*id));
                            kit.put("edit.open", at.map_or(0., |at| at as f32 + 1.));
                        }
                        EditRequest::Keyboard(shown) => {
                            kit.put("edit.keyboard", f32::from(u8::from(*shown)));
                        }
                    }
                    cx.notify();
                }),
            )
            .open(open.map(|at| PANELS[at].into()))
            .keyboard(keyboard)
            .more([SheetAction::new("edit-find", t("查找"), |_, _| {}).icon(IconName::Search)]);
        vec![story(
            "键盘与面板",
            "面板打开时占用键盘的位置，栏不会上下跳动。",
            "ui.edit_bar(\"edit\", \"编辑\",\n    [\n        EditEntry::new(\"text\", \"文字\", IconName::TextColor).panel(text_tools),\n        EditEntry::new(\"undo\", \"撤销\", IconName::Undo).on_select(undo),\n    ],\n    on_request,\n)\n.open(self.panel.clone())\n.keyboard(self.keyboard)",
            column(12.).max_w(px(390.)).mx_auto().child(bar).child(
                div().id("edit-keyboard-state").test_support().child(text(
                    ui,
                    if keyboard {
                        t("键盘已显示")
                    } else {
                        t("键盘已收起")
                    },
                )),
            ),
            |g, _, _| g.samples.kit.clear("edit."),
        )]
    },
};

/// A page with a title and lines, drawn with more or less room between them.
fn cover(l: Layout, at: usize) -> impl IntoElement {
    let ink = l.colors.text;
    let line = move |width: f32, height: f32| {
        div()
            .w(gpui_kit::relative(width))
            .h(px(height))
            .rounded(px(1.))
            .bg(ink.opacity(0.35))
    };
    div()
        .w(px(72.))
        .h(px(88.))
        .p(px(8.))
        .bg(l.colors.surface)
        .border_1()
        .border_color(l.colors.line)
        .flex()
        .flex_col()
        .gap(px(4. + at as f32 * 2.))
        .when(at % 2 == 1, |s| s.items_center())
        .child(line(0.6, 5.).bg(ink.opacity(0.7)))
        .children([1., 0.9, 1., 0.7].map(|width| line(width, 2.)))
}

static PRESET_PICKER: Sheet = Sheet {
    name: "PresetPicker",
    signature: "ui.preset_picker(id, title, choices, current, submit)",
    usage: "用于需要比较的整套样式，如封面和表格样式。面板里直接选用 PresetGallery。",
    pointer: "点开后选一种，再点“完成”。点击外部或“取消”不改变原来的样式。",
    keyboard: &[
        ("Enter / Space", "打开面板，或激活按钮。"),
        ("方向键", "在预设间选择。"),
        ("Esc", "关闭面板，保留原来的样式。"),
    ],
    sizes: "桌面面板最宽 640，每行最多四项，每项不窄于 144。手指操作时从底部滑出。",
    parameters: &[
        ID,
        (
            "title",
            "Into<SharedString>",
            "必填",
            "面板标题；没有选中项时也是按钮的文字。",
        ),
        (
            "choices",
            "IntoIterator<(Choice<T>, AnyElement)>",
            "必填",
            "每个选项和代表它的图示。",
        ),
        ("current", "&T", "必填", "正在使用的值。"),
        ("submit", "&T", "必填", "接收确认的值。"),
        (
            ".description",
            "Into<SharedString>",
            "不显示",
            "标题下的说明。",
        ),
        (".immediate", "—", "需要确认", "点一下就生效。"),
        (
            ".busy",
            "bool",
            "false",
            "正在应用：面板保持打开，完成后关闭。",
        ),
        (
            ".error",
            "Option<SharedString>",
            "无",
            "没有生效的原因，按钮变为“重试”。",
        ),
        (".columns", "u16", "4", "每行最多的项数。"),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let fails = kit.is("cover.fails", false);
        let covers = || {
            let names = [
                (t("简洁"), t("标题靠左")),
                (t("居中"), t("标题居中")),
                (t("宽松"), t("行距较大")),
                (t("展示"), t("居中且宽松")),
            ];
            names.into_iter().enumerate().map(|(at, (name, about))| {
                let choice = Choice::new(("cover", at), at, name).description(about);
                (choice, cover(l, at).into_any_element())
            })
        };
        let explicit = ui
            .preset_picker(
                "demo-cover",
                t("文档样式"),
                covers(),
                &kit.index("cover.one", 0),
                cx.listener(|g, &at: &usize, _, cx| {
                    let kit = &mut g.samples.kit;
                    if !kit.is("cover.fails", false) {
                        kit.put("cover.one", at as f32);
                    }
                    cx.notify();
                }),
            )
            .description(t("只改变外观，不改变内容。"))
            .error(fails.then(|| t("没有编辑权限，样式未改变").into()));
        let immediate = ui
            .preset_picker(
                "demo-cover-now",
                t("文档样式"),
                covers(),
                &kit.index("cover.two", 1),
                index(cx, "cover.two"),
            )
            .immediate();
        vec![
            story(
                "确认后生效",
                "打开“模拟失败”，查看提示和重试。",
                "ui.preset_picker(\"cover\", \"文档样式\", covers, &self.cover,\n    cx.listener(|this, &cover, _, cx| this.set_cover(cover, cx)),\n)\n.description(\"只改变外观，不改变内容。\")\n.error(self.error.clone())",
                row(16.).child(explicit).child(ui.switch(
                    "demo-cover-fails",
                    t("模拟失败"),
                    fails,
                    flag(cx, "cover.fails"),
                )),
                |g, _, _| g.samples.kit.clear("cover."),
            ),
            story(
                "点一下生效",
                "适合容易撤销的样式。",
                "ui.preset_picker(\"cover\", \"文档样式\", covers, &self.cover, submit).immediate()",
                row(16.).child(immediate),
                |g, _, _| g.samples.kit.clear("cover."),
            ),
        ]
    },
};

const BLOCKS: [(&str, Result<&str, IconName>, BlockTone); 7] = [
    ("正文", Err(IconName::AlignStart), BlockTone::Neutral),
    ("标题 1", Ok("H1"), BlockTone::Blue),
    ("标题 2", Ok("H2"), BlockTone::Indigo),
    ("列表", Err(IconName::ListBullet), BlockTone::Green),
    ("图片", Err(IconName::Image), BlockTone::Orange),
    ("表格", Err(IconName::Table), BlockTone::Teal),
    ("链接", Err(IconName::Link), BlockTone::Purple),
];

/// The block a drag carries, which also draws it under the pointer.
#[derive(Clone, Copy)]
struct HeldBlock(usize, quirekit_ui::Controls);

impl Render for HeldBlock {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.1.tag("held", t(BLOCKS[self.0].0))
    }
}

static BLOCK_HANDLE: Sheet = Sheet {
    name: "BlockHandle",
    signature: "ui.block_handle(id, label)",
    usage: "放在指针所在段落的左侧。拖动移动整块，点击打开与它有关的命令。",
    pointer: "悬停时显示底色，指针变为张开的手，拖动时握住。放到哪里由宿主用 on_drop 处理。",
    keyboard: PRESS,
    sizes: "固定 42 × 24，圆角 6，不随控件档位变化，便于和文字行对齐。",
    parameters: &[
        ID,
        LABEL,
        (
            ".badge",
            "Into<SharedString>",
            "无",
            "用一两个字符标明类型，如 H2。",
        ),
        (".icon", "IconName", "无", "用图标标明类型。"),
        (
            ".tone",
            "BlockTone",
            "Neutral",
            "类型的颜色：Blue、Indigo、Green、Orange、Teal、Purple 或 Neutral。",
        ),
        (".open", "bool", "false", "菜单是否打开。"),
        (".on_click", "&ClickEvent", "无", "打开菜单。"),
        (
            ".on_drag",
            "value, preview",
            "无",
            "拖动的内容和跟随指针的预览。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let chosen = g.samples.kit.index("block.chosen", usize::MAX);
        let order = g.samples.kit.set("block.order", &[0, 1, 2, 3, 4, 5, 6]);
        let handles = order.into_iter().map(|at| {
            let (name, mark, tone) = &BLOCKS[at];
            let handle = ui
                .block_handle(
                    ("demo-block", at),
                    fill(t("{}，拖动移动或点击打开菜单"), &[&t(name)]),
                )
                .tone(*tone)
                .open(chosen == at)
                .on_click(press(cx, move |g, _, _| {
                    g.samples.kit.put("block.chosen", at as f32);
                }))
                .on_drag(HeldBlock(at, ui), |held, _, _, cx| cx.new(|_| *held));
            let handle = match mark {
                Ok(badge) => handle.badge(*badge),
                Err(icon) => handle.icon(*icon),
            };
            div()
                .rounded(px(6.))
                .drag_over::<HeldBlock>(move |s, _, _, _| s.bg(ui.colors().primary.opacity(0.2)))
                .on_drop(cx.listener(move |g, held: &HeldBlock, _, cx| {
                    let mut order = g.samples.kit.set("block.order", &[0, 1, 2, 3, 4, 5, 6]);
                    let place = |order: &[usize], block| order.iter().position(|it| *it == block);
                    let (Some(from), Some(to)) = (place(&order, held.0), place(&order, at)) else {
                        return;
                    };
                    let block = order.remove(from);
                    order.insert(to, block);
                    g.samples.kit.put_set("block.order", &order);
                    cx.notify();
                }))
                .child(handle)
        });
        vec![story(
            "段落类型",
            "点击后保持打开的样子，拖到另一个上面交换位置。",
            "ui.block_handle(\"block\", \"标题 2，拖动移动或点击打开菜单\")\n    .badge(\"H2\")\n    .tone(BlockTone::Indigo)\n    .on_click(open_menu)",
            row(12.).children(handles),
            |g, _, _| g.samples.kit.clear("block."),
        )]
    },
};
