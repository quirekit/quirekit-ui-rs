use super::state::{flag, number};
use super::*;
use crate::words::t;
use quirekit_ui::{Alert, ButtonKind, ControlSize, Fill, IconName, Toast, Tone};

pub(super) const ENTRIES: &[Entry] = &[
    page(&ALERT, "提示", "留在页面中的消息，直到问题解决。"),
    page(&TOAST, "轻提示", "告知一次操作的结果，随后自动消失。"),
    page(&PROGRESS, "进度", "用进度条或圆环显示任务完成了多少。"),
    page(&SKELETON, "骨架屏", "在内容到达前显示它的大致形状。"),
    page(&EMPTY, "空状态与结果", "没有内容或任务结束时，说明下一步。"),
];

static ALERT: Sheet = Sheet {
    name: "Alert",
    signature: "ui.alert(id, title)",
    usage: "用于需要留在页面上的状态。操作成功这类短消息使用轻提示。",
    pointer: "提示本身不响应点击，按钮和关闭图标显示手形。",
    keyboard: PRESS,
    sizes: "图标 16，内边距 10 × 12，圆角 8。",
    parameters: &[
        ID,
        (
            "title",
            "Into<SharedString>",
            "必填",
            "一句话说明发生了什么。",
        ),
        (
            ".description",
            "Into<SharedString>",
            "无",
            "原因或解决办法。",
        ),
        TONE,
        (
            ".fill",
            "Fill",
            "Soft",
            "Outline 显示为浮起的白色面板，Solid 用于最紧急的消息。",
        ),
        (".action", "IntoElement", "无", "添加解决问题的按钮。"),
        (
            ".on_close",
            "Fn",
            "未绑定",
            "显示关闭按钮，由宿主隐藏提示。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let closed = g.samples.kit.is("alert.closed", false);
        let online = g.samples.kit.is("alert.online", false);
        let all: [(&str, &str, Tone); 4] = [
            ("alert-info", t("新版本已准备好"), Tone::Info),
            ("alert-ok", t("文档已通过审阅"), Tone::Success),
            ("alert-warn", t("存储空间即将用完"), Tone::Warning),
            ("alert-bad", t("两处引用找不到来源"), Tone::Danger),
        ];
        let look = |fill| -> Vec<Alert> {
            all.iter()
                .map(|&(id, title, tone)| ui.alert(id, title).tone(tone).fill(fill))
                .collect()
        };
        vec![
            story(
                "说明、操作与关闭",
                "关闭后由宿主记住状态，重置后再次显示。",
                "ui.alert(\"offline\", \"暂时无法连接\")\n    .description(\"修改已保存在本机，联网后自动同步。\")\n    .tone(Tone::Warning).action(retry)\n    .on_close(hide)",
                div().w_full().min_h(px(100.)).when(!closed, |s| {
                    s.child(
                        match online {
                            true => ui
                                .alert("demo-alert", t("已恢复连接"))
                                .description(t("本机的修改已经同步。"))
                                .tone(Tone::Success),
                            false => ui
                                .alert("demo-alert", t("暂时无法连接"))
                                .description(t("修改已保存在本机，联网后自动同步。"))
                                .tone(Tone::Warning)
                                .action(
                                    ui.button("alert-retry", t("重新连接"), ButtonKind::Neutral)
                                        .on_click(press(cx, |g, _, _| {
                                            g.samples.kit.put("alert.online", 1.);
                                        })),
                                ),
                        }
                        .on_close(act(cx, |g, _, _| g.samples.kit.put("alert.closed", 1.))),
                    )
                }),
                |g, _, _| g.samples.kit.clear("alert."),
            ),
            story(
                "四种状态",
                "图标和颜色同时表示状态，黑白显示时也能分辨。",
                "ui.alert(\"saved\", \"文档已通过审阅\").tone(Tone::Success)",
                column(8.).children(look(Fill::Soft)),
                keep,
            ),
            story(
                "描边与实底",
                "浮起的面板适合放在内容之上，实底只留给必须立即处理的消息。",
                "ui.alert(\"failed\", title).tone(Tone::Danger).fill(Fill::Solid)",
                column(10.)
                    .child(
                        ui.alert("alert-raised", t("新版本已准备好"))
                            .description(t("重启应用后生效。"))
                            .fill(Fill::Outline),
                    )
                    .child(
                        ui.alert("alert-solid", t("保存失败，请先导出副本"))
                            .tone(Tone::Danger)
                            .fill(Fill::Solid),
                    ),
                keep,
            ),
        ]
    },
};

static TOAST: Sheet = Sheet {
    name: "Toast",
    signature: "Toast::new(title).show(window, cx)",
    usage: "用于不需要处理的结果。需要用户决定时使用对话框。",
    pointer: "指针停在提示上时不会消失。点击右上角关闭。",
    keyboard: &[("Tab", "提示不抢走焦点，当前输入不受影响。")],
    sizes: "图标 18，字号 13。多条提示依次堆叠。",
    parameters: &[
        ("title", "Into<SharedString>", "必填", "操作的结果。"),
        (".description", "Into<SharedString>", "无", "补充说明。"),
        TONE,
        (".pinned", "—", "自动消失", "一直显示到用户关闭。"),
    ],
    stories: |_, l, _| {
        let ui = l.ui;
        let show = |id: &'static str, label: &'static str, build: fn() -> Toast| {
            ui.button(id, label, ButtonKind::Neutral)
                .on_click(move |_, window, cx| build().show(window, cx))
        };
        vec![
            story(
                "操作结果",
                "点击按钮显示提示，数秒后自动消失。",
                "Toast::new(\"已保存\").tone(Tone::Success).show(window, cx);",
                row(10.)
                    .child(show("demo-toast", t("保存"), || {
                        Toast::new(t("已保存")).tone(Tone::Success)
                    }))
                    .child(show("toast-copy", t("复制链接"), || {
                        Toast::new(t("链接已复制"))
                    }))
                    .child(show("toast-fail", t("导出失败"), || {
                        Toast::new(t("导出失败"))
                            .description(t("磁盘空间不足，请清理后重试。"))
                            .tone(Tone::Danger)
                    })),
                keep,
            ),
            story(
                "等待关闭",
                "固定的提示会一直保留，适合需要稍后查看的内容。",
                "Toast::new(\"导出完成\").description(path).pinned()\n    .show(window, cx);",
                show("toast-pinned", t("导出文档"), || {
                    Toast::new(t("导出完成"))
                        .description(t("已存到“下载”文件夹。"))
                        .tone(Tone::Success)
                        .pinned()
                }),
                keep,
            ),
        ]
    },
};

static PROGRESS: Sheet = Sheet {
    name: "Progress",
    signature: "ui.progress(id, label, value)",
    usage: "用于上传和导出。无法得知进度时传入 None，很短的等待使用加载图标。",
    pointer: "进度不响应点击，指针保持不变。",
    keyboard: STILL,
    sizes: "进度条高 6，小尺寸 4，大尺寸 10。圆环直径 32、56 或 88。",
    parameters: &[
        ID,
        LABEL,
        (
            "value",
            "Into<Option<f32>>",
            "必填",
            "0 到 1。None 表示进度未知，图形持续移动。",
        ),
        TONE,
        (
            ".caption",
            "Into<SharedString>",
            "无",
            "在上方显示名称和右侧说明。",
        ),
        (".show_value", "—", "不显示", "显示百分比。"),
        (".circle", "—", "线形", "改为圆环。"),
        SIZED,
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let value = g.samples.kit.number("progress.value", 64.);
        vec![
            story(
                "上传进度",
                "拖动下方滑块改变进度，进度条平滑跟随。",
                "ui.progress(\"upload\", \"苏州两日行程.docx\", self.progress)\n    .caption(\"3.2 MB\").show_value()",
                column(18.)
                    .max_w(WIDE)
                    .child(
                        ui.progress("demo-progress", t("苏州两日行程.docx"), value / 100.)
                            .caption("3.2 MB")
                            .show_value(),
                    )
                    .child(ui.slider(
                        "progress-value",
                        t("上传进度"),
                        value,
                        0.0..=100.,
                        number(cx, "progress.value"),
                    )),
                |g, _, _| g.samples.kit.clear("progress.value"),
            ),
            story(
                "圆环",
                "圆环适合空间有限的位置。三种尺寸都能显示百分比。",
                "ui.progress(\"quota\", \"空间用量\", 0.72)\n    .circle().show_value()",
                row(28.)
                    .child(
                        ui.sized(ControlSize::Sm)
                            .progress("ring-small", t("同步"), value / 100.)
                            .circle()
                            .show_value(),
                    )
                    .child(
                        ui.progress("ring", t("空间用量"), value / 100.)
                            .circle()
                            .show_value(),
                    )
                    .child(
                        ui.sized(ControlSize::Lg)
                            .progress("ring-large", t("完成率"), 1.)
                            .tone(Tone::Success)
                            .circle()
                            .show_value(),
                    ),
                |g, _, _| g.samples.kit.clear("progress.value"),
            ),
            story(
                "进度未知",
                "系统要求减少动态效果时，图形保持静止。",
                "ui.progress(\"check\", \"正在检查文档\", None)",
                column(18.)
                    .max_w(WIDE)
                    .items_center()
                    .child(ui.progress("unknown-line", t("正在检查文档"), None))
                    .child(
                        ui.sized(ControlSize::Sm)
                            .progress("unknown-ring", t("正在检查文档"), None)
                            .circle(),
                    ),
                keep,
            ),
        ]
    },
};

static SKELETON: Sheet = Sheet {
    name: "Skeleton",
    signature: "ui.skeleton()",
    usage: "用于首次加载的列表和卡片。形状应与真实内容接近，避免加载后跳动。",
    pointer: "占位图形不响应点击，指针保持不变。",
    keyboard: STILL,
    sizes: "默认高 14，占满可用宽度，圆角 4。",
    parameters: &[
        (".width", "f32", "占满", "占位宽度。"),
        (".height", "f32", "14", "占位高度，圆形时也是直径。"),
        (".circle", "—", "矩形", "改为圆形，用于头像。"),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let loading = g.samples.kit.is("skeleton.loading", true);
        let person = div().flex().items_center().gap(px(12.)).h(px(44.));
        vec![
            story(
                "替换真实内容",
                "关闭开关查看加载后的内容，两种状态高度相同。",
                "if self.loading {\n    ui.skeleton().height(36.).circle()\n} else {\n    ui.avatar(\"林知夏\").side(36.)\n}",
                column(14.)
                    .max_w(px(280.))
                    .child(if loading {
                        person.child(ui.skeleton().height(36.).circle()).child(
                            column(8.)
                                .child(ui.skeleton().width(96.))
                                .child(ui.skeleton().height(12.)),
                        )
                    } else {
                        person.child(ui.avatar(t("林知夏")).side(36.)).child(
                            column(0.)
                                .child(t("林知夏"))
                                .child(text(ui, t("刚刚编辑了“苏州两日行程”"))),
                        )
                    })
                    .child(ui.switch(
                        "skeleton-loading",
                        t("正在加载"),
                        loading,
                        flag(cx, "skeleton.loading"),
                    )),
                |g, _, _| g.samples.kit.clear("skeleton."),
            ),
            story(
                "段落",
                "最后一行较短，更接近真实段落。",
                "ui.skeleton()\nui.skeleton().width(180.)",
                column(10.)
                    .max_w(WIDE)
                    .child(ui.skeleton().height(20.).width(160.))
                    .child(ui.skeleton())
                    .child(ui.skeleton())
                    .child(ui.skeleton().width(180.)),
                keep,
            ),
        ]
    },
};

static EMPTY: Sheet = Sheet {
    name: "Empty",
    signature: "ui.empty(title)",
    usage: "说明为什么没有内容，并给出一个主要操作。用 .tone 显示任务结果。",
    pointer: "图形不响应点击，按钮显示手形。",
    keyboard: PRESS,
    sizes: "图标底座 48，大尺寸 64。说明文字最宽 360。",
    parameters: &[
        ("title", "Into<SharedString>", "必填", "当前状态。"),
        (".description", "Into<SharedString>", "无", "原因或下一步。"),
        (
            ".icon",
            "IconName",
            "File",
            "说明内容类型。设置 tone 后默认使用状态图标。",
        ),
        TONE,
        (".action", "IntoElement", "无", "添加按钮，最多两个。"),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let made = g.samples.kit.names("empty.made", &[]);
        let read = g.samples.kit.is("empty.read", false);
        let add = cx.weak_entity();
        vec![
            story(
                "还没有内容",
                "只给出一个主要操作，次要操作用较轻的按钮。",
                "ui.empty(\"还没有文档\").description(\"新建一篇，或导入已有文件。\")\n    .icon(IconName::Folder).action(create).action(import)",
                match made.first() {
                    Some(name) => ui
                        .card("empty-made")
                        .w_full()
                        .max_w(WIDE)
                        .title(name.clone())
                        .description(t("重置后回到还没有文档的样子。"))
                        .into_any_element(),
                    None => ui
                        .empty(t("还没有文档"))
                        .description(t("新建一篇，或导入已有文件。"))
                        .icon(IconName::Folder)
                        .action(
                            ui.button("empty-new", t("新建文档"), ButtonKind::Primary)
                                .on_click(press(cx, |g, _, _| {
                                    let name = t("未命名文档").into();
                                    g.samples.kit.put_names("empty.made", &[name]);
                                })),
                        )
                        .when(TAKES_FILES, |s| {
                            s.action(
                                ui.button("empty-import", t("导入文件"), ButtonKind::Neutral)
                                    .on_click(move |_, window, cx| {
                                        let add = add.clone();
                                        let rule = quirekit_ui::FileRule::default();
                                        quirekit_ui::pick_files(
                                            t("导入"),
                                            &rule,
                                            window,
                                            cx,
                                            move |picked, _, cx| {
                                                let file = picked.into_iter().flatten().next();
                                                let Some(name) =
                                                    file.as_ref().and_then(|it| it.file_name())
                                                else {
                                                    return;
                                                };
                                                let name =
                                                    name.to_string_lossy().into_owned().into();
                                                let _ = add.update(cx, |g, cx| {
                                                    g.samples.kit.put_names("empty.made", &[name]);
                                                    cx.notify();
                                                });
                                            },
                                        );
                                    }),
                            )
                        })
                        .into_any_element(),
                },
                |g, _, _| g.samples.kit.clear("empty.made"),
            ),
            story(
                "任务结果",
                "大尺寸用于整页结果。失败时写明怎么解决。",
                "ui.sized(ControlSize::Lg).empty(\"发布成功\")\n    .tone(Tone::Success).action(view)",
                match read {
                    true => ui
                        .card("empty-read")
                        .w_full()
                        .max_w(WIDE)
                        .title(t("苏州两日行程"))
                        .child(text(ui, t("清晨沿平江路步行，下午去苏州博物馆。")))
                        .into_any_element(),
                    false => ui
                        .sized(ControlSize::Lg)
                        .empty(t("发布成功"))
                        .description(t("有链接的人现在可以阅读这篇文档。"))
                        .tone(Tone::Success)
                        .action(
                            ui.button("empty-view", t("查看文档"), ButtonKind::Primary)
                                .on_click(press(cx, |g, _, _| g.samples.kit.put("empty.read", 1.))),
                        )
                        .into_any_element(),
                },
                |g, _, _| g.samples.kit.clear("empty.read"),
            ),
        ]
    },
};
