use super::*;
use crate::words::{fill, t};
use quirekit_ui::{Choice, Controls, IconName, tool_button};

const MARKS: [&str; 10] = ["✓", "✔", "✕", "✘", "★", "☆", "●", "○", "◎", "◉"];
const ARROWS: [&str; 10] = ["→", "←", "↑", "↓", "↔", "↕", "⇒", "⇐", "⇔", "⇕"];
static GROUPS: [(&str, &[&str]); 2] = [("标记", &MARKS), ("箭头", &ARROWS)];
static GROUPS_ENGLISH: [(&str, &[&str]); 2] = [("Markers", &MARKS), ("Arrows", &ARROWS)];

pub(super) static SYMBOLS: Sheet = Sheet {
    name: "SymbolPicker",
    signature: "ui.symbol_picker(id, label, groups, choose)",
    usage: "用于插入键盘上没有的符号。放在 Popover 中，插入后由宿主关闭。",
    pointer: "点击符号即插入。内容高于 384 时滚动。",
    keyboard: &[
        ("方向键", "在符号之间移动，上下键跨一行。"),
        ("Home / End", "到第一个或最后一个符号。"),
        ("Enter / Space", "插入当前符号。"),
    ],
    sizes: "每行十个，行高 30，触控 32。适合宽 344 的面板。",
    parameters: &[
        ID,
        LABEL,
        (
            "groups",
            "&'static [(&str, &[&str])]",
            "必填",
            "分组名称和组内的符号。",
        ),
        ("choose", "&&'static str", "必填", "接收选中的符号。"),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let open = g.samples.kit.is("symbols.open", false);
        let chosen = g.samples.kit.index("symbols.chosen", 0);
        let symbols = || GROUPS.iter().flat_map(|(_, symbols)| *symbols);
        vec![story(
            "插入符号",
            "打开面板，点击或用方向键选择。",
            "ui.popover(\"symbols\", trigger).width(344.).child(\n    ui.symbol_picker(\"symbol-list\", \"插入符号\", &GROUPS,\n        cx.listener(|this, symbol, _, cx| {\n            this.insert(symbol, cx);\n        }),\n    ),\n)",
            column(10.)
                .items_center()
                .child(
                    ui.popover(
                        "demo-symbols",
                        tool_button("demo-symbols-open", t("插入符号"), IconName::Omega),
                    )
                    .open(open)
                    .on_open_change(super::state::flag(cx, "symbols.open"))
                    .width(344.)
                    .child(ui.symbol_picker(
                        "symbol-list",
                        t("插入符号"),
                        if crate::words::is_english() {
                            &GROUPS_ENGLISH
                        } else {
                            &GROUPS
                        },
                        cx.listener(move |g, symbol: &&'static str, _, cx| {
                            let at = symbols().position(|one| one == symbol);
                            let kit = &mut g.samples.kit;
                            kit.put("symbols.chosen", at.map_or(0., |at| at as f32 + 1.));
                            kit.put("symbols.open", 0.);
                            cx.notify();
                        }),
                    )),
                )
                .child(text(
                    ui,
                    match chosen.checked_sub(1).and_then(|at| symbols().nth(at)) {
                        Some(symbol) => fill(t("已插入 {}"), &[&symbol]),
                        None => t("尚未插入").into(),
                    },
                )),
            |g, _, _| g.samples.kit.clear("symbols."),
        )]
    },
};

pub(super) static PRESETS: Sheet = Sheet {
    name: "PresetGallery",
    signature: "ui.preset_gallery(id, label, choices, current, change)",
    usage: "用于从几种效果中选一种，每种配一幅小图。没有图示时使用 RadioGroup 或 Segmented。",
    pointer: "点击图示或名称选中。",
    keyboard: &[
        ("Tab", "聚焦整组。"),
        ("方向键", "选择前一项或后一项，跳过停用项。"),
    ],
    sizes: "每行三项，用 `.columns` 修改。图示的尺寸由内容决定。",
    parameters: &[
        ID,
        LABEL,
        (
            "choices",
            "IntoIterator<(Choice<T>, AnyElement)>",
            "必填",
            "每个选项和代表它的图示。",
        ),
        ("current", "&T", "必填", "当前选中的值。"),
        ("change", "&T", "必填", "接收新值。"),
        (".columns", "u16", "3", "每行的项数。"),
        (".framed", "—", "关闭", "图示放进统一的 4:3 底框。"),
        (
            ".icons",
            "—",
            "关闭",
            "只显示图示，每项为正方形。名称用于悬停提示和朗读，说明不显示。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let current = g.samples.kit.index("presets.columns", 1);
        let choices = [t("一栏"), t("两栏"), t("三栏")].into_iter().enumerate();
        let choices = choices.map(|(at, name)| {
            let columns = (0..=at).map(|_| {
                div()
                    .flex_1()
                    .h_full()
                    .rounded(px(1.))
                    .bg(ui.colors().muted.opacity(0.4))
            });
            let drawing = div()
                .flex()
                .gap(px(4.))
                .w(px(48.))
                .h(px(32.))
                .children(columns);
            let choice = Choice::new(("columns", at), at, name);
            (choice, drawing.into_any_element())
        });
        vec![
            story(
                "分栏",
                "每项的图示由宿主绘制。",
                "ui.preset_gallery(\"columns\", \"分栏\",\n    [\n        (Choice::new(\"one\", 1, \"一栏\"), one_column()),\n        (Choice::new(\"two\", 2, \"两栏\"), two_columns()),\n    ],\n    &self.columns,\n    cx.listener(|this, &columns, _, cx| this.set_columns(columns, cx)),\n)",
                div().w(px(280.)).child(ui.preset_gallery(
                    "demo-presets",
                    t("分栏"),
                    choices,
                    &current,
                    cx.listener(|g, &at: &usize, _, cx| {
                        g.samples.kit.put("presets.columns", at as f32);
                        cx.notify();
                    }),
                )),
                |g, _, _| g.samples.kit.clear("presets.columns"),
            ),
            story(
                "只显示图示",
                "图示本身足够分辨时使用，名称在悬停时出现。",
                "ui.preset_gallery(\"numbering\", \"编号\", choices, &self.numbering, choose)\n    .icons()",
                div().w(px(280.)).child(
                    ui.preset_gallery(
                        "demo-numbering",
                        t("编号"),
                        numberings(ui),
                        &g.samples.kit.index("presets.numbering", 0),
                        cx.listener(|g, &at: &usize, _, cx| {
                            g.samples.kit.put("presets.numbering", at as f32);
                            cx.notify();
                        }),
                    )
                    .icons(),
                ),
                |g, _, _| g.samples.kit.clear("presets.numbering"),
            ),
        ]
    },
};

const NUMBERINGS: [(&str, [&str; 3]); 4] = [
    ("数字加点", ["1.", "2.", "3."]),
    ("小写字母", ["a.", "b.", "c."]),
    ("中文数字", ["一、", "二、", "三、"]),
    ("大写罗马", ["I.", "II.", "III."]),
];

fn numberings(ui: Controls) -> impl Iterator<Item = (Choice<usize>, AnyElement)> {
    NUMBERINGS
        .iter()
        .enumerate()
        .map(move |(at, (name, marks))| {
            let lines = marks.iter().map(|mark| {
                let rule = div().flex_1().h(px(1.5)).bg(ui.colors().outline);
                div()
                    .flex()
                    .items_center()
                    .text_size(px(11.))
                    .line_height(px(16.))
                    .child(div().w(px(22.)).child(t(mark)))
                    .child(rule)
            });
            let drawing = div().w(px(64.)).children(lines);
            let choice = Choice::new(("numbering", at), at, t(name)).disabled(at == 3);
            (choice, drawing.into_any_element())
        })
}
