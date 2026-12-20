use super::{Guide, Layout, Story, note, run, stack};
use crate::words::{fill, t};
use gpui_kit::{AnyElement, Context, prelude::*};
use quirekit_ui::{ButtonKind, IconName, MenuItem};

impl Guide {
    pub(in crate::docs::examples) fn document_menu(
        &self,
        layout: Layout,
        cx: &Context<Self>,
    ) -> AnyElement {
        let choose = |label: &'static str| {
            MenuItem::new(label).on_select(run(cx, move |this, _, _| {
                this.samples.over.last = label;
            }))
        };
        let trigger = layout
            .ui
            .button("demo-menu-button", t("文档操作"), ButtonKind::Neutral)
            .caret();
        let menu = layout.ui.menu(
            "demo-menu",
            trigger,
            [
                choose(t("创建副本")).icon(IconName::Copy).shortcut("⌘D"),
                choose(t("下载")).icon(IconName::Download).shortcut("⇧⌘S"),
                MenuItem::new(t("粘贴"))
                    .icon(IconName::ClipboardPaste)
                    .shortcut("⌘V")
                    .disabled(true),
                MenuItem::separator(),
                choose(t("移到回收站")).icon(IconName::Trash).danger(),
            ],
        );
        stack()
            .child(menu)
            .child(note(
                layout,
                fill(t("上次操作　{}"), &[&self.samples.over.last]),
            ))
            .into_any_element()
    }

    pub(in crate::docs::examples) fn menu_variants(
        &self,
        layout: Layout,
        cx: &Context<Self>,
    ) -> [Story; 2] {
        let over = &self.samples.over;
        let ui = layout.ui;
        let zoom = |value: u16| {
            MenuItem::new(format!("{value}%"))
                .chosen(over.zoom == value)
                .on_select(run(cx, move |this, _, _| this.samples.over.zoom = value))
        };
        let view = ui.menu(
            "view-menu",
            ui.button("view-button", t("视图"), ButtonKind::Neutral)
                .caret(),
            [
                MenuItem::heading(t("显示")),
                MenuItem::new(t("标尺"))
                    .icon(IconName::Ruler)
                    .shortcut("⌘R")
                    .checked(over.ruler)
                    .on_select(run(cx, |this, _, _| {
                        this.samples.over.ruler = !this.samples.over.ruler;
                    })),
                MenuItem::new(t("格式标记"))
                    .checked(over.marks)
                    .on_select(run(cx, |this, _, _| {
                        this.samples.over.marks = !this.samples.over.marks;
                    })),
                MenuItem::heading(t("缩放")),
                zoom(75),
                zoom(100),
                zoom(150),
            ],
        );
        let insert = |label: &'static str| {
            MenuItem::new(label).on_select(run(cx, move |this, _, _| {
                this.samples.over.inserted = label;
            }))
        };
        let nested = ui.menu(
            "insert-menu",
            ui.button("insert-button", t("插入"), ButtonKind::Neutral)
                .caret(),
            [
                insert(t("图片")).icon(IconName::Image),
                MenuItem::submenu(
                    t("表格"),
                    [
                        insert(t("两列三行")),
                        insert(t("三列三行")),
                        MenuItem::submenu(
                            t("更多尺寸"),
                            [insert(t("四列五行")), insert(t("五列十行"))],
                        ),
                    ],
                )
                .icon(IconName::Table),
                insert(t("链接")).icon(IconName::Link).shortcut("⌘K"),
            ],
        );
        [
            Story {
                title: "分组与勾选",
                tip: "对号在行尾，图标留在左侧。checked 用于各自开关的选项，chosen 用于只能选一个的选项。",
                code: r#"ui.menu("view", trigger, [
    MenuItem::heading("显示"),
    MenuItem::new("标尺").checked(self.ruler).on_select(toggle_ruler),
    MenuItem::heading("缩放"),
    MenuItem::new("100%").chosen(self.zoom == 100).on_select(reset_zoom),
])"#,
                preview: stack()
                    .child(view)
                    .child(note(
                        layout,
                        fill(
                            t("标尺{}，格式标记{}，{}%"),
                            &[
                                &if over.ruler { t("显示") } else { t("隐藏") },
                                &if over.marks { t("显示") } else { t("隐藏") },
                                &over.zoom,
                            ],
                        ),
                    ))
                    .into_any_element(),
                reset: |g, _, _| {
                    g.samples.over.ruler = true;
                    g.samples.over.marks = false;
                    g.samples.over.zoom = 100;
                },
            },
            Story {
                title: "多级菜单",
                tip: "指针移到“表格”上展开子菜单。键盘用右键进入、左键返回。",
                code: r#"MenuItem::submenu("表格", [
    MenuItem::new("两列三行").on_select(insert_small),
    MenuItem::submenu("更多尺寸", more_sizes),
])
.icon(IconName::Table)"#,
                preview: stack()
                    .child(nested)
                    .child(note(layout, fill(t("上次插入　{}"), &[&over.inserted])))
                    .into_any_element(),
                reset: |g, _, _| g.samples.over.inserted = t("尚未插入"),
            },
        ]
    }
}
