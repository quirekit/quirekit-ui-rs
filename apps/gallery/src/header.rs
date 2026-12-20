use crate::words::{is_english, t};
use crate::{Gallery, TitleStyle, controls::divider};
use gpui_kit::{
    Context, FontWeight,
    component::{ActiveTheme, Theme, ThemeMode},
    div,
    prelude::*,
    px,
};
use quirekit_ui::{Colors, IconName, Logo, ToolStyle, apply_theme, tool_button};

impl Gallery {
    pub(super) fn header(
        &self,
        colors: Colors,
        compact: bool,
        tight: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let target = ToolStyle::touch(colors).target();
        let editing = self.draft.is_some();
        let reading = self.reading;
        let section = if reading {
            t("组件文档")
        } else if editing {
            t("版式设置")
        } else {
            t("标题排版")
        };
        let (next, label, icon) = if cx.theme().is_dark() {
            (ThemeMode::Light, t("切换到浅色"), IconName::Sun)
        } else {
            (ThemeMode::Dark, t("切换到深色"), IconName::Moon)
        };
        let brand = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .min_w_0()
            .child(Logo::mark().size(px(28.)))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    // Five buttons leave no room for the name.
                    .when(tight && !editing && !reading, |name| name.hidden())
                    .text_size(px(17.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(if compact && (editing || reading) {
                        section
                    } else if compact {
                        "QuireKit"
                    } else {
                        "QuireKit UI"
                    }),
            )
            .when(!compact, |v| {
                v.child(divider(colors))
                    .child(div().text_color(colors.muted).child(section))
            });
        let actions = div()
            .flex()
            .items_center()
            .flex_none()
            .gap(px(if compact { 2. } else { 10. }))
            .when(reading, |row| {
                row.child(
                    tool_button("back-gallery", t("返回排版示例"), IconName::ArrowLeft)
                        .map(|b| {
                            if compact {
                                b.size(target)
                            } else {
                                b.label(t("排版示例"))
                            }
                        })
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.reading = false;
                            this.docs_focus.focus(window, cx);
                            cx.notify();
                        })),
                )
            })
            .when(!editing && !reading, |row| {
                row.child(
                    tool_button("docs", t("组件文档"), IconName::BookOpen)
                        .map(|b| {
                            if compact {
                                b.size(target)
                            } else {
                                b.label(t("组件文档"))
                            }
                        })
                        .track_focus(&self.docs_focus)
                        .on_click(cx.listener(|this, _, window, cx| this.open_guide(window, cx))),
                )
                .child(
                    tool_button("settings", t("版式设置"), IconName::SlidersHorizontal)
                        .map(|button| {
                            if compact {
                                button.size(target)
                            } else {
                                button.label(t("版式设置"))
                            }
                        })
                        .track_focus(&self.settings_focus)
                        .on_click(
                            cx.listener(|this, _, window, cx| this.start_settings(window, cx)),
                        ),
                )
                .child(
                    tool_button("reset", t("重置样式"), IconName::RotateCcw)
                        .map(|button| {
                            if compact {
                                button.size(target)
                            } else {
                                button.label(t("重置样式"))
                            }
                        })
                        .disabled(self.style == TitleStyle::default())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.restyle(cx, |style| *style = TitleStyle::default());
                        })),
                )
                .when(!compact, |row| row.child(divider(colors)))
            })
            .child(
                // Names the other language in that language.
                tool_button(
                    "language",
                    if is_english() { "中文" } else { "English" },
                    IconName::Languages,
                )
                .when(compact, |button| button.size(target))
                .on_click(cx.listener(|this, _, window, cx| this.switch_language(window, cx))),
            )
            .child(
                tool_button("appearance", label, icon)
                    .when(compact, |button| button.size(target))
                    .on_click(move |_, window, cx| {
                        Theme::change(next, Some(window), cx);
                        apply_theme(cx);
                    }),
            );
        div()
            .flex()
            .items_center()
            .justify_between()
            .flex_none()
            .h(px(if compact { 56. } else { 62. }))
            .px(px(if compact { 12. } else { 24. }))
            .bg(colors.surface)
            .child(brand)
            .child(actions)
    }
}
