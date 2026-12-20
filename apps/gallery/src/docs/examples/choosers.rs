use super::{
    Guide, Layout, Story,
    overlays::{FONTS, Panel},
    variants::stack,
};
use crate::words::t;
use gpui_kit::{AnyElement, Context, div, prelude::*, px};
use quirekit_ui::Choice;

const SIZES: [(&str, u16); 12] = [
    ("八号", 5),
    ("七号", 6),
    ("小六", 7),
    ("六号", 8),
    ("小五", 9),
    ("五号", 10),
    ("小四", 12),
    ("四号", 14),
    ("小三", 15),
    ("三号", 16),
    ("小二", 18),
    ("二号", 22),
];

impl Guide {
    pub(in crate::docs) fn fonts(&self, layout: Layout, cx: &Context<Self>) -> AnyElement {
        let font = self.samples.over.font;
        let select = layout
            .ui
            .select(
                "demo-font",
                t("字体"),
                FONTS
                    .iter()
                    .enumerate()
                    .map(|(i, (name, label))| Choice::new(("font", i), *name, t(label))),
                &font,
                cx.listener(|this, value: &&'static str, _, cx| {
                    this.samples.over.font = value;
                    cx.notify();
                }),
            )
            .width(180.);
        stack()
            .child(select)
            .child(
                div()
                    .font_family(font)
                    .text_size(px(20.))
                    .line_height(px(36.))
                    .child(t("清晨的平江路")),
            )
            .into_any_element()
    }

    pub(in crate::docs) fn select_variants(
        &self,
        layout: Layout,
        cx: &Context<Self>,
    ) -> [Story; 2] {
        let over = &self.samples.over;
        let ui = layout.ui;
        let city = ui
            .select(
                "city",
                t("所在城市"),
                [
                    Choice::new("city-suzhou", Some(0), t("苏州")),
                    Choice::new("city-hangzhou", Some(1), t("杭州")),
                    Choice::new("city-shaoxing", Some(2), t("绍兴（暂未开放）")).disabled(true),
                    Choice::new("city-yangzhou", Some(3), t("扬州")),
                ],
                &over.city,
                cx.listener(|this, value, _, cx| {
                    this.samples.over.city = *value;
                    cx.notify();
                }),
            )
            .placeholder(t("选择城市"));
        let street = ui
            .select(
                "street",
                t("街区"),
                [
                    Choice::new("street-a", 0, t("平江路")),
                    Choice::new("street-b", 1, t("山塘街")),
                ],
                &over.street,
                cx.listener(|this, value, _, cx| {
                    this.samples.over.street = *value;
                    cx.notify();
                }),
            )
            .placeholder(t("先选择城市"))
            .disabled(over.city.is_none());
        let points = ui
            .select(
                "points",
                t("字号"),
                SIZES
                    .iter()
                    .enumerate()
                    .map(|(i, (name, value))| Choice::new(("points", i), *value, t(name))),
                &over.points,
                cx.listener(|this, value, _, cx| {
                    this.samples.over.points = *value;
                    cx.notify();
                }),
            )
            .width(76.);
        [
            Story {
                title: "占位与禁用",
                tip: "先选城市，再选街区。暂未开放的选项不能选择，方向键会跳过它。",
                code: r#"ui.select("street", "街区", streets, &self.street, set_street)
    .placeholder("先选择城市")
    .disabled(self.city.is_none())"#,
                preview: stack()
                    .max_w(px(240.))
                    .child(city)
                    .child(street)
                    .into_any_element(),
                reset: |g, _, _| {
                    g.samples.over.city = None;
                    g.samples.over.street = usize::MAX;
                },
            },
            Story {
                title: "工具栏中的长列表",
                tip: "固定宽度，数值变化时工具栏不移动。列表较长时滚动，打开后停在当前字号。",
                code: r#"ui.select("points", "字号", sizes, &self.points, set_points)
    .width(76.)"#,
                preview: div()
                    .px(px(6.))
                    .py(px(4.))
                    .rounded(px(8.))
                    .bg(layout.colors.surface)
                    .shadow_sm()
                    .child(points)
                    .into_any_element(),
                reset: |g, _, _| g.samples.over.points = 12,
            },
        ]
    }

    pub(in crate::docs) fn sidebar(&self, layout: Layout, cx: &Context<Self>) -> AnyElement {
        let current = self.samples.over.panel;
        let tabs = layout.ui.tabs(
            "demo-tabs",
            t("文档信息"),
            [
                Choice::new("demo-outline", Panel::Outline, t("大纲")),
                Choice::new("demo-comments", Panel::Comments, t("批注")),
                Choice::new("demo-history", Panel::History, t("历史版本")),
            ],
            &current,
            cx.listener(|this, value, _, cx| {
                this.samples.over.panel = *value;
                cx.notify();
            }),
        );
        self.panel(layout, current)
            .child(tabs)
            .child(contents(layout, current))
            .into_any_element()
    }

    fn panel(&self, layout: Layout, _: Panel) -> gpui_kit::Div {
        div()
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(300.))
            .p(px(12.))
            .rounded(px(10.))
            .bg(layout.colors.surface)
            .shadow_sm()
    }

    pub(in crate::docs) fn tab_variants(&self, layout: Layout, cx: &Context<Self>) -> [Story; 2] {
        let over = &self.samples.over;
        let section = over.section;
        let vertical = layout
            .ui
            .tabs(
                "settings-tabs",
                t("设置"),
                [
                    Choice::new("set-general", 0, t("常规")),
                    Choice::new("set-editing", 1, t("编辑")),
                    Choice::new("set-print", 2, t("打印")),
                ],
                &section,
                cx.listener(|this, value, _, cx| {
                    this.samples.over.section = *value;
                    cx.notify();
                }),
            )
            .vertical();
        let scope = over.scope;
        let limited = layout.ui.tabs(
            "scope-tabs",
            t("文档范围"),
            [
                Choice::new("scope-recent", 0, t("最近打开")),
                Choice::new("scope-shared", 1, t("与我共享")),
                Choice::new("scope-team", 2, t("团队空间")).disabled(true),
            ],
            &scope,
            cx.listener(|this, value, _, cx| {
                this.samples.over.scope = *value;
                cx.notify();
            }),
        );
        let muted = layout.colors.muted;
        [
            Story {
                title: "纵向标签",
                tip: "设置分类较多时放在左侧，用上下键移动焦点。",
                code: r#"ui.tabs("settings", "设置", sections, &self.section, set_section)
    .vertical()"#,
                preview: self
                    .panel(layout, over.panel)
                    .flex_row()
                    .gap(px(16.))
                    .child(vertical)
                    .child(div().py(px(5.)).text_size(px(13.)).text_color(muted).child(
                        [t("语言与外观"), t("拼写检查与自动保存"), t("纸张与页边距")][section],
                    ))
                    .into_any_element(),
                reset: |g, _, _| g.samples.over.section = 0,
            },
            Story {
                title: "禁用一个标签",
                tip: "没有权限的内容保留位置，但不能打开，键盘也会跳过。",
                code: r#"Choice::new("team", Scope::Team, "团队空间")
    .disabled(!self.can_open_team)"#,
                preview: self
                    .panel(layout, over.panel)
                    .child(limited)
                    .child(
                        div()
                            .pt(px(10.))
                            .px(px(8.))
                            .text_size(px(13.))
                            .text_color(muted)
                            .child([t("苏州游记，今天编辑过"), t("茶馆名录，由林夏分享")][scope]),
                    )
                    .into_any_element(),
                reset: |g, _, _| g.samples.over.scope = 0,
            },
        ]
    }
}

fn contents(layout: Layout, panel: Panel) -> impl IntoElement {
    let rows = match panel {
        Panel::Outline => [t("序言"), t("平江路的清晨"), t("石桥与茶馆")],
        Panel::Comments => [
            t("林夏：照片很好"),
            t("周宁：补充一张地图"),
            t("顾言：已核对路名"),
        ],
        Panel::History => [t("今天 09:20"), t("昨天 18:05"), t("12 月 12 日 14:30")],
    };
    div()
        .flex()
        .flex_col()
        .pt(px(8.))
        .px(px(8.))
        .text_size(px(13.))
        .line_height(px(28.))
        .text_color(layout.colors.muted)
        .children(rows)
}
