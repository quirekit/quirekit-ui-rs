use super::state::{index, toggle};
use super::*;
use crate::words::{fill, t};
use quirekit_ui::{Choice, ColorEdit, IconName, Swatch};

pub(super) const ENTRIES: &[Entry] = &[
    page(&COMBOBOX, "组合框", "先搜索，再从较长的列表中选择。"),
    page(&DATE, "日期与时间", "选择某一天、一段日期或时刻。"),
    page(&COLOR, "颜色选择器", "从常用色中选择，或调整出任意颜色。"),
    page(
        &COLOR_FIELD,
        "颜色字段",
        "一行显示颜色名称，点击色块展开色板。",
    ),
    page(&nested::CASCADER, "级联选择", "逐级展开，选择最后一级。"),
    page(
        &nested::TREE_SELECT,
        "树形选择",
        "在树中选择一项，或勾选多项。",
    ),
    page(&nested::EMOJI, "表情选择", "按分类浏览或搜索表情。"),
];

const CITIES: [&str; 10] = [
    "苏州", "杭州", "南京", "扬州", "绍兴", "嘉兴", "无锡", "上海", "宁波", "湖州",
];

static COMBOBOX: Sheet = Sheet {
    name: "Combobox",
    signature: "ui.combobox(id, label, &query, choices, selected, change)",
    usage: "选项多于十个时使用。选项较少时下拉选择更直接。",
    pointer: "点击展开后直接输入。点击选项完成选择，多选时列表保持打开。",
    keyboard: &[
        ("Enter / Space", "展开列表，光标进入搜索框。"),
        ("↑ / ↓", "移动高亮，输入框保持焦点。"),
        ("Enter", "选择高亮的选项。"),
        ("Esc", "收起列表，焦点回到按钮。"),
    ],
    sizes: "默认宽 240。列表最高 240，超出后滚动，几百项也只绘制看得见的行。",
    parameters: &[
        ID,
        LABEL,
        (
            "query",
            "&Entity<InputState>",
            "必填",
            "搜索文字，每次展开时清空。",
        ),
        (
            "choices",
            "IntoIterator<Choice<T>>",
            "必填",
            "按标签和说明匹配，不区分大小写。说明显示在名称同一行。用 `.font(字体族)` 指定名称的字体。",
        ),
        (
            "selected",
            "IntoIterator<T>",
            "必填",
            "当前选中的值，没有选择时传入空列表。",
        ),
        ("change", "&T", "必填", "接收选择的值，多选时由宿主切换。"),
        (".multiple", "—", "单选", "选择后保持列表打开。"),
        (
            ".group",
            "(标题, IntoIterator<Choice<T>>)",
            "不分组",
            "在标题下追加一组选项。搜索时没有结果的组不显示标题。",
        ),
        (".width", "f32", "240", "按钮的宽度，列表默认与它相同。"),
        (
            ".list_width",
            "f32",
            "与按钮相同",
            "列表的宽度，用于按钮放不下的长名称。",
        ),
        (
            ".placeholder",
            "Into<SharedString>",
            "请选择",
            "没有选择时显示的文字。",
        ),
        (
            ".typed",
            "Fn(&str) -> Option<Choice<T>>",
            "不提供",
            "把输入的文字变成列表第一项，可以选择列表以外的值。",
        ),
        DISABLED,
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let city = kit.index("combobox.city", 0);
        let people = [
            (t("林知夏"), t("设计")),
            (t("周远"), t("研发")),
            (t("陈默"), t("研发")),
            (t("苏禾"), t("内容")),
        ];
        vec![
            story(
                "搜索城市",
                "展开后输入“州”，列表只保留匹配的城市。",
                "ui.combobox(\"city\", \"城市\", &self.query, cities, [self.city],\n    cx.listener(|this, city, _, cx| {\n        this.city = *city;\n        cx.notify();\n    }),\n)",
                ui.combobox(
                    "demo-combobox",
                    t("城市"),
                    &kit.search,
                    CITIES
                        .into_iter()
                        .enumerate()
                        .map(|(at, name)| Choice::new(("city", at), at, t(name))),
                    [city],
                    index(cx, "combobox.city"),
                ),
                |g, _, _| g.samples.kit.clear("combobox.city"),
            ),
            story(
                "选择多位成员",
                "说明文字也参与搜索，试试输入“研发”。",
                "ui.combobox(\"people\", \"成员\", &self.query, people,\n    self.people.clone(), toggle).multiple().placeholder(\"选择成员\")",
                ui.combobox(
                    "combo-people",
                    t("成员"),
                    &kit.people,
                    people.into_iter().enumerate().map(|(at, (name, team))| {
                        Choice::new(("member", at), at, name)
                            .description(team)
                            .icon(IconName::User)
                    }),
                    kit.set("combobox.people", &[]),
                    toggle(cx, "combobox.people", &[]),
                )
                .multiple()
                .placeholder(t("选择成员")),
                |g, _, _| g.samples.kit.clear("combobox.people"),
            ),
            story(
                "输入列表以外的字号",
                "输入 1 到 300 之间的任意整数，按回车选用。",
                "ui.combobox(\"size\", \"字号\", &self.query, sizes, [self.size], choose)\n    .typed(|text| {\n        let size = text.parse().ok()?;\n        (1..=300).contains(&size).then(|| size_choice(size))\n    })",
                {
                    let sizes = [9, 12, 16, 24];
                    let size = kit.index("combobox.size", 12);
                    // A chosen size that is not listed needs a row to show its name.
                    let other = (!sizes.contains(&size)).then_some(size);
                    let row = |size: usize| Choice::new(("size", size), size, size.to_string());
                    ui.combobox(
                        "combo-size",
                        t("字号"),
                        &kit.archived,
                        sizes.map(row).into_iter().chain(other.map(row)),
                        [size],
                        index(cx, "combobox.size"),
                    )
                    .typed(move |text| {
                        let size = text.parse().ok()?;
                        (1..=300).contains(&size).then(|| row(size))
                    })
                },
                |g, _, _| g.samples.kit.clear("combobox.size"),
            ),
            story(
                "字体：分组、长列表与列表宽度",
                "每个名称用自己的字体显示，说明仍用界面字体。按钮较窄，列表更宽。本机字体有 300 项，输入“宋”或“120”试试。",
                "ui.combobox(\"font\", \"字体\", &self.query, [], [self.font], choose)\n    .group(\"最近使用\", recent)\n    .group(\"常用字体\", usual)\n    .group(\"本机字体\", installed)\n    .width(140.)\n    .list_width(280.)",
                {
                    let listed = |from: usize, names: &'static [(&'static str, &'static str)]| {
                        names.iter().enumerate().map(move |(at, (name, family))| {
                            let choice = Choice::new(("font", from + at), from + at, t(name));
                            let choice = choice.font(*family);
                            match name == family {
                                true => choice,
                                false => choice.description(*family),
                            }
                        })
                    };
                    ui.combobox(
                        "combo-font",
                        t("字体"),
                        &kit.fonts,
                        [],
                        [kit.index("combobox.font", 2)],
                        index(cx, "combobox.font"),
                    )
                    .group(
                        t("最近使用"),
                        listed(0, &[("仿宋", "STFangsong"), ("Georgia", "Georgia")]),
                    )
                    .group(
                        t("常用字体"),
                        listed(
                            2,
                            &[
                                ("宋体", "Songti SC"),
                                ("黑体", "Heiti SC"),
                                ("楷体", "Kaiti SC"),
                                ("Times New Roman", "Times New Roman"),
                            ],
                        ),
                    )
                    .group(
                        t("本机字体"),
                        (1..=300).map(|at| {
                            let name = fill(t("本机字体 {}"), &[&format!("{at:03}")]);
                            Choice::new(("font", 5 + at), 5 + at, name)
                                .description(format!("Installed Family {at:03}"))
                        }),
                    )
                    .width(140.)
                    .list_width(280.)
                },
                |g, _, _| g.samples.kit.clear("combobox.font"),
            ),
        ]
    },
};

static DATE: Sheet = Sheet {
    name: "DatePicker",
    signature: "ui.date_field(id, label, &state)\nui.calendar(&state)",
    usage: "用于截止日期、行程和会议时间。点击输入框任意位置打开面板选择。",
    pointer: "点击输入框打开面板，再次点击、按 Esc 或点击别处关闭。日期段点哪一端就先选哪一端，选好后自动转到另一端，下划线标出正在选的一端。点两端以外的位置从开始选起，只缺结束时直接选结束。带时间的值需要按“确定”。",
    keyboard: &[
        ("Enter / Space / ↓", "聚焦输入框时打开面板。"),
        (
            "Tab",
            "在日期段的开始和结束之间移动，从哪一端打开就先选哪一端。",
        ),
        (
            "← / → / ↑ / ↓",
            "在日历中移动一天或一周，在时间栏中切换栏或增减数值。",
        ),
        ("Page Up / Page Down", "换一个月，按住 Shift 换一年。"),
        ("Home / End", "移到一周的第一天或最后一天。"),
        ("Enter / Space", "选择聚焦的日期。"),
        ("Esc", "关闭面板，不保留还没确定的选择。"),
    ],
    sizes: "与输入框同高：24、26、28、32、36，触控 44。面板按内容确定宽度。",
    parameters: &[
        (
            "state",
            "&Entity<DateFieldState>",
            "必填",
            "用 date、time 或 date_time 创建；range 选择一段，seconds 加上秒，dual 并排编辑日期时间段的两端，allow 排除一些日期。",
        ),
        ("label", "Into<SharedString>", "必填", "读屏使用的名称。"),
        ("clearable", "标志", "否", "显示清除按钮。"),
        ("disabled", "bool", "false", "不能打开面板。"),
        (
            "read_only",
            "bool",
            "false",
            "可以聚焦、查看和复制，不能打开面板。",
        ),
        ("invalid", "bool", "false", "用红色边线标出不能使用的值。"),
    ],
    stories: |g, l, _| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let [day, days, moment, moments, time, fixed, locked, both] = &kit.dates;
        vec![
            story(
                "单日与日期段",
                "点击输入框选择日期。清除按钮只清空，不打开面板。",
                "let due = cx.new(|cx| DateFieldState::date(window, cx));\nlet trip = cx.new(|cx| DateFieldState::date(window, cx).range(window, cx));\nui.date_field(\"due\", \"截止日期\", &due).clearable()\nui.date_field(\"trip\", \"出行日期\", &trip).clearable()",
                column(10.)
                    .max_w(px(300.))
                    .child(ui.date_field("due", t("截止日期"), day).clearable())
                    .child(ui.date_field("trip", t("出行日期"), days).clearable()),
                keep,
            ),
            story(
                "时间与日期时间",
                "选好后按“确定”才会写入。",
                "let start = cx.new(|cx| DateFieldState::time(window, cx));\nlet publish = cx.new(|cx| DateFieldState::date_time(window, cx));",
                column(10.)
                    .max_w(px(420.))
                    .child(
                        div()
                            .w(px(140.))
                            .child(ui.date_field("start", t("开始时间"), time)),
                    )
                    .child(
                        div()
                            .w(px(220.))
                            .child(ui.date_field("publish", t("发布时间"), moment).clearable()),
                    ),
                keep,
            ),
            story(
                "日期时间段",
                "默认先选开始，选完整后面板转到结束，框内同步显示还没确定的选择。空间足够时可以并排编辑两端。",
                "DateFieldState::date_time(window, cx).range(window, cx)\nDateFieldState::date_time(window, cx).range(window, cx).dual(window, cx)",
                column(10.)
                    .max_w(px(420.))
                    .child(ui.date_field("window", t("维护窗口"), moments).clearable())
                    .child(ui.date_field("booking", t("场地预订"), both).clearable()),
                keep,
            ),
            story(
                "限制与状态",
                "第一栏不能选择周末，后两栏分别是只读和停用。",
                "DateFieldState::date(window, cx)\n    .allow(|day| day.weekday().to_monday_zero_offset() < 5, cx)\nui.date_field(\"fixed\", \"签约日期\", &signed).read_only(true)\nui.date_field(\"locked\", \"归档日期\", &archived).disabled(true)",
                column(10.)
                    .max_w(px(220.))
                    .child(ui.date_field("workday", t("工作日"), &kit.workday))
                    .child(ui.date_field("fixed", t("签约日期"), fixed).read_only(true))
                    .child(
                        ui.date_field("locked", t("归档日期"), locked)
                            .disabled(true),
                    ),
                keep,
            ),
            story(
                "页内日历",
                "需要经常查看日期时，直接把日历放在页面上。点标题可以换到月份和年份。",
                "let month = cx.new(CalendarState::new);\nlet trip = cx.new(CalendarState::range);\nui.calendar(&month)\nui.calendar(&trip)",
                div()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .gap(px(16.))
                    .child(div().id("one-month").child(ui.calendar(&kit.calendar)))
                    .child(div().id("two-months").child(ui.calendar(&kit.span))),
                keep,
            ),
        ]
    },
};

/// The color kept under `key`, where zero stands for none.
fn ink(kit: &super::Kits, key: &'static str) -> Option<u32> {
    (kit.index(key, 0) as u32).checked_sub(1)
}

fn set_ink(
    cx: &Context<Guide>,
    key: &'static str,
) -> impl Fn(&ColorEdit, &mut Window, &mut App) + 'static {
    cx.listener(move |guide, edit: &ColorEdit, _, cx| {
        let kit = &mut guide.samples.kit;
        kit.put(key, edit.rgb().map_or(0, |color| color + 1) as f32);
        if let Some(color) = edit.rgb().filter(|_| edit.done) {
            kit.recent.retain(|recent| *recent != color);
            kit.recent.insert(0, color);
            kit.recent.truncate(8);
        }
        cx.notify();
    })
}

/// The document palette, ten colors to a row.
fn palette() -> impl Iterator<Item = Vec<Swatch>> {
    const COLORS: [[(u32, &str); 10]; 4] = [
        [
            (0xffffff, "#FFFFFF"),
            (0x0f172a, "#0F172A"),
            (0xe5484d, "#E5484D"),
            (0xf76b15, "#F76B15"),
            (0xf5b942, "#F5B942"),
            (0x46a758, "#46A758"),
            (0x12a594, "#12A594"),
            (0x3e63dd, "#3E63DD"),
            (0x8e4ec6, "#8E4EC6"),
            (0xd6409f, "#D6409F"),
        ],
        [
            (0xa1a1aa, "#A1A1AA"),
            (0x3b4a66, "#3B4A66"),
            (0xe46a6e, "#E46A6E"),
            (0xf28c4b, "#F28C4B"),
            (0xe8c15c, "#E8C15C"),
            (0x65b867, "#65B867"),
            (0x47b8ab, "#47B8AB"),
            (0x5472d4, "#5472D4"),
            (0x9a64c8, "#9A64C8"),
            (0xd65a9e, "#D65A9E"),
        ],
        [
            (0xc7c9ce, "#C7C9CE"),
            (0x707b91, "#707B91"),
            (0xe99699, "#E99699"),
            (0xf5b67f, "#F5B67F"),
            (0xf2d98b, "#F2D98B"),
            (0x94cd93, "#94CD93"),
            (0x81cfc5, "#81CFC5"),
            (0x89a0e4, "#89A0E4"),
            (0xb590dc, "#B590DC"),
            (0xe18bbc, "#E18BBC"),
        ],
        [
            (0xe1e2e5, "#E1E2E5"),
            (0xa0a8b7, "#A0A8B7"),
            (0xf3c0c2, "#F3C0C2"),
            (0xfad7b9, "#FAD7B9"),
            (0xf8e9ba, "#F8E9BA"),
            (0xc2e5c1, "#C2E5C1"),
            (0xb9e6e0, "#B9E6E0"),
            (0xc0cdf0, "#C0CDF0"),
            (0xd5c4ea, "#D5C4EA"),
            (0xeec3da, "#EEC3DA"),
        ],
    ];
    COLORS
        .into_iter()
        .map(|row| row.map(|(rgb, name)| Swatch { name, rgb }).into())
}

const COLOR_OPTIONS: [(&str, &str, &str, &str); 8] = [
    (
        "palette",
        "IntoIterator<Vec<Swatch>>",
        "必填",
        "色板，每项一行，面板随最宽的一行变宽。",
    ),
    (
        "change",
        "&ColorEdit",
        "必填",
        "接收颜色。拖动时连续调用，同一次拖动的 gesture 相同，结束时 done 为真。",
    ),
    (
        ".reset",
        "Into<SharedString>",
        "无颜色",
        "清除颜色一项的文字，required 则不提供这一项。",
    ),
    (
        ".recent",
        "IntoIterator<u32>",
        "不显示",
        "最近使用的颜色，由宿主保存。",
    ),
    (".palette_only", "—", "可选任意颜色", "只提供色板中的颜色。"),
    (".alpha", "—", "不提供", "在精确编辑中调整透明度。"),
    (
        ".eyedropper",
        "bool",
        "true",
        "从屏幕取色，只在 macOS 上显示。",
    ),
    (
        ".trigger",
        "Button",
        "色块按钮",
        "替换触发按钮，例如分体按钮的箭头。",
    ),
];

fn name(color: Option<u32>) -> String {
    color.map_or(t("自动").into(), |color| format!("#{color:06X}"))
}

static COLOR: Sheet = Sheet {
    name: "ColorPicker",
    signature: "ui.color_picker(id, label, current, palette, change)",
    usage: "用于任意颜色的选择。菜单中用 color_panel，设置面板中用 color_field。",
    pointer: "点击展开色板，选中后收起。“更多颜色”在旁边打开精确编辑，拖动时颜色立即生效。",
    keyboard: &[
        ("Enter / Space", "展开色板，或选择聚焦的颜色。"),
        ("Tab", "在颜色、操作、滑块和输入框间移动。"),
        ("方向键", "调整聚焦的区域或滑块，按住 Shift 步长为 10。"),
        ("Esc", "先关闭精确编辑，再收起色板。"),
    ],
    sizes: "按钮为正方形，边长与同密度的控件相同。十列色板宽 286，精确编辑宽 304。",
    parameters: &[
        ID,
        LABEL,
        (
            "current",
            "Option<ColorValue>",
            "必填",
            "当前颜色，None 显示红色斜线。",
        ),
        COLOR_OPTIONS[0],
        COLOR_OPTIONS[1],
        COLOR_OPTIONS[2],
        COLOR_OPTIONS[3],
        COLOR_OPTIONS[4],
        COLOR_OPTIONS[5],
        COLOR_OPTIONS[6],
        COLOR_OPTIONS[7],
        DISABLED,
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let color = ink(kit, "color");
        vec![story(
            "标题颜色",
            "在“更多颜色”中拖动时，下方标题随之变化。",
            "ui.color_picker(\"color\", \"标题颜色\", self.color, rows,\n    cx.listener(|this, edit, _, cx| {\n        this.color = edit.rgb();\n        cx.notify();\n    }),\n).recent(self.recent.clone())",
            column(14.)
                .max_w(px(220.))
                .items_center()
                .child(
                    ui.color_picker(
                        "demo-color",
                        t("标题颜色"),
                        color,
                        palette(),
                        set_ink(cx, "color"),
                    )
                    .recent(kit.recent.clone()),
                )
                .child(
                    div()
                        .w_full()
                        .py(px(14.))
                        .rounded(px(6.))
                        // The title belongs to a page, which stays white in both themes.
                        .bg(gpui_kit::rgb(0xffffff))
                        .shadow(ui.colors().floating())
                        .text_center()
                        .text_size(px(20.))
                        .line_height(px(30.))
                        .text_color(gpui_kit::rgb(color.unwrap_or(0x121c2c)))
                        .child(t("平江路的清晨")),
                ),
            |g, _, _| {
                g.samples.kit.clear("color");
                g.samples.kit.recent.clear();
            },
        )]
    },
};

static COLOR_FIELD: Sheet = Sheet {
    name: "ColorField",
    signature: "ui.color_field(id, label, value, current, palette, change)",
    usage: "用于设置面板中的颜色，一行显示名称、数值和色块。",
    pointer: "点击色块展开色板，选中后收起。“更多颜色”在旁边打开精确编辑。",
    keyboard: &[
        ("Enter / Space", "展开色板，或选择聚焦的颜色。"),
        ("Tab", "在颜色、操作、滑块和输入框间移动。"),
        ("Esc", "先关闭精确编辑，再收起色板。"),
    ],
    sizes: "色块 28，宽度由父容器决定。",
    parameters: &[
        ID,
        LABEL,
        (
            "value",
            "Into<SharedString>",
            "必填",
            "颜色的文字说明，颜色不一致时可写“混合”。",
        ),
        (
            "current",
            "Option<ColorValue>",
            "必填",
            "当前颜色，None 显示红色斜线。",
        ),
        COLOR_OPTIONS[0],
        COLOR_OPTIONS[1],
        (
            ".reset",
            "Into<SharedString>",
            "自动",
            "清除颜色一项的文字。",
        ),
        COLOR_OPTIONS[3],
        COLOR_OPTIONS[4],
        COLOR_OPTIONS[5],
        COLOR_OPTIONS[6],
        DISABLED,
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let color = ink(&g.samples.kit, "color-field");
        vec![story(
            "文字颜色",
            "选一种颜色，或在“更多颜色”中调整。选择“自动”恢复默认。",
            "ui.color_field(\"color\", \"文字颜色\", words, self.color, rows,\n    cx.listener(|this, edit, _, cx| {\n        this.color = edit.rgb();\n        cx.notify();\n    }),\n)",
            column(12.)
                .max_w(px(280.))
                .child(
                    ui.color_field(
                        "demo-color-field",
                        t("文字颜色"),
                        name(color),
                        color,
                        palette(),
                        set_ink(cx, "color-field"),
                    )
                    .recent(g.samples.kit.recent.clone()),
                )
                .child(
                    ui.color_field(
                        "demo-color-field-off",
                        t("线条颜色"),
                        t("自动"),
                        None::<u32>,
                        [],
                        |_, _, _| {},
                    )
                    .disabled(true),
                ),
            |g, _, _| g.samples.kit.clear("color-field"),
        )]
    },
};
