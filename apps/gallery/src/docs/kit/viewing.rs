use super::*;
use crate::words::{PerLanguage, fill, t};
use gpui_kit::{FontWeight, Image, ImageFormat};
use quirekit_ui::{ButtonKind, IconName, PreviewImage};
use std::{rc::Rc, sync::Arc};

const PATCH: &str = "\
--- a/行程.md
+++ b/行程.md
@@ -1,6 +1,7 @@ 第一天
 # 苏州两日行程
 
-上午九点到达苏州站。
+上午八点半到达苏州站，先寄存行李。
+步行去平江路吃早饭。
 下午参观拙政园。
 晚上住在观前街附近。
 
@@ -18,4 +19,3 @@ 第二天
 上午去虎丘。
-中午在山塘街吃饭。
-如果下雨，改去博物馆。
+下雨时改去博物馆。
 傍晚返回。
";

/// One change in the middle of thirty lines.
fn long_patch() -> String {
    let hours = |from: usize, to: usize| {
        (from..=to)
            .map(|at| fill(t(" 第 {} 站，停留 {} 分钟。\n"), &[&at, &(10 + at % 4 * 5)]))
            .collect::<String>()
    };
    fill(
        t(
            "@@ -1,30 +1,31 @@ 全部站点\n{}-午饭在山塘街。\n+午饭改在平江路。\n+饭后休息半小时。\n{}",
        ),
        &[&hours(1, 14), &hours(16, 30)],
    )
}

pub(super) static DIFF: Sheet = Sheet {
    name: "DiffViewer",
    signature: "ui.diff_viewer(id, label, patch)",
    usage: "用于查看一次修改。只显示差异，不会应用它。接受或拒绝修改由宿主提供。",
    pointer: "点击 @@ 开头的行收起或展开一处修改。一处修改太长时先显示改动附近的行，点击首尾的提示展开其余的行。较宽的内容可以横向滚动。",
    keyboard: &[
        ("Tab", "依次聚焦显示方式、复制按钮和各处修改。"),
        ("Space / Enter", "收起或展开当前的修改。"),
    ],
    sizes: "行高 24，默认最高 480。只创建看得见的行。",
    parameters: &[
        ID,
        LABEL,
        (
            "patch",
            "Into<SharedString>",
            "必填",
            "统一差异格式的文本。内容不完整时按原文显示。",
        ),
        (".height", "f32", "480", "列表的最大高度。"),
        (
            ".lines",
            "usize",
            "120",
            "一处修改最先显示的行数，第一处改动总在其中。",
        ),
    ],
    stories: |_, l, _| {
        let ui = l.ui;
        vec![
            story(
                "一次修改",
                "绿色为增加，红色为删除，两列数字是修改前后的行号。",
                "ui.diff_viewer(\"change\", \"行程.md\", self.patch.clone())",
                ui.diff_viewer("demo-diff", t("行程.md"), t(PATCH))
                    .height(300.),
                keep,
            ),
            story(
                "较长的修改",
                "先显示改动附近的行，其余的行按需展开。",
                "ui.diff_viewer(\"long\", \"行程.md\", patch).lines(8)",
                ui.diff_viewer("diff-long", t("行程.md"), long_patch())
                    .lines(8)
                    .height(360.),
                keep,
            ),
            story(
                "不完整的内容",
                "行数与标题不符时不做猜测，直接显示原文。",
                "ui.diff_viewer(\"broken\", \"行程.md\", text)",
                ui.diff_viewer(
                    "diff-broken",
                    t("行程.md"),
                    t("@@ -1,3 +1,3 @@\n 上午去虎丘。\n-中午在山塘街吃饭。"),
                ),
                keep,
            ),
        ]
    },
};

thread_local! {
    static DRAWINGS: [Arc<Image>; 3] = [
        include_bytes!("../../../assets/pictures/canal.svg").as_slice(),
        include_bytes!("../../../assets/pictures/garden.svg"),
        include_bytes!("../../../assets/pictures/hills.svg"),
    ]
    .map(|bytes| Arc::new(Image::from_bytes(ImageFormat::Svg, bytes.to_vec())));
    static PICTURES: PerLanguage<Rc<[PreviewImage]>> = const { PerLanguage::new() };
    static READ: PerLanguage<Rc<[PreviewImage]>> = const { PerLanguage::new() };
}

fn pictures() -> Rc<[PreviewImage]> {
    [
        PreviewImage::new(picture(0), t("河道与石桥"))
            .description(t("平江路的清晨，桥下还没有船。")),
        PreviewImage::new(picture(1), t("圆窗里的竹子")).description(t("拙政园的一处圆窗。")),
        PreviewImage::new(picture(2), t("傍晚的远山")),
    ]
    .into()
}

fn unreadable() -> Rc<[PreviewImage]> {
    [
        PreviewImage::read(|_| Some(picture(0).bytes().into()), t("河道与石桥.svg")),
        PreviewImage::read(|_| None, t("已经移走的图片.png")),
    ]
    .into()
}

/// A sample picture: the canal, the garden or the hills.
pub fn picture(at: usize) -> Arc<Image> {
    DRAWINGS.with(|drawings| drawings[at].clone())
}

pub(super) static IMAGES: Sheet = Sheet {
    name: "ImagePreview",
    signature: "ui.image_preview(id, images, open, close)",
    usage: "点击正文中的图片后全屏查看。编辑图片的尺寸和裁切留在原处完成。",
    pointer: "滚动或双指捏合缩放，放大后拖动查看，双击在适应窗口和放大之间切换。点击空白处关闭。",
    keyboard: &[
        ("← / →", "上一张或下一张。"),
        ("+ / −", "放大或缩小。"),
        ("0 / 1", "适应窗口，或显示原始大小。"),
        ("R", "向右旋转 90 度。"),
        ("Home / End", "焦点在缩略图上时，到第一张或最后一张。"),
        ("Esc", "关闭，焦点回到打开它的按钮。"),
    ],
    sizes: "铺满窗口。按钮 28，触控 44，缩略图 64 × 48。",
    parameters: &[
        ID,
        (
            "images",
            "Into<Rc<[PreviewImage]>>",
            "必填",
            "图片、名称，以及可选的说明、缩略图和底色。用 PreviewImage::read 时，图片进入视野才读取字节。",
        ),
        (
            "open",
            "Option<usize>",
            "必填",
            "从哪一张开始，None 表示关闭。",
        ),
        ("close", "Fn", "必填", "由宿主将 open 设为 None。"),
        (".turn_left", "标记", "关闭", "增加向左旋转。"),
        (
            ".download",
            "Fn(usize)",
            "无",
            "增加下载，由宿主保存第几张图片的原文件。",
        ),
        (
            ".tools",
            "Fn(Controls, usize)",
            "无",
            "排在最后的其他操作。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let open = kit.index("images.open", 0);
        let states = kit.index("images.states", 0);
        let pictures = PICTURES.with(|it| it.get(pictures));
        let link = |at: usize, label: &'static str| {
            ui.button(("demo-image", at), label, ButtonKind::Neutral)
                .icon(IconName::Image)
                .on_click(press(cx, move |g, _, _| {
                    g.samples.kit.put("images.open", (at + 1) as f32);
                }))
        };
        vec![
            story(
                "查看图片",
                "从任意一张开始。只有一张图片时不显示切换按钮和缩略图。只解码当前图片和看得见的缩略图，关闭后全部释放。",
                "ui.image_preview(\"preview\", self.images.clone(), self.open,\n    close) // close 将 self.open 设为 None",
                row(12.)
                    .child(link(0, t("河道与石桥")))
                    .child(link(1, t("圆窗里的竹子")))
                    .child(link(2, t("傍晚的远山")))
                    .child(ui.image_preview(
                        "demo-preview",
                        pictures,
                        open.checked_sub(1),
                        act(cx, |g, _, _| g.samples.kit.put("images.open", 0.)),
                    )),
                |g, _, _| g.samples.kit.clear("images.open"),
            ),
            story(
                "下载和加载失败",
                "编辑器里的用法：可以向左旋转和下载。第二张图片读不出来，可以重新加载。",
                "let images = pictures.map(|it| PreviewImage::read(move |cx| it.bytes(cx), name));\nui.image_preview(\"pictures\", images, self.open, close)\n    .turn_left()\n    .download(|at, window, cx| …)",
                row(12.)
                    .child(
                        ui.button("demo-states", t("查看两张图片"), ButtonKind::Neutral)
                            .icon(IconName::Image)
                            .on_click(press(cx, |g, _, _| g.samples.kit.put("images.states", 1.))),
                    )
                    .child(
                        ui.image_preview(
                            "demo-states-preview",
                            READ.with(|it| it.get(unreadable)),
                            states.checked_sub(1),
                            act(cx, |g, _, _| g.samples.kit.put("images.states", 0.)),
                        )
                        .turn_left()
                        .download(|_, _, _| {}),
                    ),
                |g, _, _| g.samples.kit.clear("images.states"),
            ),
        ]
    },
};

pub(super) static FLOATING: Sheet = Sheet {
    name: "FloatingPanel",
    signature: "ui.floating_panel(id, title, close)",
    usage: "用于需要边看内容边操作的工具，例如查找替换。必须先完成的任务使用对话框。",
    pointer: "拖动标题移动面板，它始终留在所在区域内。面板下方的内容仍可操作。",
    keyboard: &[
        ("Tab", "在面板内的控件之间移动，也可以离开面板。"),
        ("Esc", "焦点在面板内时关闭。"),
    ],
    sizes: "默认宽 340，与区域边缘保持 12。超出区域高度时内容滚动。",
    parameters: &[
        ID,
        (
            "title",
            "Into<SharedString>",
            "必填",
            "标题，也是辅助功能读取的名称。",
        ),
        ("close", "Fn", "必填", "点击关闭或按 Esc 时由宿主隐藏面板。"),
        (".width", "f32", "340", "宽度。区域较窄时自动缩小。"),
        (".child", "IntoElement", "无", "面板内容。"),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let open = kit.is("float.open", true);
        let page = column(8.)
            .p(px(24.))
            .child(
                div()
                    .text_size(px(20.))
                    .line_height(px(30.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t("平江路的清晨")),
            )
            .child(text(
                ui,
                t("清晨的河道很安静，适合慢慢走。石桥边的早点铺刚刚开门。"),
            ))
            .child(
                div().pt(px(8.)).child(
                    ui.button("demo-float-open", t("查找"), ButtonKind::Neutral)
                        .icon(IconName::Search)
                        .disabled(open)
                        .on_click(press(cx, |g, _, _| g.samples.kit.put("float.open", 1.))),
                ),
            );
        vec![story(
            "查找",
            "拖动标题，把面板移到不挡内容的位置。",
            "div().relative().child(page).when(self.finding, |s| {\n    s.child(ui.floating_panel(\"find\", \"查找\", close).child(form))\n})",
            div()
                .relative()
                .w_full()
                .h(px(320.))
                .overflow_hidden()
                .rounded(px(8.))
                .border_1()
                .border_color(ui.colors().line)
                .child(page)
                .when(open, |s| {
                    s.child(
                        ui.floating_panel(
                            "demo-float",
                            t("查找"),
                            act(cx, |g, _, _| g.samples.kit.put("float.open", 0.)),
                        )
                        .width(260.)
                        .child(
                            column(12.)
                                .child(ui.input("float-query", t("查找内容"), &kit.archived))
                                .child(text(ui, t("在上方输入要查找的文字。"))),
                        ),
                    )
                }),
            |g, _, _| g.samples.kit.clear("float."),
        )]
    },
};
