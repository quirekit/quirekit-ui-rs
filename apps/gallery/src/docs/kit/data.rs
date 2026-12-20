use super::state::{index, toggle};
use super::*;
use crate::words::{PerLanguage, fill, t};
use gpui_kit::{Axis, component::resizable::resizable_panel};
use quirekit_ui::{ButtonKind, Choice, Column, IconName, Step, Tone, TreeNode};
use std::rc::Rc;

pub(super) const ENTRIES: &[Entry] = &[
    page(&TABLE, "表格", "按列对比多条记录，支持排序和选择行。"),
    page(&TREE, "树形列表", "浏览有层级的内容，例如文件夹。"),
    page(&LIST, "列表框", "直接列出选项，支持单选和多选。"),
    page(&RESULTS, "结果列表", "查找时列出每处匹配，上万条也不卡。"),
    page(&COLLAPSIBLE, "折叠面板", "收起暂时不需要的内容。"),
    page(&STEPS, "步骤条", "显示任务分几步，以及现在在哪一步。"),
    page(&PAGINATION, "分页", "把较长的列表分成多页。"),
    page(&BREADCRUMB, "面包屑", "显示当前位置，并返回上级。"),
    page(&SPLIT, "分栏", "拖动分隔线调整两侧的宽度。"),
    page(
        &super::viewing::DIFF,
        "差异对比",
        "逐行显示两个版本之间的增减。",
    ),
];

const FILES: [(&str, &str, u32); 5] = [
    ("苏州两日行程.docx", "林知夏", 248),
    ("园林预约清单.xlsx", "周远", 36),
    ("旅行照片.pptx", "Mia", 18_400),
    ("住宿合同.pdf", "陈默", 512),
    ("手绘地图.png", "苏禾", 2_048),
];

fn size(kilobytes: u32) -> String {
    if kilobytes >= 1024 {
        format!("{:.1} MB", kilobytes as f32 / 1024.)
    } else {
        format!("{kilobytes} KB")
    }
}

static TABLE: Sheet = Sheet {
    name: "Table",
    signature: "ui.table(id, label, columns, count, cells)",
    usage: "用于需要逐列比较的内容。只有一条记录时使用描述列表。",
    pointer: "点击可排序的列标题切换顺序，点击行选择记录。",
    keyboard: &[
        ("Tab", "依次聚焦可排序的列标题和整个内容区。"),
        ("↑ / ↓", "在内容区移动到上一行或下一行。"),
        ("PageUp / PageDown", "移动一屏。"),
        ("Home / End", "跳到第一行或最后一行。"),
        ("Space / Enter", "切换排序，或选择当前行。"),
    ],
    sizes: "行高 38，触控 52。设置高度后标题固定，内容滚动，各行等高。",
    parameters: &[
        ID,
        LABEL,
        (
            "columns",
            "IntoIterator<Column>",
            "必填",
            "标题、宽度、对齐方式和是否可排序。",
        ),
        ("count", "usize", "必填", "行数。"),
        (
            "cells",
            "Fn(usize, …) -> Vec<AnyElement>",
            "必填",
            "按位置给出一行的单元格，顺序由宿主决定。",
        ),
        (
            ".sort",
            "Option<(usize, bool)>",
            "None",
            "当前排序的列，true 为升序。",
        ),
        (".on_sort", "&usize", "未绑定", "点击可排序的列标题时调用。"),
        (".selected", "Vec<usize>", "空", "选中的行。"),
        (".on_select", "&usize", "未绑定", "点击行时调用。"),
        (".striped", "—", "分隔线", "用交替底色代替分隔线。"),
        (
            ".height",
            "f32",
            "按内容",
            "内容区的最大高度。只创建看得见的行，超过一百行时应设置。",
        ),
        (
            ".empty",
            "Into<SharedString>",
            "暂无数据",
            "没有记录时显示的文字。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let by = kit.index("table.by", 2);
        let up = kit.is("table.up", false);
        let mut files = FILES.map(|(name, owner, size)| (t(name), t(owner), size));
        files.sort_by(|a, b| {
            let order = if by == 0 { a.0.cmp(b.0) } else { a.2.cmp(&b.2) };
            if up { order } else { order.reverse() }
        });
        let columns = || {
            let owner = (!l.narrow).then(|| Column::new(t("作者")).width(84.));
            [Some(Column::new(t("名称")).sortable()), owner]
                .into_iter()
                .flatten()
                .chain([Column::new(t("大小")).width(92.).end().sortable()])
        };
        let narrow = l.narrow;
        let cells = move |name: SharedString, owner: &'static str, kilobytes: u32| {
            let mut cells = vec![div().truncate().child(name).into_any_element()];
            if !narrow {
                cells.push(text(ui, owner));
            }
            cells.push(text(ui, size(kilobytes)));
            cells
        };
        let last = columns().count() - 1;
        vec![
            story(
                "排序与选择",
                "点击“名称”或“大小”排序，再次点击反转顺序。点击行可以多选。",
                "ui.table(\"files\", \"文件\", [\n    Column::new(\"名称\").sortable(),\n    Column::new(\"大小\").width(92.).end().sortable(),\n], files.len(), cells)\n    .sort(Some((self.column, self.ascending))).on_sort(sort)\n    .selected(self.rows.clone()).on_select(select)",
                ui.table(
                    "demo-table",
                    t("文件"),
                    columns(),
                    files.len(),
                    move |at, _, _| {
                        let (name, owner, size) = files[at];
                        cells(name.into(), owner, size)
                    },
                )
                .sort(Some((if by == 0 { 0 } else { last }, up)))
                .on_sort(cx.listener(move |g, &at: &usize, _, cx| {
                    let kit = &mut g.samples.kit;
                    let key = if at == 0 { 0. } else { 2. };
                    let same = kit.number("table.by", 2.) == key;
                    let up = !same || !kit.is("table.up", false);
                    kit.put("table.by", key);
                    kit.put("table.up", f32::from(u8::from(up)));
                    // Positions refer to the previous order.
                    kit.clear("table.rows");
                    cx.notify();
                }))
                .selected(kit.set("table.rows", &[1]))
                .on_select(toggle(cx, "table.rows", &[1])),
                |g, _, _| g.samples.kit.clear("table."),
            ),
            story(
                "一万行",
                "列标题保持可见。只创建看得见的行，滚动与行数无关。",
                "ui.table(id, label, columns, 10_000, cells).striped().height(240.)",
                ui.table(
                    "table-scroll",
                    t("文件"),
                    columns(),
                    MANY,
                    move |at, _, _| {
                        let (name, owner, size) = FILES[at % FILES.len()];
                        cells(format!("{} {}", at + 1, t(name)).into(), t(owner), size)
                    },
                )
                .striped()
                .height(240.)
                .selected(kit.set("table.many", &[]))
                .on_select(toggle(cx, "table.many", &[])),
                keep,
            ),
            story(
                "没有记录",
                "说明为什么为空，列标题仍然保留。",
                "ui.table(id, label, columns, 0, cells).empty(\"没有符合条件的文件\")",
                ui.table("table-empty", t("文件"), columns(), 0, |_, _, _| {
                    Vec::new()
                })
                .empty(t("没有符合条件的文件")),
                keep,
            ),
        ]
    },
};

/// Rows of the long examples.
const MANY: usize = 10_000;

thread_local! {
    /// A hundred folders of a hundred documents, built once.
    static ARCHIVE: PerLanguage<Rc<[TreeNode]>> = const { PerLanguage::new() };
}

fn archive() -> Rc<[TreeNode]> {
    (0..MANY / 100)
        .map(|at| {
            TreeNode::new(format!("folder-{at}"), fill(t("第 {} 卷"), &[&(at + 1)]))
                .icon(IconName::Folder)
                .note("100")
                .children((0..100).map(|page| {
                    TreeNode::new(
                        format!("page-{at}-{page}"),
                        fill(t("第 {} 篇"), &[&(page + 1)]),
                    )
                    .icon(IconName::FileText)
                }))
        })
        .collect()
}

fn nodes() -> Vec<TreeNode> {
    vec![
        TreeNode::new("trips", t("旅行"))
            .icon(IconName::Folder)
            .note("3")
            .children([
                TreeNode::new("suzhou", t("苏州两日行程")).icon(IconName::FileText),
                TreeNode::new("hangzhou", t("杭州"))
                    .icon(IconName::Folder)
                    .children([
                        TreeNode::new("lake", t("环湖路线")).icon(IconName::FileText),
                        TreeNode::new("tea", t("茶园预约")).icon(IconName::FileText),
                    ]),
            ]),
        TreeNode::new("work", t("工作"))
            .icon(IconName::Folder)
            .children([TreeNode::new("plan", t("年度计划")).icon(IconName::FileSpreadsheet)]),
        TreeNode::new("locked", t("已归档"))
            .icon(IconName::Archive)
            .disabled(true),
    ]
}

static TREE: Sheet = Sheet {
    name: "Tree",
    signature: "ui.tree(id, label, nodes, &open, toggle, select)",
    usage: "用于文件夹和目录。只有一层时使用列表框。",
    pointer: "点击箭头展开或收起，点击文字选择。两个操作互不影响。",
    keyboard: &[
        ("↑ / ↓", "选择上一行或下一行，跳过禁用项。"),
        ("→", "展开当前项，已展开时进入第一个子项。"),
        ("←", "收起当前项，已收起时回到上级。"),
        ("PageUp / PageDown", "移动一屏。"),
        ("Home / End", "跳到第一行或最后一行。"),
    ],
    sizes: "行高 32，触控 44。每级缩进 16。",
    parameters: &[
        ID,
        LABEL,
        (
            "nodes",
            "Into<Rc<[TreeNode]>>",
            "必填",
            "每项有不随名称变化的 key，可嵌套子项。内容多时保存 Rc，避免每次重建。",
        ),
        ("open", "&[SharedString]", "必填", "已展开的 key。"),
        ("toggle", "&SharedString", "必填", "请求展开或收起一项。"),
        ("select", "&SharedString", "必填", "请求选择一项。"),
        (
            ".selected",
            "Option<SharedString>",
            "None",
            "当前选中的 key。",
        ),
        (".hide_guides", "—", "显示", "不显示层级参考线。"),
        (
            ".ink_only",
            "—",
            "底色",
            "选中的行只用强调色文字标出，用于大纲。",
        ),
        (".height", "f32", "按内容", "最大高度。只创建看得见的行。"),
        (
            ".follow",
            "ScrollHandle",
            "无",
            "外层滚动区的句柄。选中的行改变时滚入视野。设置 height 后不需要。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let build = |id: &'static str, nodes: Rc<[TreeNode]>| {
            let kit = &g.samples.kit;
            ui.tree(
                id,
                t("文件夹"),
                nodes,
                &kit.open,
                cx.listener(|g, key: &SharedString, _, cx| {
                    let open = &mut g.samples.kit.open;
                    match open.iter().position(|item| item == key) {
                        Some(at) => {
                            open.remove(at);
                        }
                        None => open.push(key.clone()),
                    }
                    cx.notify();
                }),
                cx.listener(|g, key: &SharedString, _, cx| {
                    g.samples.kit.branch = Some(key.clone());
                    cx.notify();
                }),
            )
            .selected(kit.branch.clone())
        };
        let reset = |g: &mut Guide, _: &mut Window, _: &mut Context<Guide>| {
            g.samples.kit.open = vec!["trips".into()];
            g.samples.kit.branch = Some("suzhou".into());
        };
        vec![
            story(
                "文件夹",
                "点击箭头展开，点击名称选择。聚焦后可以只用方向键浏览。",
                "ui.tree(\"files\", \"文件夹\", nodes, &self.open, toggle, select)\n    .selected(self.current.clone())",
                div()
                    .w_full()
                    .max_w(px(280.))
                    .child(build("demo-tree", nodes().into())),
                reset,
            ),
            story(
                "大纲",
                "当前行只用强调色文字标出。",
                "ui.tree(id, label, nodes, &open, toggle, select)\n    .selected(self.current.clone())\n    .ink_only()",
                div()
                    .w_full()
                    .max_w(px(280.))
                    .child(build("demo-outline", nodes().into()).ink_only()),
                reset,
            ),
            story(
                "一万项",
                "只创建看得见的行。方向键移动时，选中的行会滚入视野。",
                "ui.tree(id, label, self.nodes.clone(), &open, toggle, select)\n    .height(240.)",
                div()
                    .w_full()
                    .max_w(px(280.))
                    .child(build("tree-many", ARCHIVE.with(|it| it.get(archive))).height(240.)),
                reset,
            ),
        ]
    },
};

static LIST: Sheet = Sheet {
    name: "ListBox",
    signature: "ui.listbox(id, label, choices, &selected, change)",
    usage: "空间充足、希望选项始终可见时使用。空间有限时使用下拉选择。",
    pointer: "点击一行选择，禁用项显示禁止符号。",
    keyboard: &[
        ("Tab", "整个列表只有一个停靠点。"),
        ("↑ / ↓", "移动高亮，跳过禁用项。"),
        ("Enter / Space", "选择高亮的一行。"),
    ],
    sizes: "单行高 28，带说明时约 46。面板圆角 10。",
    parameters: &[
        ID,
        LABEL,
        (
            "choices",
            "IntoIterator<Choice<T>>",
            "必填",
            "可带图标和说明。",
        ),
        ("selected", "&[T]", "必填", "选中的值，单选时最多一项。"),
        (
            "change",
            "&T",
            "必填",
            "接收点击的值。替换即单选，切换即多选。",
        ),
        (".height", "f32", "按内容", "最大高度，超出后滚动。"),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let access = [
            (t("仅自己"), t("其他人无法打开"), IconName::Lock),
            (t("团队成员"), t("同一团队的人可以编辑"), IconName::Users),
            (t("任何人"), t("有链接就能阅读"), IconName::Globe),
        ];
        let columns = [t("名称"), t("作者"), t("大小"), t("修改时间"), t("标签")];
        vec![
            story(
                "访问权限",
                "说明文字帮助比较各个选项。",
                "ui.listbox(\"access\", \"访问权限\", [\n    Choice::new(\"me\", 0, \"仅自己\")\n        .description(\"其他人无法打开\").icon(IconName::Lock),\n], &[self.access], change)",
                div().w_full().max_w(px(300.)).child(
                    ui.listbox(
                        "demo-list",
                        t("访问权限"),
                        access
                            .into_iter()
                            .enumerate()
                            .map(|(at, (name, note, icon))| {
                                Choice::new(("access", at), at, name)
                                    .description(note)
                                    .icon(icon)
                            }),
                        &[kit.index("list.access", 1)],
                        index(cx, "list.access"),
                    ),
                ),
                |g, _, _| g.samples.kit.clear("list.access"),
            ),
            story(
                "选择多列",
                "宿主在回调中切换每一项，就成为多选列表。",
                "ui.listbox(\"columns\", \"显示的列\", columns, &self.columns,\n    cx.listener(|this, column, _, cx| this.toggle(*column, cx)),\n).height(130.)",
                div().w_full().max_w(px(220.)).child(
                    ui.listbox(
                        "list-columns",
                        t("显示的列"),
                        columns.into_iter().enumerate().map(|(at, name)| {
                            Choice::new(("list-column", at), at, name).disabled(at == 0)
                        }),
                        &kit.set("list.columns", &[0, 2]),
                        toggle(cx, "list.columns", &[0, 2]),
                    )
                    .height(130.),
                ),
                |g, _, _| g.samples.kit.clear("list.columns"),
            ),
        ]
    },
};

static RESULTS: Sheet = Sheet {
    name: "ResultList",
    signature: "ui.result_list(id, label, count, current, draw, choose)",
    usage: "放在查找框下方，列出每处匹配。让用户挑选选项时使用列表框。",
    pointer: "点击一行跳到那一处，焦点留在查找框里。",
    keyboard: STILL,
    sizes: "行高 28，字号 12，最高 320，超出后滚动。没有结果时不占位置。",
    parameters: &[
        ID,
        LABEL,
        ("count", "usize", "必填", "共有多少行。"),
        (
            "current",
            "Option<usize>",
            "必填",
            "当前的一行，用底色标出，改变时滚到可见处。",
        ),
        (
            "draw",
            "Fn(usize, ..) -> impl IntoElement",
            "必填",
            "一行的内容，只为看得见的行调用。",
        ),
        ("choose", "Fn(usize, ..)", "必填", "接收点击的是第几行。"),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let current = kit.index("results.current", 2);
        let found = ui.colors().tone(Tone::Warning).soft;
        let choose = cx.listener(|g, at: &usize, _, cx| {
            g.samples.kit.put("results.current", *at as f32);
            cx.notify();
        });
        let go = |by: isize| {
            cx.listener(move |g, _: &gpui_kit::ClickEvent, _, cx| {
                let kit = &mut g.samples.kit;
                let at = kit.index("results.current", 2) as isize + by;
                kit.put("results.current", at.rem_euclid(10_000) as f32);
                cx.notify();
            })
        };
        vec![story(
            "一万处匹配",
            "用按钮前后切换，当前的一行会滚入视野。",
            "ui.result_list(\"found\", \"查找结果\", found.len(), self.current,\n    move |at, _, _| line(&found[at]),\n    cx.processor(|this, at, _, cx| this.go_to(at, cx)),\n)",
            div()
                .w_full()
                .max_w(px(300.))
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .flex()
                        .gap(px(8.))
                        .child(
                            ui.button("results-previous", t("上一个"), ButtonKind::Neutral)
                                .on_click(go(-1)),
                        )
                        .child(
                            ui.button("results-next", t("下一个"), ButtonKind::Neutral)
                                .on_click(go(1)),
                        ),
                )
                .child(ui.result_list(
                    "demo-results",
                    t("查找结果"),
                    10_000,
                    Some(current),
                    move |at, _, _| {
                        let before = fill(t("第 {} 段，正文里的"), &[&(at + 1)]);
                        let range = before.len()..before.len() + t("文档").len();
                        let text = fill(t("{}文档可以导出为其他格式，也可以多人编辑"), &[&before]);
                        let style = gpui_kit::HighlightStyle {
                            background_color: Some(found.into()),
                            ..Default::default()
                        };
                        gpui_kit::StyledText::new(text).with_highlights([(range, style)])
                    },
                    move |at, window, cx| choose(&at, window, cx),
                )),
            |g, _, _| g.samples.kit.clear("results.current"),
        )]
    },
};

static COLLAPSIBLE: Sheet = Sheet {
    name: "Collapsible",
    signature: "ui.collapsible(id, title, open, change).child(content)",
    usage: "用于高级设置和常见问题。常用内容应始终显示。",
    pointer: "整行标题都可以点击，箭头随状态转动。",
    keyboard: PRESS,
    sizes: "标题行高 32，触控 48。内容与标题文字对齐。",
    parameters: &[
        ID,
        ("title", "Into<SharedString>", "必填", "说明收起的内容。"),
        ("open", "bool", "必填", "是否展开，由宿主保存。"),
        (
            "change",
            "&bool",
            "必填",
            "接收下一状态。只允许展开一项时，由宿主收起其他项。",
        ),
        (".note", "Into<SharedString>", "无", "标题右侧的摘要。"),
        (".icon", "IconName", "无", "标题前的图标。"),
        (".filled", "—", "透明", "每项使用浮起的底面。"),
        DISABLED,
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let open = kit.set("collapsible.open", &[0]);
        let one = kit.index("collapsible.one", 0);
        let parts = [
            (
                t("页面设置"),
                t("A4，纵向"),
                t("页边距上下 2.54 厘米，左右 3.18 厘米。"),
            ),
            (
                t("页眉与页脚"),
                t("已启用"),
                t("奇偶页使用相同的页眉，页脚显示页码。"),
            ),
            (t("打印选项"), t("双面"), t("按长边翻页，草稿模式关闭。")),
        ];
        let questions = [
            (
                t("离线时能编辑吗？"),
                t("可以。修改保存在本机，联网后自动同步。"),
            ),
            (
                t("可以恢复旧版本吗？"),
                t("可以。打开版本记录，选择时间点后恢复。"),
            ),
        ];
        vec![
            story(
                "设置分组",
                "各组可以同时展开，右侧摘要让收起的内容仍有信息。",
                "ui.collapsible(\"page\", \"页面设置\", self.open, change)\n    .note(\"A4，纵向\").child(content)",
                column(2.).children(parts.into_iter().enumerate().map(|(at, part)| {
                    ui.collapsible(
                        ("demo-section", at),
                        part.0,
                        open.contains(&at),
                        cx.listener(move |g, _: &bool, _, cx| {
                            g.samples.kit.toggle("collapsible.open", &[0], at);
                            cx.notify();
                        }),
                    )
                    .note(part.1)
                    .child(part.2)
                })),
                |g, _, _| g.samples.kit.clear("collapsible.open"),
            ),
            story(
                "一次展开一项",
                "展开新的一项时，宿主收起原来的内容。",
                "ui.collapsible((\"question\", at), title, self.open == Some(at), change)\n    .filled().child(answer)",
                column(8.).children(questions.into_iter().enumerate().map(
                    |(at, (title, answer))| {
                        ui.collapsible(
                            ("question", at),
                            title,
                            one == at,
                            cx.listener(move |g, &next: &bool, _, cx| {
                                let shown = if next { at } else { usize::from(u8::MAX) };
                                g.samples.kit.put("collapsible.one", shown as f32);
                                cx.notify();
                            }),
                        )
                        .filled()
                        .child(answer)
                    },
                )),
                |g, _, _| g.samples.kit.clear("collapsible.one"),
            ),
        ]
    },
};

static STEPS: Sheet = Sheet {
    name: "Steps",
    signature: "ui.steps(id, [Step::new(title), …], current)",
    usage: "用于三到五步的任务。步骤更多时分成几个阶段。",
    pointer: "绑定回调后，可以点击已完成的步骤返回。后面的步骤不能点击。",
    keyboard: PRESS,
    sizes: "序号圆 24，连线宽 2。窄窗口适合纵向排列。",
    parameters: &[
        ID,
        (
            "steps",
            "IntoIterator<Step>",
            "必填",
            "标题、说明和是否失败。",
        ),
        (
            "current",
            "usize",
            "必填",
            "当前步骤，从 0 开始。等于总数时表示全部完成。",
        ),
        (".vertical", "—", "横向", "改为纵向，说明文字有更多空间。"),
        (".on_change", "&usize", "未绑定", "点击已完成的步骤时调用。"),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let at = g.samples.kit.index("steps.at", 1);
        let next = ui
            .button(
                "demo-steps-next",
                if at >= 3 {
                    t("重新开始")
                } else {
                    t("下一步")
                },
                quirekit_ui::ButtonKind::Neutral,
            )
            .on_click(press(cx, move |g, _, _| {
                let next = if at >= 3 { 0 } else { at + 1 };
                g.samples.kit.put("steps.at", next as f32);
            }));
        let steps = ui
            .steps(
                "demo-steps",
                [t("选择文件"), t("核对内容"), t("完成导入")].map(Step::new),
                at,
            )
            .on_change(index(cx, "steps.at"));
        vec![
            story(
                "导入向导",
                "点击下一步前进，点击已完成的步骤返回。",
                "ui.steps(\"import\", [\n    Step::new(\"选择文件\"), Step::new(\"核对内容\"), Step::new(\"完成导入\"),\n], self.step).on_change(go_back)",
                column(16.)
                    .items_center()
                    .child(if l.narrow { steps.vertical() } else { steps })
                    .child(next),
                |g, _, _| g.samples.kit.clear("steps."),
            ),
            story(
                "纵向与失败",
                "失败的步骤用图标和颜色标出，说明写明原因。",
                "ui.steps(\"publish\", [\n    Step::new(\"检查链接\").failed(true).description(\"2 个链接无法打开\"),\n], 1).vertical()",
                div().w_full().max_w(px(260.)).child(
                    ui.steps(
                        "steps-failed",
                        [
                            Step::new(t("检查拼写")).description(t("没有发现问题")),
                            Step::new(t("检查链接"))
                                .description(t("2 个链接无法打开"))
                                .failed(true),
                            Step::new(t("发布")).description(t("处理完问题后继续")),
                        ],
                        1,
                    )
                    .vertical(),
                ),
                keep,
            ),
        ]
    },
};

static PAGINATION: Sheet = Sheet {
    name: "Pagination",
    signature: "ui.pagination(id, page, pages, change)",
    usage: "用于需要记住位置的列表。浏览动态等内容时连续滚动更自然。",
    pointer: "点击页码或箭头。到达两端时箭头显示禁止符号。",
    keyboard: PRESS,
    sizes: "每个页码与按钮同高，间隔 2。宽度不够时换行。",
    parameters: &[
        ID,
        ("page", "usize", "必填", "当前页，从 1 开始。"),
        ("pages", "usize", "必填", "总页数。"),
        ("change", "&usize", "必填", "接收要打开的页码。"),
        (
            ".visible",
            "usize",
            "7",
            "最多显示几个页码，其余用省略号代替。",
        ),
        (".compact", "—", "页码", "只显示当前页和总页数。"),
        DISABLED,
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let page = g.samples.kit.index("pagination.page", 4);
        vec![
            story(
                "页码",
                "省略号随当前页移动，首页和末页始终可见。",
                "ui.pagination(\"pages\", self.page, 20,\n    cx.listener(|this, page, _, cx| {\n        this.page = *page;\n        cx.notify();\n    }),\n)",
                ui.pagination("demo-pages", page, 20, index(cx, "pagination.page"))
                    .visible(if l.narrow { 3 } else { 7 }),
                |g, _, _| g.samples.kit.clear("pagination."),
            ),
            story(
                "紧凑布局",
                "空间有限时只显示当前页和总页数。",
                "ui.pagination(\"pages\", self.page, 20, change).compact()",
                ui.pagination("pages-compact", page, 20, index(cx, "pagination.page"))
                    .compact(),
                |g, _, _| g.samples.kit.clear("pagination."),
            ),
        ]
    },
};

static BREADCRUMB: Sheet = Sheet {
    name: "Breadcrumb",
    signature: "ui.breadcrumb(id, parts, open)",
    usage: "用于层级较深的页面。只有一层时不需要。",
    pointer: "上级页面悬停时显示浅底色，当前页面不能点击。",
    keyboard: &[("Tab", "依次聚焦上级页面。"), ("Enter", "打开聚焦的页面。")],
    sizes: "字号跟随控件尺寸，箭头 14。空间不足时换行。",
    parameters: &[
        ID,
        (
            "parts",
            "IntoIterator",
            "必填",
            "从最上级到当前页面的名称。",
        ),
        ("open", "&usize", "必填", "接收点击的位置，从 0 开始。"),
        (
            ".limit",
            "usize",
            "不限",
            "最多显示几项，中间部分用省略号代替。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let path = [t("空间"), t("旅行"), t("江南"), t("苏州"), t("两日行程")];
        let depth = g.samples.kit.index("breadcrumb.at", 4);
        let short = g.samples.kit.index("breadcrumb.short", 4);
        vec![
            story(
                "返回上级",
                "点击任意上级，路径随之缩短。重置后恢复。",
                "ui.breadcrumb(\"path\", [\"空间\", \"旅行\", \"苏州\"],\n    cx.listener(|this, at, _, cx| this.open(*at, cx)),\n)",
                ui.breadcrumb(
                    "demo-path",
                    path.into_iter().take(depth + 1),
                    index(cx, "breadcrumb.at"),
                ),
                |g, _, _| g.samples.kit.clear("breadcrumb."),
            ),
            story(
                "折叠中间层级",
                "保留最上级和离当前页面最近的几级。",
                "ui.breadcrumb(id, parts, open).limit(3)",
                ui.breadcrumb(
                    "path-short",
                    path.into_iter().take(short + 1),
                    index(cx, "breadcrumb.short"),
                )
                .limit(3),
                |g, _, _| g.samples.kit.clear("breadcrumb."),
            ),
        ]
    },
};

static SPLIT: Sheet = Sheet {
    name: "Split",
    signature: "ui.split(id, axis).child(resizable_panel())",
    usage: "用于侧栏加正文、源码加预览。两侧同样重要时才允许调整。",
    pointer: "移到分隔线上时指针变为调整形状，拖动改变宽度。",
    keyboard: STILL,
    sizes: "分隔线宽 1，可拖动的范围更宽。每栏可以设置最小和最大宽度。",
    parameters: &[
        ID,
        (
            "axis",
            "Axis",
            "必填",
            "Horizontal 左右分栏，Vertical 上下分栏。",
        ),
        (
            ".child",
            "ResizablePanel",
            "必填",
            "用 resizable_panel() 创建，可设置 size 和 size_range。",
        ),
    ],
    stories: |_, l, _| {
        let ui = l.ui;
        let pane = |name: &'static str| {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(ui.colors().muted)
                .child(name)
        };
        let frame = || {
            div()
                .w_full()
                .h(px(150.))
                .rounded(px(10.))
                .overflow_hidden()
                .bg(ui.colors().raised_face())
                .shadow(ui.colors().floating())
        };
        vec![
            story(
                "侧栏与正文",
                "拖动中间的分隔线。侧栏最窄 100，最宽 220。",
                "ui.split(\"layout\", Axis::Horizontal)\n    .child(resizable_panel().size(px(130.))\n        .size_range(px(100.)..px(220.)).child(sidebar))\n    .child(resizable_panel().child(content))",
                frame().child(
                    ui.split("demo-split", Axis::Horizontal)
                        .child(
                            resizable_panel()
                                .size(px(130.))
                                .size_range(px(100.)..px(220.))
                                .child(pane(t("目录"))),
                        )
                        .child(resizable_panel().child(pane(t("正文")))),
                ),
                keep,
            ),
            story(
                "上下分栏",
                "适合编辑区加结果区。",
                "ui.split(\"editor\", Axis::Vertical)",
                frame().child(
                    ui.split("split-vertical", Axis::Vertical)
                        .child(
                            resizable_panel()
                                .size(px(75.))
                                .size_range(px(40.)..px(110.))
                                .child(pane(t("编辑"))),
                        )
                        .child(
                            resizable_panel()
                                .size(px(75.))
                                .size_range(px(40.)..px(110.))
                                .child(pane(t("预览"))),
                        ),
                ),
                keep,
            ),
        ]
    },
};
