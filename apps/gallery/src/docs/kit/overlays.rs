use super::*;
use crate::words::{fill, t};
use gpui_kit::FontWeight;
use quirekit_ui::{
    ButtonKind, ButtonLook, Choice, IconName, MenuItem, Presence, Side, Swatch, Toast, Tone,
    ToolIcon, menu_button, swatches, tool_button, tool_split,
};

pub(super) const ENTRIES: &[Entry] = &[
    page(
        &DRAWER,
        "抽屉",
        "从窗口边缘滑出的面板，放较多的设置或详情。",
    ),
    page(&CONTEXT, "右键菜单", "在指针位置打开与当前对象有关的命令。"),
    page(&CONFIRM, "气泡确认", "在按钮旁询问一次，再执行操作。"),
    page(&HOVER, "悬停卡片", "指针停留时显示详细资料。"),
    page(&COMMAND, "命令面板", "输入名称，快速找到命令或文档。"),
    page(
        &SPLIT_BUTTON,
        "组合按钮",
        "常用操作直接点击，其余操作收进菜单。",
    ),
    page(
        &TOOL_SPLIT,
        "工具栏分裂按钮",
        "左侧直接应用图标上的值，右侧箭头打开其他值。",
    ),
    page(&GRID, "表格尺寸选择", "划过格子选择新表格的行数和列数。"),
    page(
        &super::viewing::FLOATING,
        "浮动面板",
        "停在内容上方，可以拖开，例如查找替换。",
    ),
    page(
        &super::viewing::IMAGES,
        "图片预览",
        "放大查看图片，支持缩放、旋转和切换。",
    ),
    page(
        &super::presets::SYMBOLS,
        "符号选择",
        "分组列出符号，点击即插入。",
    ),
    page(
        &super::presets::PRESETS,
        "图示选择",
        "每个选项配一幅小图，从中选一种。",
    ),
];

static DRAWER: Sheet = Sheet {
    name: "Drawer",
    signature: "ui.dialog(id, title, open, close).side(side)",
    usage: "用于查看详情或填写较长的表单，同时保留页面的位置。简单问题使用对话框。",
    pointer: "背景变暗，页面暂不响应。点击外部或右上角按钮关闭。",
    keyboard: &[
        ("Tab", "焦点只在抽屉内循环。"),
        ("Esc", "关闭抽屉，焦点回到打开前的位置。"),
    ],
    sizes: "左右抽屉宽度与对话框尺寸相同，页面一侧至少留 40。上下抽屉最高为窗口的八成。",
    parameters: &[
        ID,
        ("title", "Into<SharedString>", "必填", "显示在顶部的标题。"),
        ("open", "bool", "必填", "是否显示，由宿主保存。"),
        ("close", "Fn", "必填", "请求关闭时调用。"),
        (
            ".side",
            "Side",
            "居中",
            "Start 左侧，End 右侧，Top 顶部，Bottom 底部。",
        ),
        (".size", "DialogSize", "Small", "左右抽屉的宽度。"),
        (".action", "IntoElement", "无", "添加到底部的按钮。"),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let open = g.samples.kit.index("drawer.open", 0);
        let side = match open {
            2 => Side::Start,
            3 => Side::Top,
            4 => Side::Bottom,
            _ => Side::End,
        };
        let show = |id: &'static str, label: &'static str, at: usize| {
            ui.button(id, label, ButtonKind::Neutral)
                .on_click(press(cx, move |g, _, _| {
                    g.samples.kit.put("drawer.open", at as f32);
                }))
        };
        let close = || act(cx, |g, _, _| g.samples.kit.put("drawer.open", 0.));
        let panel = ui
            .dialog("demo-drawer", t("文档信息"), open > 0, close())
            .side(side)
            .child(ui.descriptions([
                (t("作者"), t("林知夏")),
                (t("创建时间"), t("2026 年 3 月 12 日")),
                (t("字数"), "3,208"),
            ]))
            .action(
                ui.button("drawer-done", t("完成"), ButtonKind::Primary)
                    .on_click(press(cx, |g, _, _| g.samples.kit.put("drawer.open", 0.))),
            );
        vec![
            story(
                "文档信息",
                "抽屉从右侧滑出，页面保持原来的位置。",
                "ui.dialog(\"info\", \"文档信息\", self.open, close)\n    .side(Side::End).child(content).action(done)",
                div()
                    .child(show("demo-drawer-open", t("查看信息"), 1))
                    .child(panel),
                |g, _, _| g.samples.kit.clear("drawer."),
            ),
            story(
                "其他方向",
                "左侧适合导航，底部适合触控设备。",
                "ui.dialog(id, title, open, close).side(Side::Bottom)",
                row(8.)
                    .child(show("drawer-left", t("左侧"), 2))
                    .child(show("drawer-top", t("顶部"), 3))
                    .child(show("drawer-bottom", t("底部"), 4)),
                |g, _, _| g.samples.kit.clear("drawer."),
            ),
        ]
    },
};

static CONTEXT: Sheet = Sheet {
    name: "ContextMenu",
    signature: "ui.context_menu(id, items).child(content)",
    usage: "为熟悉的用户提供快捷方式。每个命令还应能从其他位置找到。",
    pointer: "在区域内点击右键，菜单出现在指针旁。点击外部关闭。",
    keyboard: &[
        ("↑ / ↓", "移动高亮，跳过禁用项。"),
        ("Enter", "执行高亮的命令。"),
        ("Esc", "关闭菜单。"),
    ],
    sizes: "与菜单相同，最小宽 176，行高 28。",
    parameters: &[
        ID,
        (
            "items",
            "IntoIterator<MenuItem>",
            "必填",
            "与菜单使用相同的项目，可以包含子菜单。",
        ),
        (".child", "IntoElement", "必填", "响应右键的内容。"),
    ],
    stories: |_, l, _| {
        let ui = l.ui;
        let note = |title: &'static str| {
            move |window: &mut Window, cx: &mut App| Toast::new(title).show(window, cx)
        };
        vec![story(
            "文件操作",
            "在下方区域点击右键。移到“移动到”上会打开子菜单。",
            "ui.context_menu(\"file\", [\n    MenuItem::new(\"打开\").on_select(open),\n    MenuItem::submenu(\"移动到\", folders),\n    MenuItem::separator(),\n    MenuItem::new(\"删除\").danger().on_select(remove),\n]).child(file)",
            ui.context_menu(
                "demo-context",
                [
                    MenuItem::new(t("打开"))
                        .icon(IconName::FolderOpen)
                        .on_select(note(t("已打开"))),
                    MenuItem::new(t("复制"))
                        .icon(IconName::Copy)
                        .shortcut("⌘C")
                        .on_select(note(t("已复制"))),
                    MenuItem::submenu(
                        t("移动到"),
                        [MenuItem::new(t("旅行")), MenuItem::new(t("工作"))],
                    )
                    .icon(IconName::Folder),
                    MenuItem::separator(),
                    MenuItem::new(t("删除"))
                        .icon(IconName::Trash)
                        .danger()
                        .on_select(note(t("已移到废纸篓"))),
                ],
            )
            .child(
                div()
                    .h(px(110.))
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(10.))
                    .bg(ui.colors().raised_face())
                    .shadow(ui.colors().floating())
                    .text_color(ui.colors().muted)
                    .child(t("在这里点击右键")),
            ),
            keep,
        )]
    },
};

static CONFIRM: Sheet = Sheet {
    name: "Confirm",
    signature: "ui.confirm(id, trigger, title, run)",
    usage: "用于影响较小的操作。无法恢复或影响其他人时使用对话框。",
    pointer: "点击按钮打开气泡。点击外部相当于取消。",
    keyboard: &[
        ("Enter / Space", "打开气泡，或激活聚焦的按钮。"),
        ("Esc", "取消，焦点回到按钮。"),
    ],
    sizes: "宽 248，内边距 14，圆角 8。",
    parameters: &[
        ID,
        ("trigger", "Button", "必填", "打开气泡的按钮。"),
        ("title", "Into<SharedString>", "必填", "要确认的问题。"),
        ("run", "Fn", "必填", "确认后执行，气泡会先关闭。"),
        (".description", "Into<SharedString>", "无", "说明后果。"),
        (
            ".action",
            "Into<SharedString>",
            "确定",
            "确认按钮的文字，写明动作。",
        ),
        TONE,
        (".anchor", "Anchor", "TopLeft", "与按钮对齐的一角。"),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let gone = g.samples.kit.is("confirm.done", false);
        vec![story(
            "移除附件",
            "确认按钮写明动作。移除后按钮禁用，重置后恢复。",
            "ui.confirm(\"remove\", trigger, \"移除这个附件？\", run)\n    .description(\"文件仍保留在本机。\")\n    .action(\"移除\").tone(Tone::Danger)",
            ui.confirm(
                "demo-confirm",
                ui.button(
                    "demo-confirm-open",
                    if gone {
                        t("已移除")
                    } else {
                        t("移除附件")
                    },
                    ButtonKind::Neutral,
                )
                .icon(IconName::Trash)
                .disabled(gone),
                t("移除这个附件？"),
                act(cx, |g, _, _| g.samples.kit.put("confirm.done", 1.)),
            )
            .description(t("文件仍保留在本机。"))
            .action(t("移除"))
            .tone(Tone::Danger),
            |g, _, _| g.samples.kit.clear("confirm."),
        )]
    },
};

static HOVER: Sheet = Sheet {
    name: "HoverCard",
    signature: "ui.hover_card(id, trigger, content)",
    usage: "用于成员资料和链接预览。触控设备没有悬停，内容应能从其他位置查看。",
    pointer: "停留约三分之一秒后显示。可以把指针移到卡片上继续查看。",
    keyboard: STILL,
    sizes: "默认宽 260，内边距 14，圆角 8。",
    parameters: &[
        ID,
        ("trigger", "IntoElement", "必填", "悬停的对象。"),
        ("content", "Fn", "必填", "显示时才创建的内容。"),
        (".width", "f32", "260", "卡片宽度。"),
        (".anchor", "Anchor", "TopLeft", "与对象对齐的一角。"),
    ],
    stories: |_, l, _| {
        let ui = l.ui;
        vec![story(
            "成员资料",
            "把指针停在头像上。",
            "ui.hover_card(\"person\", ui.avatar(\"林知夏\"),\n    move |_, _| profile(ui))",
            ui.hover_card(
                "demo-hover",
                ui.avatar(t("林知夏")).side(40.).presence(Presence::Online),
                move |_, _| {
                    div()
                        .flex()
                        .gap(px(12.))
                        .child(ui.avatar(t("林知夏")).side(40.))
                        .child(
                            div()
                                .min_w_0()
                                .child(div().font_weight(FontWeight::SEMIBOLD).child(t("林知夏")))
                                .child(text(ui, t("设计组，负责旅行专题。今天编辑了 3 篇文档。"))),
                        )
                },
            ),
            keep,
        )]
    },
};

static COMMAND: Sheet = Sheet {
    name: "CommandPalette",
    signature: "ui.finder(id, label, &query, choices, &selected, choose)",
    usage: "由对话框和搜索列表组成。命令较多时，让熟练用户不用离开键盘。",
    pointer: "点击命令立即执行。点击外部关闭。",
    keyboard: &[
        ("↑ / ↓", "移动高亮，输入框保持焦点。"),
        ("Enter", "执行高亮的命令。"),
        ("Esc", "关闭命令面板。"),
    ],
    sizes: "列表默认最高 240。对话框使用 Small 或 Medium。",
    parameters: &[
        ID,
        LABEL,
        (
            "query",
            "&Entity<InputState>",
            "必填",
            "搜索文字，打开前由宿主清空。",
        ),
        (
            "choices",
            "IntoIterator<Choice<T>>",
            "必填",
            "命令名称、说明和图标。",
        ),
        (
            "selected",
            "&[T]",
            "必填",
            "当前选中的值，没有时传入空列表。",
        ),
        ("choose", "&T", "必填", "执行命令，并由宿主关闭面板。"),
        (
            ".empty",
            "Into<SharedString>",
            "没有匹配的结果",
            "没有结果时显示的文字。",
        ),
        (".height", "f32", "240", "结果列表的最大高度。"),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let query = &g.samples.kit.command;
        let commands = [
            (t("新建文档"), t("从空白页开始"), IconName::File),
            (t("导出为 PDF"), t("保留当前版式"), IconName::FileDown),
            (t("邀请成员"), t("通过链接分享"), IconName::UserPlus),
            (t("切换深色外观"), t("跟随系统或手动设置"), IconName::Moon),
            (t("查看快捷键"), t("所有可用的按键"), IconName::Keyboard),
        ];
        let finder = ui.finder(
            "demo-command",
            t("搜索命令"),
            query,
            commands
                .into_iter()
                .enumerate()
                .map(|(at, (name, note, icon))| {
                    Choice::new(("command", at), at, name)
                        .description(note)
                        .icon(icon)
                }),
            &[],
            cx.listener(move |g, &at: &usize, window, cx| {
                g.samples.kit.put("command.open", 0.);
                Toast::new(fill(t("已执行：{}"), &[&commands[at].0])).show(window, cx);
                cx.notify();
            }),
        );
        vec![story(
            "查找命令",
            "打开后直接输入，例如“pdf”。用方向键选择，按回车执行。",
            "ui.dialog(\"commands\", \"命令面板\", self.open, close).bare()\n    .initial_focus(&self.query.focus_handle(cx))\n    .child(ui.finder(\"finder\", \"搜索命令\", &self.query,\n        commands, &[], run))",
            div()
                .child(
                    ui.button("demo-command-open", t("打开命令面板"), ButtonKind::Neutral)
                        .icon(IconName::Search)
                        .on_click(press(cx, |g, window, cx| {
                            let query = g.samples.kit.command.clone();
                            query.update(cx, |query, cx| query.set_value("", window, cx));
                            g.samples.kit.put("command.open", 1.);
                        })),
                )
                .child(
                    ui.dialog(
                        "command-dialog",
                        t("命令面板"),
                        g.samples.kit.is("command.open", false),
                        act(cx, |g, _, _| g.samples.kit.put("command.open", 0.)),
                    )
                    .bare()
                    .initial_focus(&gpui_kit::Focusable::focus_handle(query.read(cx), cx))
                    .child(finder),
                ),
            |g, _, _| g.samples.kit.clear("command."),
        )]
    },
};

static SPLIT_BUTTON: Sheet = Sheet {
    name: "SplitButton",
    signature: "ui.split_button(id, label, kind, click, items)",
    usage: "用于有一个默认方式和几个备选方式的操作，例如导出。",
    pointer: "左侧立即执行，右侧箭头打开菜单。",
    keyboard: &[
        ("Tab", "依次聚焦两个部分。"),
        ("Space / Enter", "执行默认操作，或打开菜单。"),
        ("Esc", "关闭菜单。"),
    ],
    sizes: "与普通按钮同高，两部分连成一体。箭头一侧宽 20，随尺寸加宽。",
    parameters: &[
        ID,
        ("label", "Into<SharedString>", "必填", "默认操作的名称。"),
        ("kind", "ButtonKind", "必填", "两部分使用相同的样式。"),
        ("click", "&ClickEvent", "必填", "执行默认操作。"),
        ("items", "IntoIterator<MenuItem>", "必填", "备选操作。"),
        (
            ".look",
            "ButtonLook",
            "由 kind 决定",
            "实底、浮起、描边、浅底或透明。",
        ),
        (".tone", "Tone", "由 kind 决定", "含义对应的颜色。"),
        (".disabled", "bool", "false", "两部分都不能使用。"),
    ],
    stories: |_, l, _| {
        let ui = l.ui;
        let build = |id: &'static str, kind| {
            let pick = |title: &'static str| {
                MenuItem::new(title).on_select(move |window, cx| Toast::new(title).show(window, cx))
            };
            ui.split_button(
                id,
                t("导出 PDF"),
                kind,
                |_, window, cx| Toast::new(t("导出 PDF")).show(window, cx),
                [
                    pick(t("导出 DOCX")),
                    pick(t("导出图片")),
                    pick(t("导出 Markdown")),
                ],
            )
        };
        vec![story(
            "导出格式",
            "最常用的格式放在左侧，其他格式在菜单中。",
            "ui.split_button(\"export\", \"导出 PDF\", ButtonKind::Primary,\n    export_pdf, [MenuItem::new(\"导出 DOCX\").on_select(export_docx)])",
            row(16.)
                .child(build("demo-export", ButtonKind::Primary))
                .child(build("export-neutral", ButtonKind::Neutral))
                .child(build("export-outline", ButtonKind::Neutral).look(ButtonLook::Outline))
                .child(build("export-raised", ButtonKind::Neutral).look(ButtonLook::Raised))
                .child(build("export-ghost", ButtonKind::Ghost))
                .child(build("export-danger", ButtonKind::Danger))
                .child(build("export-off", ButtonKind::Primary).disabled(true)),
            keep,
        )]
    },
};

static TOOL_SPLIT: Sheet = Sheet {
    name: "ToolSplit",
    signature: "tool_split(id, label, more, icon, tools)",
    usage: "用于会反复应用同一个值的工具，例如字体颜色和边框。只打开菜单的工具用 `menu_button`，图标和箭头作为一组居中。",
    pointer: "左侧应用当前值，右侧打开面板或菜单。两侧各有悬停和按下状态。",
    keyboard: &[
        ("Tab", "依次聚焦两个部分。"),
        ("Space / Enter", "应用当前值，或打开面板。"),
        ("Esc", "关闭面板，焦点回到箭头。"),
    ],
    sizes: "左侧与图标按钮同大，默认 28，右侧宽 16。`menu_button` 与它同宽。",
    parameters: &[
        ID,
        (
            "label",
            "Into<SharedString>",
            "必填",
            "左侧的名称，也是它的提示。",
        ),
        (
            "more",
            "Into<SharedString>",
            "必填",
            "右侧的名称，例如“选择字体颜色”。",
        ),
        (
            "icon",
            "Into<ToolIcon>",
            "必填",
            "普通图标，或用 ToolIcon::Accent 显示将要应用的颜色。",
        ),
        (
            ".opens",
            "FnOnce(Button) -> E",
            "必填",
            "接收右侧按钮，把它作为触发器传给 ui.menu 或 ui.popover。",
        ),
        (".on_click", "&ClickEvent", "未绑定", "点击左侧时调用。"),
        (".toggled", "bool", "无", "选中底色覆盖整个按钮。"),
        (DISABLED.0, DISABLED.1, DISABLED.2, "同时停用两侧。"),
        (
            ".action_disabled / .more_disabled",
            "bool",
            "false",
            "只停用其中一侧。",
        ),
    ],
    stories: |g, l, cx| {
        const COLORS: [Swatch; 4] = [
            Swatch {
                name: "红色",
                rgb: 0xc00000,
            },
            Swatch {
                name: "橙色",
                rgb: 0xed7d31,
            },
            Swatch {
                name: "绿色",
                rgb: 0x548235,
            },
            Swatch {
                name: "蓝色",
                rgb: 0x2f5597,
            },
        ];
        let (ui, tools) = (l.ui, l.tools());
        let ink = COLORS[g.samples.kit.index("split.ink", 0)].rgb;
        let applied = COLORS[g.samples.kit.index("split.applied", 3)].rgb;
        let open = g.samples.kit.is("split.open", false);
        let at = |rgb: u32| {
            COLORS
                .iter()
                .position(|color| color.rgb == rgb)
                .unwrap_or(0)
        };
        let apply = press(cx, move |g, _, _| {
            g.samples.kit.put("split.applied", at(ink) as f32)
        });
        let change = cx.listener(|g, open: &bool, _, cx| {
            g.samples.kit.put("split.open", f32::from(u8::from(*open)));
            cx.notify();
        });
        let choose = cx.listener(move |g, rgb: &u32, _, cx| {
            let at = at(*rgb) as f32;
            g.samples.kit.put("split.ink", at);
            g.samples.kit.put("split.applied", at);
            g.samples.kit.put("split.open", 0.);
            cx.notify();
        });
        let color = tool_split(
            "demo-split",
            t("字体颜色"),
            t("选择字体颜色"),
            ToolIcon::Accent(IconName::TextColor, ink),
            tools,
        )
        .on_click(apply)
        .opens(move |trigger| {
            ui.popover("demo-split-panel", trigger)
                .width(224.)
                .open(open)
                .on_open_change(change)
                .child(swatches("demo-split-colors", &COLORS, ink, tools, choose))
        });
        let sample = |id: &'static str, icon: IconName| {
            tool_split(id, t("下划线"), t("选择下划线样式"), icon, tools).opens(move |trigger| {
                ui.menu(
                    (id, 1usize),
                    trigger,
                    [
                        MenuItem::new(t("单线")).chosen(true),
                        MenuItem::new(t("双线")).chosen(false),
                    ],
                )
            })
        };
        let underline = IconName::Underline;
        vec![
            story(
                "字体颜色",
                "先在右侧选一个颜色，之后点左侧就能重复应用。",
                "tool_split(\"ink\", \"字体颜色\", \"选择字体颜色\",\n    ToolIcon::Accent(IconName::TextColor, self.ink), tools)\n    .on_click(apply_ink)\n    .opens(move |trigger| ui.popover(\"ink-panel\", trigger).child(colors))",
                row(16.).child(color).child(
                    div()
                        .text_color(gpui_kit::rgb(applied))
                        .font_weight(quirekit_ui::MEDIUM)
                        .child(t("平江路的清晨")),
                ),
                |g, _, _| g.samples.kit.clear("split."),
            ),
            story(
                "状态",
                "依次为普通、选中、停用左侧、停用右侧、全部停用，以及只打开菜单的按钮。",
                "tool_split(id, \"下划线\", \"选择下划线样式\", IconName::Underline, tools)\n    .toggled(self.underline)\n    .more_disabled(self.locked)\n    .opens(move |trigger| ui.menu(\"underline-menu\", trigger, styles))",
                row(16.)
                    .child(sample("split-rest", underline))
                    .child(sample("split-on", underline).toggled(true))
                    .child(sample("split-left", underline).action_disabled(true))
                    .child(sample("split-right", underline).more_disabled(true))
                    .child(sample("split-off", underline).disabled(true))
                    .child(
                        ui.menu(
                            "demo-align",
                            menu_button(
                                "demo-align-open",
                                t("段落对齐"),
                                IconName::AlignCenter,
                                tools,
                            ),
                            [
                                MenuItem::new(t("左对齐"))
                                    .icon(IconName::AlignStart)
                                    .chosen(false),
                                MenuItem::new(t("居中"))
                                    .icon(IconName::AlignCenter)
                                    .chosen(true),
                            ],
                        ),
                    ),
                keep,
            ),
        ]
    },
};

static GRID: Sheet = Sheet {
    name: "GridPicker",
    signature: "ui.grid_picker(id, label, (rows, columns), choose)",
    usage: "用于插入表格。需要更大的表格时，用 `.custom(limit)` 加上行数和列数输入框。",
    pointer: "划过格子时显示行数和列数，点击确认。",
    keyboard: &[
        ("方向键", "增减行数和列数。"),
        (
            "Home / End",
            "到第一列或最后一列，加 Ctrl 或 Command 时到最小或最大尺寸。",
        ),
        ("Enter", "确认当前尺寸。"),
    ],
    sizes: "格子 20，触控 28。",
    parameters: &[
        ID,
        LABEL,
        ("size", "(usize, usize)", "必填", "可选的最大行数和列数。"),
        (
            "choose",
            "&(usize, usize)",
            "必填",
            "接收选择的行数和列数。",
        ),
        (
            "custom",
            "usize",
            "无",
            "提供自定义行列输入框，值为行数和列数的上限。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let open = g.samples.kit.is("grid.open", false);
        let rows = g.samples.kit.index("grid.rows", 0);
        let columns = g.samples.kit.index("grid.columns", 0);
        vec![story(
            "插入表格",
            "打开面板，划过格子后点击。",
            "ui.popover(\"table\", trigger).child(\n    ui.grid_picker(\"size\", \"表格尺寸\", (8, 10),\n        cx.listener(|this, &(rows, columns), _, cx| {\n            this.insert_table(rows, columns, cx);\n        }),\n    ).custom(63),\n)",
            column(10.)
                .items_center()
                .child(
                    ui.popover(
                        "demo-grid",
                        tool_button("demo-grid-open", t("插入表格"), IconName::Table),
                    )
                    .open(open)
                    .on_open_change(super::state::flag(cx, "grid.open"))
                    .width(if l.narrow { 312. } else { 232. })
                    .child(
                        ui.grid_picker(
                            "grid-size",
                            t("表格尺寸"),
                            (8, 10),
                            cx.listener(|g, &(rows, columns): &(usize, usize), _, cx| {
                                g.samples.kit.put("grid.rows", rows as f32);
                                g.samples.kit.put("grid.columns", columns as f32);
                                g.samples.kit.put("grid.open", 0.);
                                cx.notify();
                            }),
                        )
                        .custom(63),
                    ),
                )
                .child(text(
                    ui,
                    if rows == 0 {
                        t("尚未插入").into()
                    } else {
                        fill(t("已插入 {} 行 {} 列的表格"), &[&rows, &columns])
                    },
                )),
            |g, _, _| g.samples.kit.clear("grid."),
        )]
    },
};
