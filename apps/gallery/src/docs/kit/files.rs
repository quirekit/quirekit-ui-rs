//! Pictures, files and areas that scroll.
use super::state::index;
use super::viewing::picture;
use super::*;
use crate::words::{fill, t};
use gpui_kit::{ScrollHandle, TestSupportExt, point};
use quirekit_ui::{
    AttachmentAction, AttachmentItem, AttachmentState, AttachmentsLayout, ButtonKind, Choice,
    ScrollAxis, ScrollEdge, scroll_to_edge,
};

pub(super) const ENTRIES: &[Entry] = &[
    page(
        &IMAGE,
        "图片",
        "显示一张图片，说明加载和失败，可以点开查看。",
    ),
    page(&ATTACHMENTS, "附件", "列出文件，显示上传进度和可用的操作。"),
    page(&SCROLL, "滚动区域", "在固定大小内滚动，滚动条不占位置。"),
];

static IMAGE: Sheet = Sheet {
    name: "Image",
    signature: "ui.image(id, source, alt)",
    usage: "用于内容里的图片。要一次查看多张时使用图片预览。",
    pointer: "可以查看大图时悬停显示提示，点击打开。加载失败后可以重新加载。",
    keyboard: &[
        ("Tab", "可以查看大图时接收焦点。"),
        ("Enter / Space", "打开大图，或重新加载。"),
    ],
    sizes: "按 width、height 或 aspect 确定大小，圆角 4。放不下时缩小，保持比例。",
    parameters: &[
        ID,
        ("source", "Into<ImageSource>", "必填", "图片的位置或内容。"),
        (
            "alt",
            "Into<SharedString>",
            "必填",
            "图片的内容。只作装饰时留空。",
        ),
        (
            ".title",
            "Into<SharedString>",
            "无",
            "查看大图时显示的标题。",
        ),
        (".width / .height", "f32", "按内容", "图片的大小。"),
        (".aspect", "f32", "无", "宽除以高，加载前就占好位置。"),
        (
            ".fit",
            "ObjectFit",
            "Cover",
            "填满 Cover、完整显示 Contain 等。",
        ),
        (
            ".fallback",
            "Into<ImageSource>",
            "无",
            "加载失败时改用的图片。",
        ),
        (".preview", "—", "不可以", "点击后查看大图。"),
        (
            ".preview_source",
            "Into<ImageSource>",
            "同一张",
            "查看时使用的大图。",
        ),
        (".placeholder", "IntoElement", "灰底", "加载时显示的内容。"),
    ],
    stories: |_, l, _| {
        let ui = l.ui;
        let frame = |image: quirekit_ui::Image| div().w(px(200.)).child(image);
        vec![
            story(
                "点击查看",
                "悬停或聚焦时说明可以打开。",
                "ui.image(\"canal\", source, \"河道与石桥\")\n    .title(\"平江路 · 清晨\")\n    .width(360.)\n    .aspect(1.6)\n    .preview()",
                row(0.).child(
                    div().w(px(360.)).max_w_full().child(
                        ui.image("demo-image", picture(0), t("河道与石桥"))
                            .title(t("平江路 · 清晨"))
                            .width(360.)
                            .aspect(1.6)
                            .preview(),
                    ),
                ),
                keep,
            ),
            story(
                "加载失败",
                "左边可以重新加载，右边改用另一张图片。",
                "ui.image(\"cover\", source, \"文档封面\")\n    .aspect(1.6)\n    .fallback(default_cover)",
                row(16.)
                    .child(frame(
                        ui.image("demo-image-broken", "missing/cover.png", t("文档封面"))
                            .width(200.)
                            .aspect(1.6),
                    ))
                    .child(frame(
                        ui.image("demo-image-fallback", "missing/cover.png", t("文档封面"))
                            .width(200.)
                            .aspect(1.6)
                            .fallback(picture(2)),
                    )),
                keep,
            ),
        ]
    },
};

const FILES: [&str; 4] = ["upload", "failed", "report", "photo"];

static ATTACHMENTS: Sheet = Sheet {
    name: "Attachments",
    signature: "ui.attachments(id, items, on)\nui.attachment(id, item, on)",
    usage: "用于消息和文档里的文件。选择和上传文件使用文件上传。",
    pointer: "点击文件执行第一项操作，图片打开预览。其他操作在右侧或悬停时显示。",
    keyboard: &[
        ("Tab", "依次访问文件和它的操作。"),
        ("Enter / Space", "打开文件或执行操作。"),
    ],
    sizes: "列表每行高 62，图标 28 × 35。网格每格约 120。一行款固定高度，横向滚动。",
    parameters: &[
        ID,
        (
            "items",
            "IntoIterator<AttachmentItem>",
            "必填",
            "名称、大小、缩略图、状态和可用的操作。",
        ),
        (
            "on",
            "&SharedString, AttachmentAction",
            "必填",
            "对哪个文件做什么：Open、Download、Retry 或 Remove。",
        ),
        (
            ".layout",
            "AttachmentsLayout",
            "List",
            "List、Inline、Grid 或 Strip。",
        ),
        (
            ".label",
            "Into<SharedString>",
            "附件",
            "供辅助功能读取的名称。",
        ),
        (".preview", "bool", "true", "点击图片时在这里查看大图。"),
        (
            ".thumbnails",
            "&Entity<Thumbnails>",
            "组件保存",
            "缩小后的图片。长列表里由宿主保存，滚出再滚回时不用重新缩小。",
        ),
        (
            "item.state",
            "AttachmentState",
            "Ready",
            "Ready、Uploading、Failed 或 Unavailable。",
        ),
        ("item.progress", "f32", "未知", "已上传的部分，从 0 到 1。"),
        (
            "item.status",
            "Into<SharedString>",
            "按状态",
            "替换状态的说明。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let layouts = [
            (t("列表"), AttachmentsLayout::List),
            (t("紧凑"), AttachmentsLayout::Inline),
            (t("网格"), AttachmentsLayout::Grid),
            (t("一行"), AttachmentsLayout::Strip),
        ];
        let at = kit.index("files.layout", 0);
        let all = [
            AttachmentItem::new(FILES[0], t("项目资料.zip"))
                .size(7_340_032)
                .state(AttachmentState::Uploading)
                .progress(0.42)
                .actions([AttachmentAction::Remove]),
            if kit.is("files.retried", false) {
                AttachmentItem::new(FILES[1], t("需求说明.pdf"))
                    .size(172_032)
                    .state(AttachmentState::Uploading)
                    .actions([AttachmentAction::Remove])
            } else {
                AttachmentItem::new(FILES[1], t("需求说明.pdf"))
                    .size(172_032)
                    .state(AttachmentState::Failed)
                    .status(t("连接中断，文件已保留"))
                    .actions([AttachmentAction::Retry, AttachmentAction::Remove])
            },
            AttachmentItem::new(FILES[2], t("季度研究报告.pdf"))
                .size(248_320)
                .actions([AttachmentAction::Open, AttachmentAction::Download]),
            AttachmentItem::new(FILES[3], t("平江路.png"))
                .size(96_256)
                .picture(picture(0))
                .alt(t("河道与石桥"))
                .actions([AttachmentAction::Download, AttachmentAction::Remove]),
        ];
        let gone = kit.set("files.gone", &[]);
        let shown = all.into_iter().enumerate();
        let shown = shown
            .filter(|(at, _)| !gone.contains(at))
            .map(|(_, item)| item);
        let said = kit.names("files.said", &[t("点击文件或它的操作。")])[0].clone();
        let guide = cx.weak_entity();
        let files = ui
            .attachments("demo-files", shown, move |id, action, _, cx| {
                let (id, name) = (
                    id.clone(),
                    fill(t("{}：{}"), &[&format!("{action:?}"), &id]),
                );
                let _ = guide.update(cx, |g, cx| {
                    let kit = &mut g.samples.kit;
                    let at = FILES.iter().position(|one| *one == id.as_ref());
                    match action {
                        AttachmentAction::Remove => {
                            kit.toggle("files.gone", &[], at.unwrap_or_default());
                        }
                        AttachmentAction::Retry => kit.put("files.retried", 1.),
                        AttachmentAction::Open | AttachmentAction::Download => {}
                    }
                    kit.put_names("files.said", &[name.into()]);
                    cx.notify();
                });
            })
            .layout(layouts[at].1);
        vec![story(
            "状态与布局",
            "示例不会上传文件。重试、移除和打开都交给宿主处理。",
            "ui.attachments(\"files\", [\n    AttachmentItem::new(\"report\", \"季度研究报告.pdf\")\n        .size(248_320)\n        .actions([AttachmentAction::Open, AttachmentAction::Download]),\n], on_action)\n.layout(AttachmentsLayout::List)",
            column(16.)
                .child(
                    row(0.).justify_start().child(
                        ui.segmented(
                            "demo-files-layout",
                            t("布局"),
                            layouts.iter().enumerate().map(|(at, (name, _))| {
                                Choice::new(("files-layout", at), at, *name)
                            }),
                            &at,
                            index(cx, "files.layout"),
                        ),
                    ),
                )
                .child(files)
                .child(
                    div()
                        .id("files-said")
                        .test_support()
                        .aria_label(said.clone())
                        .child(text(ui, said)),
                ),
            |g, _, _| g.samples.kit.clear("files."),
        )]
    },
};

const FACTS: [(&str, &str); 10] = [
    ("标题", "季度设计方案"),
    ("作者", "陈宇"),
    ("状态", "评审中"),
    ("最近修改", "今天 15:42"),
    ("语言", "简体中文"),
    ("页面大小", "A4"),
    ("默认样式", "正文"),
    ("兼容模式", "现代"),
    ("共享范围", "产品设计组"),
    ("离线访问", "已启用"),
];

/// Days beside people, larger than the place it is shown in.
fn plan(colors: quirekit_ui::Colors) -> impl IntoElement {
    let cell = move |text: String| {
        div()
            .flex_none()
            .w(px(96.))
            .px(px(12.))
            .py(px(10.))
            .border_b_1()
            .border_r_1()
            .border_color(colors.line)
            .text_size(px(13.))
            .line_height(px(21.))
            .child(text)
    };
    let names = [
        t("陈宇"),
        t("林舟"),
        t("周宁"),
        t("陈思"),
        t("林知夏"),
        t("周远"),
        t("陈默"),
    ];
    div()
        .w(px(96. * 11.))
        .flex()
        .flex_col()
        .children(names.into_iter().enumerate().map(move |(at, name)| {
            let days = (1..=10).map(move |day| match (day + at) % 3 {
                0 => fill(t("{} 日 评审"), &[&day]),
                _ => fill(t("{} 日"), &[&day]),
            });
            let row = std::iter::once(name.to_owned()).chain(days);
            div().flex().children(row.map(cell))
        }))
}

static SCROLL: Sheet = Sheet {
    name: "ScrollArea",
    signature: "ui.scroll_area(id)",
    usage: "用于面板和卡片里高度有限的内容。整页滚动不需要它。",
    pointer: "滚动时显示滚动条，可以拖动滑块，或点击空白处跳过去。",
    keyboard: &[
        ("Tab", "有名称时接收焦点。"),
        ("方向键 / Page Up / Page Down", "滚动内容。"),
        ("Home / End", "滚到开头或结尾。"),
    ],
    sizes: "大小由宿主决定。滚动条浮在内容上，不改变内容的宽度。",
    parameters: &[
        ID,
        (
            ".axis",
            "ScrollAxis",
            "Vertical",
            "Vertical、Horizontal 或 Both。",
        ),
        (".always", "—", "滚动时显示", "一直显示滚动条。"),
        (".wide", "—", "细", "较粗的滚动条，便于拖动。"),
        (
            ".label",
            "Into<SharedString>",
            "无",
            "命名后可以用键盘聚焦和滚动。",
        ),
        (
            ".scroll",
            "ScrollHandle",
            "内部创建",
            "从外面读取或改变位置，如 scroll_to_edge。",
        ),
    ],
    stories: |g, l, cx| {
        let (ui, colors) = (l.ui, l.colors);
        let handle: ScrollHandle = g.samples.kit.facts.clone();
        let to = |id: &'static str, label: &'static str, edge| {
            let handle = handle.clone();
            ui.button(id, label, ButtonKind::Neutral)
                .on_click(press(cx, move |_, _, _| scroll_to_edge(&handle, edge)))
        };
        let facts = FACTS.iter().enumerate().map(|(at, (name, value))| {
            div()
                .id(("fact", at))
                .test_support()
                .flex()
                .gap(px(6.))
                .py(px(16.))
                .text_size(px(13.))
                .line_height(px(21.))
                .when(at > 0, |s| s.border_t_1().border_color(colors.line))
                .child(
                    div()
                        .w(px(120.))
                        .flex_none()
                        .text_color(colors.muted)
                        .child(t(name)),
                )
                .child(div().min_w_0().child(t(value)))
        });
        let frame = || {
            div()
                .w_full()
                .max_w(px(560.))
                .mx_auto()
                .rounded(px(4.))
                .border_1()
                .border_color(colors.line)
                .overflow_hidden()
        };
        vec![
            story(
                "文档属性",
                "用 Tab 聚焦后，方向键也能滚动。",
                "ui.scroll_area(\"facts\")\n    .label(\"文档属性\")\n    .scroll(self.scroll.clone())\n    .h(px(240.))\n    .child(facts)\n\nscroll_to_edge(&self.scroll, ScrollEdge::Bottom);",
                column(12.)
                    .child(
                        row(6.)
                            .child(to("scroll-top", t("回到开头"), ScrollEdge::Top))
                            .child(to("scroll-bottom", t("跳到结尾"), ScrollEdge::Bottom)),
                    )
                    .child(
                        frame().child(
                            ui.scroll_area("demo-scroll")
                                .label(t("文档属性"))
                                .scroll(handle.clone())
                                .h(px(240.))
                                .child(div().px(px(16.)).children(facts)),
                        ),
                    ),
                |g, _, _| g.samples.kit.facts.set_offset(point(px(0.), px(0.))),
            ),
            story(
                "横向与纵向",
                "内容比区域大时，两个方向都可以滚动。",
                "ui.scroll_area(\"map\")\n    .axis(ScrollAxis::Both)\n    .always()\n    .h(px(200.))\n    .child(plan)",
                frame().child(
                    ui.scroll_area("demo-scroll-both")
                        .axis(ScrollAxis::Both)
                        .always()
                        .label(t("排期"))
                        .h(px(200.))
                        .child(plan(colors)),
                ),
                keep,
            ),
        ]
    },
};
