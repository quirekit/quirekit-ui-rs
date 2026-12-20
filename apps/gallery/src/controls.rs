use crate::words::{named, t};
use crate::{Gallery, INKS, MAX_SIZE, MIN_SIZE, TitleStyle, settings::Spacing};
use gpui_kit::{
    AnyElement, App, ClipboardItem, Context, TextAlign, Window,
    component::{ActiveTheme, Theme, ThemeMode},
    div,
    prelude::*,
    px,
};
use quirekit_ui::{
    Choice, Colors, Controls, IconChoice, IconName, MenuItem, ToolStyle, apply_theme, icon_choices,
    ink_button, menu_button, stepper, swatches, toggle_button, tool_button,
};

/// Labels and families. A browser only has the fonts that come with the page.
#[cfg(target_family = "wasm")]
pub(super) const FONTS: [(&str, &str); 2] = [
    ("Noto Sans SC", "Noto Sans SC"),
    ("DejaVu Sans Mono", crate::MONO),
];

/// Labels and families. A missing family falls back to the system font.
#[cfg(not(target_family = "wasm"))]
pub(super) const FONTS: [(&str, &str); 5] = [
    ("苹方", "PingFang SC"),
    ("宋体", "Songti SC"),
    ("楷体", "Kaiti SC"),
    ("黑体", "Heiti SC"),
    ("Georgia", "Georgia"),
];

const SIZES: [u16; 10] = [14, 16, 18, 20, 22, 24, 26, 28, 32, 36];

/// Paragraph presets set the size and weight together.
const PRESETS: [(&str, (u16, bool)); 4] = [
    ("大标题", (36, true)),
    ("标题", (26, true)),
    ("副标题", (20, true)),
    ("正文", (14, false)),
];

pub(super) const SPACINGS: [(&str, Spacing); 3] = [
    ("紧凑", Spacing::Tight),
    ("标准", Spacing::Normal),
    ("宽松", Spacing::Loose),
];

pub(super) const ALIGNMENTS: [IconChoice<TextAlign>; 3] = [
    IconChoice {
        value: TextAlign::Left,
        label: "左对齐",
        icon: IconName::AlignStart,
    },
    IconChoice {
        value: TextAlign::Center,
        label: "居中",
        icon: IconName::AlignCenter,
    },
    IconChoice {
        value: TextAlign::Right,
        label: "右对齐",
        icon: IconName::AlignEnd,
    },
];

pub(super) fn divider(colors: Colors) -> impl IntoElement {
    div().w(px(1.)).h(px(18.)).bg(colors.line)
}

impl Gallery {
    pub(super) fn toolbar(
        &self,
        colors: Colors,
        compact: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let tools = if compact {
            ToolStyle::touch(colors)
        } else {
            ToolStyle::from(colors)
        };
        let style = self.style;
        let marks = div()
            .flex()
            .gap(px(2.))
            .child(
                toggle_button("bold", t("加粗"), IconName::Bold, style.bold, tools).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.restyle(cx, |style| style.bold = !style.bold);
                    }),
                ),
            )
            .child(
                toggle_button(
                    "underline",
                    t("下划线"),
                    IconName::Underline,
                    style.underline,
                    tools,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.restyle(cx, |style| style.underline = !style.underline);
                })),
            )
            .child(
                toggle_button("strike", t("删除线"), IconName::Strike, style.strike, tools)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.restyle(cx, |style| style.strike = !style.strike);
                    })),
            );
        let alignments = named(ALIGNMENTS);
        let alignment = icon_choices(
            "alignment",
            &alignments,
            style.align,
            tools,
            cx.listener(|this, align, _, cx| {
                this.restyle(cx, |style| style.align = *align);
            }),
        );
        if !compact {
            return self
                .ribbon(
                    colors,
                    marks.into_any_element(),
                    alignment.into_any_element(),
                    cx,
                )
                .into_any_element();
        }
        let size = stepper(
            "size",
            style.points,
            MIN_SIZE..=MAX_SIZE,
            "pt",
            tools,
            cx.listener(|this, points, _, cx| {
                this.restyle(cx, |style| style.points = *points);
            }),
        );
        let ink = swatches(
            "ink",
            &named(INKS),
            style.ink,
            tools,
            cx.listener(|this, ink, _, cx| {
                this.restyle(cx, |style| style.ink = *ink);
            }),
        );
        let bar = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .bg(colors.surface);
        bar.flex_col()
            .gap(px(5.))
            .py(px(10.))
            .px(px(12.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .w_full()
                    .max_w(px(440.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Controls::touch(colors).input(
                                "title",
                                t("标题文字"),
                                &self.title,
                            )),
                    )
                    .child(size),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .max_w(px(340.))
                    .child(marks)
                    .child(divider(colors))
                    .child(alignment),
            )
            .child(ink.w_full().max_w(px(340.)).justify_between())
            .into_any_element()
    }

    /// One row in the order of the Classic editor: file, history, text, color, paragraph.
    fn ribbon(
        &self,
        colors: Colors,
        marks: AnyElement,
        alignment: AnyElement,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let ui = Controls::desktop(colors);
        let tools = ToolStyle::from(colors);
        let side = tools.target();
        let style = self.style;
        let history = div()
            .flex()
            .gap(px(2.))
            .child(
                tool_button("undo", t("撤销"), IconName::Undo)
                    .size(side)
                    .disabled(self.undo.is_empty())
                    .on_click(cx.listener(|this, _, _, cx| this.step_history(true, cx))),
            )
            .child(
                tool_button("redo", t("重做"), IconName::Redo)
                    .size(side)
                    .disabled(self.redo.is_empty())
                    .on_click(cx.listener(|this, _, _, cx| this.step_history(false, cx))),
            );
        let preset = ui
            .select(
                "preset",
                t("段落样式"),
                PRESETS.map(|(name, value)| Choice::new(name, value, t(name))),
                &(style.points, style.bold),
                cx.listener(|this, &(points, bold): &(u16, bool), _, cx| {
                    this.restyle(cx, |style| (style.points, style.bold) = (points, bold));
                }),
            )
            .placeholder(t("自定义"))
            .width(82.);
        let font = ui
            .select(
                "font",
                t("字体"),
                FONTS.map(|(name, family)| Choice::new(name, family, t(name))),
                &style.font,
                cx.listener(|this, font: &&'static str, _, cx| {
                    this.restyle(cx, |style| style.font = font);
                }),
            )
            .width(86.);
        let size = ui
            .select(
                "size",
                t("字号"),
                SIZES.map(|points| {
                    Choice::new(("points", points as usize), points, points.to_string())
                }),
                &style.points,
                cx.listener(|this, points, _, cx| {
                    this.restyle(cx, |style| style.points = *points);
                }),
            )
            .placeholder(style.points.to_string())
            .width(58.);
        let ink = ui
            .popover(
                "ink-panel",
                ink_button(
                    "ink-open",
                    t("文字颜色"),
                    IconName::TextColor,
                    style.ink,
                    tools,
                ),
            )
            .width(224.)
            .open(self.ink_open)
            .on_open_change(cx.listener(|this, open, _, cx| {
                this.ink_open = *open;
                cx.notify();
            }))
            .child(swatches(
                "ink",
                &named(INKS),
                style.ink,
                colors,
                cx.listener(|this, ink, _, cx| {
                    this.ink_open = false;
                    this.restyle(cx, |style| style.ink = *ink);
                    cx.notify();
                }),
            ));
        let spacing = ui
            .menu(
                "spacing-menu",
                menu_button("line-spacing", t("行距"), IconName::LineSpacing, tools),
                SPACINGS.map(|(name, value)| {
                    MenuItem::new(t(name))
                        .chosen(style.spacing == value)
                        .on_select(self.command(cx, move |this, _, cx| {
                            this.restyle(cx, |style| style.spacing = value);
                        }))
                }),
            )
            .min_width(128.);
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .h(px(44.))
            .px(px(20.))
            .bg(colors.surface)
            .shadow_sm()
            .child(self.file_menu(ui, side, cx))
            .child(history)
            .child(divider(colors))
            .child(
                div()
                    .flex()
                    .gap(px(4.))
                    .child(preset)
                    .child(font)
                    .child(size),
            )
            .child(divider(colors))
            .child(div().flex().gap(px(2.)).child(marks).child(ink))
            .child(divider(colors))
            .child(div().flex().gap(px(2.)).child(alignment).child(spacing))
    }

    fn file_menu(
        &self,
        ui: Controls,
        side: gpui_kit::Pixels,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let dark = cx.theme().is_dark();
        let mode = |label: &'static str, icon: IconName, mode: ThemeMode, on: bool| {
            MenuItem::new(label)
                .icon(icon)
                .chosen(on)
                .on_select(move |window, cx| {
                    Theme::change(mode, Some(window), cx);
                    apply_theme(cx);
                })
        };
        ui.menu(
            "file-menu",
            tool_button("file", t("文件"), IconName::Menu).size(side),
            [
                MenuItem::new(t("复制标题"))
                    .icon(IconName::Copy)
                    .on_select(self.command(cx, |this, _, cx| {
                        let title = this.title.read(cx).value().to_string();
                        cx.write_to_clipboard(ClipboardItem::new_string(title));
                    })),
                MenuItem::new(t("版式设置"))
                    .icon(IconName::SlidersHorizontal)
                    .on_select(self.command(cx, |this, window, cx| {
                        this.start_settings(window, cx);
                    })),
                MenuItem::submenu(
                    t("外观"),
                    [
                        mode(t("浅色"), IconName::Sun, ThemeMode::Light, !dark),
                        mode(t("深色"), IconName::Moon, ThemeMode::Dark, dark),
                    ],
                )
                .icon(IconName::Sun),
                MenuItem::separator(),
                MenuItem::new(t("重置样式"))
                    .icon(IconName::RotateCcw)
                    .disabled(self.style == TitleStyle::default())
                    .on_select(self.command(cx, |this, _, cx| {
                        this.restyle(cx, |style| *style = TitleStyle::default());
                    })),
            ],
        )
    }

    /// Bind a menu command, which carries no event payload, to this view.
    fn command(
        &self,
        cx: &Context<Self>,
        run: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> impl Fn(&mut Window, &mut App) + 'static {
        let view = cx.weak_entity();
        move |window, cx| {
            let _ = view.update(cx, |this, cx| run(this, window, cx));
        }
    }

    pub(super) fn field(&self, colors: Colors) -> impl IntoElement + use<> {
        div()
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .pb(px(24.))
            .px(px(40.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(16.))
                    .w_full()
                    .max_w(px(740.))
                    .child(
                        div()
                            .flex_none()
                            .text_color(colors.muted)
                            .child(t("标题文字")),
                    )
                    .child(
                        div().flex_1().min_w_0().child(
                            Controls::desktop(colors)
                                .input("title", t("标题文字"), &self.title)
                                .clearable(true),
                        ),
                    ),
            )
    }
}
