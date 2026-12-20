use super::state::{NAME, TAGS, TITLE, flag, number, toggle};
use super::*;
use crate::words::{fill, t};
use quirekit_ui::{Choice, DropZone, EditableVariant, FileRule, IconName, Tone};

pub(super) const ENTRIES: &[Entry] = &[
    page(&SLIDER, "滑块", "在范围内拖动选择一个数值或一段区间。"),
    page(&RATING, "评分", "用几个图形表示分数，支持半分。"),
    page(&NUMBER, "数字输入框", "输入数字，或用按钮逐步增减。"),
    page(&PIN, "验证码输入框", "逐格输入短验证码。"),
    page(&TAGS_INPUT, "标签输入框", "在一个输入框中添加多个关键词。"),
    page(&EDITABLE, "就地编辑", "在原处修改一小段文字，不打开表单。"),
    page(&DROP, "文件上传", "拖入文件，或点击后选择文件。"),
    page(&TOGGLES, "切换按钮组", "一组可以同时打开的选项。"),
];

static SLIDER: Sheet = Sheet {
    name: "Slider",
    signature: "ui.slider(id, label, value, range, change)\nui.range_slider(id, label, (start, end), range, change)",
    usage: "用于不要求精确的数值，例如透明度。需要精确输入时搭配数字输入框。",
    pointer: "拖动圆钮，或点击轨道任意位置。区间滑块移动离指针最近的圆钮。",
    keyboard: &[
        ("Tab", "依次聚焦每个圆钮。"),
        ("← / →", "按步长改变数值，上下键相同。"),
        ("Page Up / Down", "每次改变范围的十分之一。"),
        ("Home / End", "跳到最小值或最大值。"),
    ],
    sizes: "轨道高 4，圆钮 16，大尺寸为 6 和 20，触控圆钮 24。",
    parameters: &[
        ID,
        LABEL,
        ("range", "RangeInclusive<f32>", "必填", "最小值和最大值。"),
        (
            "change",
            "&f32",
            "必填",
            "接收按步长取整后的新值。区间滑块接收起点和终点。",
        ),
        (".step", "f32", "1", "最小变化量。"),
        (".show_value", "—", "不显示", "在末端显示当前值。"),
        (".unit", "Into<SharedString>", "无", "跟在数值后的单位。"),
        (".ticks", "usize", "0", "在轨道下方显示等距刻度。"),
        (".vertical", "—", "横向", "改为纵向，高度由父容器决定。"),
        TONE,
        DISABLED,
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let opacity = kit.number("slider.opacity", 60.);
        let range = (kit.number("slider.from", 9.), kit.number("slider.to", 18.));
        let volume = kit.number("slider.volume", 40.);
        vec![
            story(
                "透明度",
                "拖动圆钮或点击轨道。聚焦后可用方向键微调。",
                "ui.slider(\"opacity\", \"透明度\", self.opacity, 0.0..=100.0,\n    cx.listener(|this, value, _, cx| {\n        this.opacity = *value;\n        cx.notify();\n    }),\n).show_value().unit(\"%\")",
                div().w_full().max_w(WIDE).child(
                    ui.slider(
                        "demo-slider",
                        t("透明度"),
                        opacity,
                        0.0..=100.,
                        number(cx, "slider.opacity"),
                    )
                    .show_value()
                    .unit("%"),
                ),
                |g, _, _| g.samples.kit.clear("slider.opacity"),
            ),
            story(
                "时间区间",
                "两个圆钮不会互相越过，刻度每三小时一个。",
                "ui.range_slider(\"hours\", \"工作时间\", self.hours, 0.0..=24.0, change)\n    .ticks(9).show_value().unit(\" 时\")",
                div().w_full().max_w(WIDE).child(
                    ui.range_slider(
                        "slider-range",
                        t("工作时间"),
                        range,
                        0.0..=24.,
                        cx.listener(|g, &(from, to): &(f32, f32), _, cx| {
                            g.samples.kit.put("slider.from", from);
                            g.samples.kit.put("slider.to", to);
                            cx.notify();
                        }),
                    )
                    .ticks(9)
                    .show_value()
                    .unit(t(" 时")),
                ),
                |g, _, _| {
                    g.samples.kit.clear("slider.from");
                    g.samples.kit.clear("slider.to");
                },
            ),
            story(
                "负数与小数",
                "数值按范围内最长的文字预留宽度，拖动时轨道长度不变。",
                "ui.slider(\"shift\", \"位置偏移\", self.shift, -12.0..=12.0, change)\n    .step(0.5).show_value().unit(\" 磅\")",
                div().w_full().max_w(WIDE).child(
                    ui.slider(
                        "slider-shift",
                        t("位置偏移"),
                        kit.number("slider.shift", 1.5),
                        -12.0..=12.,
                        number(cx, "slider.shift"),
                    )
                    .step(0.5)
                    .show_value()
                    .unit(t(" 磅")),
                ),
                |g, _, _| g.samples.kit.clear("slider.shift"),
            ),
            story(
                "纵向与禁用",
                "纵向滑块适合音量，最小值在下方。",
                "ui.slider(\"volume\", \"音量\", self.volume, 0.0..=100.0, change).vertical()",
                div()
                    .flex()
                    .items_end()
                    .gap(px(36.))
                    .h(px(120.))
                    .child(
                        ui.slider(
                            "slider-volume",
                            t("音量"),
                            volume,
                            0.0..=100.,
                            number(cx, "slider.volume"),
                        )
                        .vertical()
                        .tone(Tone::Success),
                    )
                    .child(
                        div().w(px(180.)).child(
                            ui.slider("slider-off", t("未开放"), 30., 0.0..=100., |_, _, _| {})
                                .disabled(true),
                        ),
                    ),
                |g, _, _| g.samples.kit.clear("slider.volume"),
            ),
        ]
    },
};

static RATING: Sheet = Sheet {
    name: "Rating",
    signature: "ui.rating(id, label, value).on_change(change)",
    usage: "用于评价和优先级。只展示分数时不要绑定回调。",
    pointer: "悬停时预览分数，点击确认。再次点击当前分数会清零。",
    keyboard: &[
        ("Tab", "整组只有一个停靠点。"),
        ("← / →", "减少或增加一级。"),
        ("Home / End", "清零或选择最高分。"),
    ],
    sizes: "图形 18，小尺寸 14，大尺寸 24。触控时每格 44。",
    parameters: &[
        ID,
        LABEL,
        ("value", "f32", "必填", "当前分数。只读时可以是任意小数。"),
        (".on_change", "&f32", "只读", "绑定后可以修改分数。"),
        (".count", "usize", "5", "最高分，也就是图形的数量。"),
        (".halves", "—", "整分", "允许半分。"),
        (".icon", "IconName", "Star", "更换图形，例如爱心。"),
        TONE,
        DISABLED,
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let score = g.samples.kit.number("rating.score", 3.5);
        let like = g.samples.kit.number("rating.like", 2.);
        vec![
            story(
                "半分评分",
                "点击图形的左半边为半分，右半边为整分。",
                "ui.rating(\"score\", \"行程评分\", self.score).halves()\n    .on_change(cx.listener(|this, value, _, cx| {\n        this.score = *value;\n        cx.notify();\n    }))",
                column(6.)
                    .items_center()
                    .child(
                        ui.rating("demo-rating", t("行程评分"), score)
                            .halves()
                            .on_change(number(cx, "rating.score")),
                    )
                    .child(text(ui, fill(t("{} 分"), &[&score]))),
                |g, _, _| g.samples.kit.clear("rating.score"),
            ),
            story(
                "其他图形与只读",
                "只读分数按小数精确填充，例如 4.3 分。",
                "ui.rating(\"like\", \"喜欢程度\", self.like)\n    .icon(IconName::Heart).tone(Tone::Danger).count(3)",
                row(28.)
                    .child(
                        ui.rating("rating-like", t("喜欢程度"), like)
                            .icon(IconName::Heart)
                            .tone(Tone::Danger)
                            .count(3)
                            .on_change(number(cx, "rating.like")),
                    )
                    .child(ui.rating("rating-read", t("平均分"), 4.3)),
                |g, _, _| g.samples.kit.clear("rating.like"),
            ),
        ]
    },
};

static NUMBER: Sheet = Sheet {
    name: "NumberInput",
    signature: "ui.number_input(label, &state)",
    usage: "用于份数、价格和尺寸。不需要精确值时滑块更快。",
    pointer: "加减按钮显示手形，按住时持续变化。数字区可以选中文字。",
    keyboard: &[
        ("↑ / ↓", "按步长增减。"),
        ("Tab", "离开输入框，保留当前内容。"),
    ],
    sizes: "与输入框同高，桌面 28，触控 44。",
    parameters: &[
        LABEL,
        (
            "state",
            "&Entity<InputState>",
            "必填",
            "保存文本、步长和上下限。",
        ),
        (
            ".prefix",
            "Into<SharedString>",
            "无",
            "数字前的符号，例如货币。",
        ),
        (".suffix", "Into<SharedString>", "无", "数字后的单位。"),
        (".plain", "—", "有按钮", "隐藏加减按钮，方向键仍可用。"),
        DISABLED,
    ],
    stories: |g, l, _| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        vec![
            story(
                "份数",
                "点击加减按钮，或聚焦后按上下方向键。",
                "ui.number_input(\"打印份数\", &self.copies).suffix(\"份\")",
                div()
                    .id("demo-number")
                    .w(px(180.))
                    .child(ui.number_input(t("打印份数"), &kit.copies).suffix(t("份"))),
                |g, window, cx| {
                    let copies = g.samples.kit.copies.clone();
                    copies.update(cx, |input, cx| input.set_value("2", window, cx));
                },
            ),
            story(
                "货币、无按钮与禁用",
                "前缀和后缀不属于输入内容，复制时不会带上。",
                "ui.number_input(\"单价\", &self.price).prefix(\"¥\").plain()",
                column(10.)
                    .max_w(px(180.))
                    .child(ui.number_input(t("单价"), &kit.price).prefix("¥").plain())
                    .child(
                        ui.number_input(t("缩放比例"), &kit.ratio)
                            .suffix(t("倍"))
                            .disabled(true),
                    ),
                |g, window, cx| {
                    let price = g.samples.kit.price.clone();
                    price.update(cx, |input, cx| input.set_value("128", window, cx));
                },
            ),
        ]
    },
};

static PIN: Sheet = Sheet {
    name: "PinInput",
    signature: "ui.pin_input(&state)",
    usage: "用于短信验证码和访问密码。长度超过八位时使用普通输入框。",
    pointer: "点击任意一格开始输入。",
    keyboard: &[
        ("0 – 9", "填入当前格并移到下一格。"),
        ("Backspace", "清除当前格并回到上一格。"),
        ("⌘V", "粘贴整段验证码。"),
    ],
    sizes: "每格比同尺寸控件高 8，默认 36。触控为 44。",
    parameters: &[
        (
            "state",
            "&Entity<OtpState>",
            "必填",
            "保存长度、内容和是否遮盖。",
        ),
        (".groups", "usize", "1", "分成几组显示，方便核对。"),
        DISABLED,
    ],
    stories: |g, l, _| {
        let ui = l.ui;
        vec![
            story(
                "六位验证码",
                "分成两组，每组三位，方便与短信核对。",
                "let code = cx.new(|cx| OtpState::new(6, window, cx));\nui.pin_input(&code).groups(2)",
                ui.pin_input(&g.samples.kit.pin).groups(2),
                |g, window, cx| {
                    let pin = g.samples.kit.pin.clone();
                    pin.update(cx, |pin, cx| pin.set_value("", window, cx));
                },
            ),
            story(
                "隐藏内容",
                "访问密码用圆点代替数字。",
                "let code = cx.new(|cx| OtpState::new(4, window, cx).masked(true));\nui.pin_input(&code)",
                ui.pin_input(&g.samples.kit.secret),
                |g, window, cx| {
                    let pin = g.samples.kit.secret.clone();
                    pin.update(cx, |pin, cx| pin.set_value("", window, cx));
                },
            ),
        ]
    },
};

static TAGS_INPUT: Sheet = Sheet {
    name: "TagsInput",
    signature: "ui.tags_input(id, label, tags, &state, remove)",
    usage: "用于关键词和收件人。选项固定时使用可多选的组合框。",
    pointer: "点击空白处聚焦输入框，点击叉号移除一项。",
    keyboard: &[
        ("Enter", "把输入的文字添加为标签，由宿主决定是否接受。"),
        ("Backspace", "输入框为空时移除最后一项。"),
    ],
    sizes: "单行时与输入框接近，标签过多时换行并增高。",
    parameters: &[
        ID,
        LABEL,
        ("tags", "IntoIterator", "必填", "当前标签，由宿主保存。"),
        (
            "state",
            "&Entity<InputState>",
            "必填",
            "正在输入的文字。宿主监听回车事件。",
        ),
        ("remove", "&usize", "必填", "接收要移除的位置。"),
        (".invalid", "bool", "false", "用红色边框提示内容有误。"),
        DISABLED,
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        vec![
            story(
                "文档关键词",
                "输入文字后按回车添加。重复的词不会再次添加。",
                "ui.tags_input(\"words\", \"关键词\", self.tags.clone(), &self.word,\n    cx.listener(|this, at, _, cx| {\n        this.tags.remove(*at);\n        cx.notify();\n    }),\n)",
                div().w_full().max_w(WIDE).child(ui.tags_input(
                    "demo-tags",
                    t("关键词"),
                    kit.tags.iter().cloned(),
                    &kit.tag,
                    cx.listener(|g, &at: &usize, _, cx| {
                        if at < g.samples.kit.tags.len() {
                            g.samples.kit.tags.remove(at);
                        }
                        cx.notify();
                    }),
                )),
                |g, window, cx| {
                    g.samples.kit.tags = TAGS.map(|tag| t(tag).into()).into();
                    let tag = g.samples.kit.tag.clone();
                    tag.update(cx, |tag, cx| tag.set_value("", window, cx));
                },
            ),
            story(
                "禁用",
                "禁用时仍能阅读已有标签，不显示移除按钮。",
                "ui.tags_input(id, label, tags, &state, remove).disabled(true)",
                div().w_full().max_w(WIDE).child(
                    ui.tags_input(
                        "tags-off",
                        t("已归档关键词"),
                        [t("归档"), "2025"],
                        &kit.archived,
                        |_, _, _| {},
                    )
                    .disabled(true),
                ),
                keep,
            ),
        ]
    },
};

static EDITABLE: Sheet = Sheet {
    name: "Editable",
    signature: "ui.editable(id, label, &state, editing, change)",
    usage: "用于标题和表格中的短文字。一次修改多项时使用表单。",
    pointer: "默认是普通文字，可以选中复制，点击右侧的铅笔图标编辑。整块形式悬停时出现浅底色，点击任意位置编辑。点击别处保存。",
    keyboard: &[
        ("Tab", "聚焦铅笔图标，或整块文字。"),
        ("Enter / Space", "开始编辑并选中全部文字。"),
        ("Enter", "编辑时保存。"),
        ("Esc", "还原为编辑前的文字。"),
    ],
    sizes: "与输入框同高，切换时文字位置不变。图标按钮 24，触控 44。",
    parameters: &[
        ID,
        LABEL,
        (
            "state",
            "&Entity<InputState>",
            "必填",
            "保存文字，创建一次后持续使用。",
        ),
        ("editing", "bool", "必填", "是否正在编辑，由宿主保存。"),
        (
            "change",
            "&bool",
            "必填",
            "请求开始或结束编辑。结束时 state 已是最终文字。",
        ),
        (
            ".variant",
            "EditableVariant",
            "Plain",
            "Plain 点图标编辑，Block 点整块编辑。",
        ),
        (
            ".placeholder",
            "Into<SharedString>",
            "未填写",
            "内容为空时显示的文字。",
        ),
        DISABLED,
        (".read_only", "bool", "false", "只显示文字，不显示图标。"),
    ],
    stories: |g, l, cx| {
        let kit = &g.samples.kit;
        let block = kit.is("editable.block", false);
        let reset = |g: &mut super::Guide, window: &mut Window, cx: &mut Context<super::Guide>| {
            g.samples.kit.clear("editable.");
            for (name, text) in [
                (g.samples.kit.name.clone(), t(NAME)),
                (g.samples.kit.title.clone(), t(TITLE)),
            ] {
                name.update(cx, |name, cx| name.set_value(text, window, cx));
            }
        };
        let editing = g.samples.kit.is("editable.open", false);
        vec![
            story(
                "普通文字",
                "点击铅笔图标修改，按回车或点击别处保存。",
                "ui.editable(\"title\", \"标题\", &self.title, self.editing,\n    cx.listener(|this, editing, _, cx| {\n        this.editing = *editing;\n        cx.notify();\n    }),\n)",
                div().w(px(220.)).child(l.ui.editable(
                    "demo-editable",
                    t("标题"),
                    &g.samples.kit.name,
                    editing,
                    flag(cx, "editable.open"),
                )),
                reset,
            ),
            story(
                "整块点击",
                "适合文档标题，点击文字的任意位置开始编辑。",
                "ui.editable(\"title\", \"标题\", &self.title, self.editing, change)\n    .variant(EditableVariant::Block)",
                div().w(px(220.)).child(
                    l.ui.editable(
                        "editable-block",
                        t("文档标题"),
                        &kit.title,
                        block,
                        flag(cx, "editable.block"),
                    )
                    .variant(EditableVariant::Block),
                ),
                reset,
            ),
            story(
                "只读与禁用",
                "只读时不显示图标，文字仍可复制。",
                "ui.editable(id, label, &state, false, change).read_only(true)",
                row(24.)
                    .child(
                        l.ui.editable("editable-read", t("标题"), &kit.name, false, |_, _, _| {})
                            .read_only(true),
                    )
                    .child(
                        l.ui.editable("editable-off", t("标题"), &kit.name, false, |_, _, _| {})
                            .disabled(true),
                    ),
                reset,
            ),
        ]
    },
};

/// Says in a browser that the example only runs on a desktop.
fn desktop_only(zone: DropZone) -> DropZone {
    if TAKES_FILES {
        zone
    } else {
        zone.hint(t("仅桌面程序可用")).disabled(true)
    }
}

static DROP: Sheet = Sheet {
    name: "DropZone",
    signature: "ui.drop_zone(id, title, files)",
    usage: "用于导入文档和附件。点击和拖入使用同一套检查，不符合的文件会在下方说明原因。",
    pointer: "点击打开系统的文件选择窗口。把文件拖到区域上方时底色变深，松开后接收。",
    keyboard: PRESS,
    sizes: "默认内边距 24，紧凑布局 12。图标底座 40 或 32。",
    parameters: &[
        ID,
        (
            "title",
            "Into<SharedString>",
            "必填",
            "说明可以拖入或点击。",
        ),
        ("files", "&[PathBuf]", "必填", "接收通过检查的文件。"),
        (
            ".rule",
            "FileRule",
            "单个任意文件",
            "允许的扩展名、单个大小和数量。",
        ),
        (".taken", "usize", "0", "已有的文件数。达到上限后不再接收。"),
        (
            ".hint",
            "Into<SharedString>",
            "由 rule 生成",
            "标题下方的说明。",
        ),
        (
            ".compact",
            "—",
            "上下排列",
            "改为单行，适合高度有限的表单。",
        ),
        (
            ".on_browse",
            "Fn",
            "系统窗口",
            "点击时改用其他方式选择文件。",
        ),
        DISABLED,
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let take = |at: usize| {
            cx.listener(move |g, files: &[std::path::PathBuf], _, cx| {
                let names = files.iter().filter_map(|file| {
                    Some(file.file_name()?.to_string_lossy().into_owned().into())
                });
                let chosen = &mut g.samples.kit.files[at];
                if at == 0 {
                    chosen.clear();
                }
                chosen.extend(names);
                cx.notify();
            })
        };
        let [document, added] = &g.samples.kit.files;
        let list = |files: &[SharedString]| {
            let rows = files.iter().map(|file| text(ui, file.clone()));
            rows.collect::<Vec<_>>()
        };
        vec![
            story(
                "导入文档",
                "一次选择一个文件，再次选择会替换。",
                "ui.drop_zone(\"import\", \"拖入文件，或点击选择\",\n    cx.listener(|this, files: &[PathBuf], _, cx| {\n        this.import(files, cx);\n    }),\n).rule(FileRule::new().types([\"docx\", \"pdf\", \"ofd\"]).max_size(50 << 20))",
                column(10.)
                    .child(
                        ui.drop_zone("demo-drop", t("拖入文件，或点击选择"), take(0))
                            .rule(
                                FileRule::new()
                                    .types(["docx", "pdf", "ofd"])
                                    .max_size(50 << 20),
                            )
                            .map(desktop_only),
                    )
                    .children(list(document)),
                |g, _, _| g.samples.kit.files[0].clear(),
            ),
            story(
                "紧凑布局",
                "可以一次添加多个文件，达到上限后不再接收。",
                "ui.drop_zone(id, title, files)\n    .rule(FileRule::new().max_files(10))\n    .taken(self.files.len()).compact()",
                column(10.)
                    .child(
                        ui.drop_zone("drop-compact", t("添加附件"), take(1))
                            .rule(FileRule::new().max_files(10))
                            .taken(added.len())
                            .compact()
                            .map(desktop_only),
                    )
                    .children(list(added))
                    .child(
                        ui.drop_zone("drop-off", t("附件已满"), |_, _, _| {})
                            .rule(FileRule::new().max_files(10))
                            .taken(10)
                            .compact(),
                    ),
                |g, _, _| g.samples.kit.files[1].clear(),
            ),
        ]
    },
};

static TOGGLES: Sheet = Sheet {
    name: "ToggleGroup",
    signature: "ui.toggle_group(id, label, choices, &pressed, change)",
    usage: "用于可以同时生效的格式。只能选一项时使用分段控件。",
    pointer: "每项单独切换，按下的项目浮起。",
    keyboard: PRESS,
    sizes: "与分段控件同高。只显示图标时每项为正方形。",
    parameters: &[
        ID,
        LABEL,
        (
            "choices",
            "IntoIterator<Choice<T>>",
            "必填",
            "每项的标识、值和文字。",
        ),
        ("pressed", "&[T]", "必填", "当前打开的值。"),
        ("change", "&T", "必填", "接收要切换的值。"),
        (
            ".icons_only",
            "—",
            "显示文字",
            "只显示图标，文字改为悬停提示。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let days = [
            t("一"),
            t("二"),
            t("三"),
            t("四"),
            t("五"),
            t("六"),
            t("日"),
        ];
        vec![
            story(
                "文字格式",
                "三项可以同时打开。图标的名称在悬停时显示。",
                "ui.toggle_group(\"format\", \"文字格式\", [\n    Choice::new(\"bold\", 0, \"加粗\").icon(IconName::Bold),\n    Choice::new(\"italic\", 1, \"斜体\").icon(IconName::Italic),\n], &self.format, change).icons_only()",
                row(0.).child(
                    ui.toggle_group(
                        "toggle-format",
                        t("文字格式"),
                        [
                            Choice::new("demo-toggle", 0, t("加粗")).icon(IconName::Bold),
                            Choice::new("toggle-italic", 1, t("斜体")).icon(IconName::Italic),
                            Choice::new("toggle-underline", 2, t("下划线"))
                                .icon(IconName::Underline),
                        ],
                        &kit.set("toggles.format", &[0]),
                        toggle(cx, "toggles.format", &[0]),
                    )
                    .icons_only(),
                ),
                |g, _, _| g.samples.kit.clear("toggles.format"),
            ),
            story(
                "重复日期",
                "选择多天，禁用项不会响应点击。",
                "ui.toggle_group(\"days\", \"重复日期\", days, &self.days, change)",
                row(0.).child(
                    ui.toggle_group(
                        "toggle-days",
                        t("重复日期"),
                        days.into_iter()
                            .enumerate()
                            .map(|(at, day)| Choice::new(("day", at), at, day).disabled(at == 6)),
                        &kit.set("toggles.days", &[0, 2]),
                        toggle(cx, "toggles.days", &[0, 2]),
                    ),
                ),
                |g, _, _| g.samples.kit.clear("toggles.days"),
            ),
        ]
    },
};
