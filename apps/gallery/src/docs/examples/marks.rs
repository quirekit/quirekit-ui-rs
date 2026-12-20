//! Live examples of the embedded icons, file types, progress marks and logo.
use super::{Guide, Layout, Story, variants::stack};
use crate::INKS;
use crate::words::{fill, named, t};
use gpui_kit::{
    AnyElement, AppContext, Context, Entity, SharedString, Subscription, Window,
    base::TestSupportExt,
    component::{
        Icon, Sizable,
        input::{InputEvent, InputState},
    },
    div,
    prelude::*,
    px, rgb,
};
use quirekit_ui::{
    AccentIcon, ButtonKind, Choice, FileIcon, FileKind, IconName, Logo, Spinner, SpinnerSize,
    Tooltip, copy_text, swatches,
};

const FILE: &str = "苏州两日行程.docx";
/// The group of everyday actions opens first.
const GROUP: usize = 2;
const LAYERS: [IconName; 4] = [
    IconName::TextColor,
    IconName::TextHighlight,
    IconName::FillColor,
    IconName::OutlineColor,
];

pub(in crate::docs) struct Marks {
    query: Entity<InputState>,
    group: usize,
    copied: Option<IconName>,
    accent: u32,
    file: Entity<InputState>,
    refreshing: bool,
    exporting: bool,
    side: u16,
    _changes: [Subscription; 2],
}

impl Marks {
    pub fn new(window: &mut Window, cx: &mut Context<Guide>) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder(t("搜索名称，例如 表格")));
        let file = cx.new(|cx| InputState::new(window, cx).default_value(t(FILE)));
        let watch = |input: &Entity<InputState>, cx: &mut Context<Guide>| {
            cx.subscribe(input, |_, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            })
        };
        Self {
            _changes: [watch(&query, cx), watch(&file, cx)],
            query,
            group: GROUP,
            copied: None,
            accent: INKS[1].rgb,
            file,
            refreshing: true,
            exporting: false,
            side: 40,
        }
    }

    pub fn reset_icons(&mut self, window: &mut Window, cx: &mut Context<Guide>) {
        (self.group, self.copied) = (GROUP, None);
        self.query
            .update(cx, |input, cx| input.set_value("", window, cx));
    }

    pub fn reset_file(&mut self, window: &mut Window, cx: &mut Context<Guide>) {
        self.file
            .update(cx, |input, cx| input.set_value(t(FILE), window, cx));
    }

    pub fn reset_spinner(&mut self) {
        self.refreshing = true;
    }

    pub fn reset_logo(&mut self) {
        self.side = 40;
    }
}

fn caption(layout: Layout, text: impl Into<SharedString>) -> gpui_kit::Div {
    div()
        .text_size(px(12.))
        .text_color(layout.colors.muted)
        .child(text.into())
}

fn row() -> gpui_kit::Div {
    div()
        .flex()
        .flex_wrap()
        .justify_center()
        .items_end()
        .gap(px(24.))
}

impl Guide {
    pub(in crate::docs) fn icon_catalog(&self, layout: Layout, cx: &Context<Self>) -> AnyElement {
        let marks = &self.samples.marks;
        let query = marks.query.read(cx).value().trim().to_lowercase();
        let found: Vec<_> = if query.is_empty() {
            IconName::groups()
                .nth(marks.group)
                .map_or(&[][..], |group| group.icons)
                .to_vec()
        } else {
            IconName::ALL
                .iter()
                .copied()
                .filter(|icon| {
                    icon.label().to_lowercase().contains(&query)
                        || icon.web_name().to_lowercase().contains(&query)
                })
                .collect()
        };
        let picker = layout
            .ui
            .select(
                "icon-group",
                t("图标分组"),
                IconName::groups()
                    .enumerate()
                    .map(|(i, group)| Choice::new(("icon-group", i), i, group.label)),
                &marks.group,
                cx.listener(|this, group: &usize, window, cx| {
                    this.samples.marks.reset_icons(window, cx);
                    this.samples.marks.group = *group;
                    cx.notify();
                }),
            )
            .width(160.);
        let status = match marks.copied {
            Some(icon) => fill(t("已复制 IconName::{}"), &[&format!("{icon:?}")]),
            None if found.is_empty() => t("没有匹配的图标").into(),
            None => fill(t("{} 个图标，点击复制名称"), &[&found.len()]),
        };
        let cells = found.into_iter().enumerate().map(|(index, icon)| {
            div()
                .id(("icon", index))
                .test_support()
                .w(px(80.))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.))
                .px(px(4.))
                .py(px(10.))
                .rounded(px(6.))
                .cursor_pointer()
                .hover(|s| s.bg(layout.colors.subtle))
                .child(Icon::new(icon).with_size(px(20.)))
                .child(
                    caption(layout, icon.label())
                        .w_full()
                        .text_center()
                        .text_size(px(11.))
                        .truncate(),
                )
                .tooltip(Tooltip::new(format!("{}  {icon:?}", icon.label())).build())
                .on_click(cx.listener(move |_, _, window, cx| {
                    let guide = cx.weak_entity();
                    copy_text(format!("IconName::{icon:?}"), window, cx, move |_, cx| {
                        let _ = guide.update(cx, |this, cx| {
                            this.samples.marks.copied = Some(icon);
                            cx.notify();
                        });
                    });
                }))
        });
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .when(layout.narrow, |s| s.flex_col())
                    .child(
                        div().flex_1().child(
                            layout
                                .ui
                                .input("icon-query", t("搜索图标"), &marks.query)
                                .clearable(true),
                        ),
                    )
                    .child(picker),
            )
            .child(
                div()
                    .id("icon-grid")
                    .h(px(236.))
                    .overflow_y_scroll()
                    .child(div().flex().flex_wrap().justify_center().children(cells)),
            )
            .child(caption(layout, status))
            .into_any_element()
    }

    pub(in crate::docs) fn icon_layers(&self, layout: Layout, cx: &Context<Self>) -> [Story; 2] {
        let accent = self.samples.marks.accent;
        let layered = stack()
            .child(row().children(LAYERS.map(|icon| {
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .child(AccentIcon::new(icon, rgb(accent)).size(px(24.)))
                    .child(caption(layout, icon.label()))
            })))
            .child(swatches(
                "icon-accent",
                &named(INKS),
                accent,
                layout.tools(),
                cx.listener(|this, color, _, cx| {
                    this.samples.marks.accent = *color;
                    cx.notify();
                }),
            ));
        let sizes = row().children([12u16, 16, 20, 24, 32].map(|side| {
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.))
                .child(
                    Icon::new(IconName::MindMap)
                        .with_size(px(side.into()))
                        .text_color(if side == 20 {
                            layout.colors.accent
                        } else {
                            layout.colors.text
                        }),
                )
                .child(caption(layout, side.to_string()))
        }));
        [
            Story {
                title: "显示当前颜色",
                tip: "文字颜色、突出显示、填充和轮廓图标带有单独的颜色层，选色后立即更新。",
                code: r#"AccentIcon::new(IconName::TextColor, rgb(self.ink))
    .size(px(24.))"#,
                preview: layered.into_any_element(),
                reset: |this, _, _| this.samples.marks.accent = INKS[1].rgb,
            },
            Story {
                title: "尺寸与颜色",
                tip: "工具栏默认使用 16。图标沿用文字颜色，也可以单独指定。",
                code: r#"Icon::new(IconName::MindMap)
    .with_size(px(20.))
    .text_color(colors.accent)"#,
                preview: sizes.into_any_element(),
                reset: |_, _, _| {},
            },
        ]
    }

    pub(in crate::docs) fn file_icon(&self, layout: Layout, cx: &Context<Self>) -> AnyElement {
        let file = &self.samples.marks.file;
        let name = file.read(cx).value();
        div()
            .w_full()
            .max_w(px(320.))
            .flex()
            .items_center()
            .gap(px(14.))
            .child(FileIcon::named(&name))
            .child(
                div()
                    .flex_1()
                    .child(layout.ui.input("demo-file", t("文件名"), file)),
            )
            .into_any_element()
    }

    pub(in crate::docs) fn file_variants(&self, layout: Layout) -> [Story; 2] {
        let list = [
            (t("会议纪要.ofd"), t("12 分钟前")),
            (t("第四季度预算.xlsx"), t("昨天")),
            (t("产品介绍.pptx"), t("12 月 9 日")),
        ];
        let files = div()
            .w_full()
            .max_w(px(320.))
            .flex()
            .flex_col()
            .children(list.map(|(name, time)| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .h(px(40.))
                    .child(FileIcon::named(name).width(px(20.)))
                    .child(div().flex_1().text_size(px(13.)).child(name))
                    .child(caption(layout, time))
            }));
        [
            Story {
                title: "全部类型",
                tip: "共 16 种类型，颜色和缩写与网页组件一致。无法识别的扩展名使用灰色。",
                code: r#"FileIcon::new(FileKind::Spreadsheet)
    .width(px(28.))"#,
                preview: row()
                    .gap(px(16.))
                    .children(FileKind::ALL.map(|kind| FileIcon::new(kind).width(px(28.))))
                    .into_any_element(),
                reset: |_, _, _| {},
            },
            Story {
                title: "文件列表",
                tip: "列表里使用 20 宽的图标，文件名始终完整写出。",
                code: r#"div().flex().items_center().gap(px(10.))
    .child(FileIcon::named(&file.name).width(px(20.)))
    .child(file.name.clone())"#,
                preview: files.into_any_element(),
                reset: |_, _, _| {},
            },
        ]
    }

    pub(in crate::docs) fn refresh_preview(
        &self,
        layout: Layout,
        cx: &Context<Self>,
    ) -> AnyElement {
        let busy = self.samples.marks.refreshing;
        stack()
            .child(
                div()
                    .h(px(24.))
                    .flex()
                    .items_center()
                    .when(busy, |s| {
                        s.child(Spinner::new(t("正在刷新预览"), layout.colors).show_label())
                    })
                    .when(!busy, |s| s.child(caption(layout, t("预览已更新")))),
            )
            .child(
                layout
                    .ui
                    .button(
                        "demo-refresh",
                        if busy { t("完成") } else { t("刷新预览") },
                        ButtonKind::Neutral,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.samples.marks.refreshing = !this.samples.marks.refreshing;
                        cx.notify();
                    })),
            )
            .into_any_element()
    }

    pub(in crate::docs) fn spinner_variants(
        &self,
        layout: Layout,
        cx: &Context<Self>,
    ) -> [Story; 2] {
        let busy = self.samples.marks.exporting;
        let sizes = [
            (t("小"), SpinnerSize::Small),
            (t("默认"), SpinnerSize::Medium),
            (t("大"), SpinnerSize::Large),
        ];
        let export = layout
            .ui
            .button("demo-export", t("导出"), ButtonKind::Primary)
            .icon(IconName::Download)
            .loading(busy)
            .on_click(cx.listener(|this, _, _, cx| {
                this.samples.marks.exporting = true;
                cx.notify();
            }));
        [
            Story {
                title: "三种尺寸",
                tip: "直径分别为 16、20 和 24。辅助功能会读出正在进行的操作。",
                code: r#"Spinner::new("正在加载批注", colors)
    .size(SpinnerSize::Small)"#,
                preview: row()
                    .children(sizes.map(|(name, size)| {
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                Spinner::new(fill(t("{}尺寸加载示例"), &[&name]), layout.colors)
                                    .size(size),
                            )
                            .child(caption(layout, name))
                    }))
                    .into_any_element(),
                reset: |_, _, _| {},
            },
            Story {
                title: "按钮中的加载",
                tip: "点击导出，弧线会替换原来的图标。点击重置示例恢复。",
                code: r#"ui.button("export", "导出", ButtonKind::Primary)
    .icon(IconName::Download)
    .loading(self.exporting)"#,
                preview: export.into_any_element(),
                reset: |this, _, _| this.samples.marks.exporting = false,
            },
        ]
    }

    pub(in crate::docs) fn logo(&self, layout: Layout, cx: &Context<Self>) -> AnyElement {
        let side = self.samples.marks.side;
        stack()
            .child(
                div()
                    .h(px(64.))
                    .flex()
                    .items_center()
                    .gap(px(28.))
                    .child(Logo::mark().size(px(side.into())))
                    .child(Logo::tile().size(px(side.into()))),
            )
            .child(div().flex().child(
                layout.ui.segmented(
                    "demo-logo",
                    t("标志尺寸"),
                    [24u16, 40, 64].map(|side| {
                        Choice::new(("logo", usize::from(side)), side, side.to_string())
                    }),
                    &side,
                    cx.listener(|this, side, _, cx| {
                        this.samples.marks.side = *side;
                        cx.notify();
                    }),
                ),
            ))
            .into_any_element()
    }

    pub(in crate::docs) fn logo_variants(&self, layout: Layout) -> [Story; 2] {
        let lockup = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(Logo::mark().size(px(30.)))
            .child(
                div()
                    .text_size(px(20.))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .child("QuireKit"),
            );
        let tiles = row().children([16u16, 32, 48, 64].map(|side| {
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.))
                .child(Logo::tile().size(px(side.into())))
                .child(caption(layout, side.to_string()))
        }));
        [
            Story {
                title: "标志与名称",
                tip: "用于窗口标题栏和关于页面。深色主题下标志会自动变浅。",
                code: r#"div().flex().items_center().gap(px(8.))
    .child(Logo::mark().size(px(30.)))
    .child("QuireKit")"#,
                preview: lockup.into_any_element(),
                reset: |_, _, _| {},
            },
            Story {
                title: "应用图标",
                tip: "蓝底白标在明暗主题下保持不变，圆角随尺寸缩放。",
                code: r#"div().flex().gap(px(16.))
    .children([16., 32., 48.].map(|side| Logo::tile().size(px(side))))"#,
                preview: tiles.into_any_element(),
                reset: |_, _, _| {},
            },
        ]
    }
}
