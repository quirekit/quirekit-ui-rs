use super::{
    Guide, Layout,
    catalog::{Entry, entries, groups},
};
use crate::words::t;
use gpui_kit::{
    App, Context, FontWeight, ScrollHandle, Subscription, WeakEntity, Window,
    base::TestSupportExt as _,
    component::{
        button::{Button, ButtonVariants},
        input::{InputEvent, InputState},
    },
    div,
    prelude::*,
    px,
};
use quirekit_ui::{Colors, IconName, tool_button};

/// The component list renders as its own view, so motion on a page does not lay out every entry again.
pub(super) struct Directory {
    pub(super) search: gpui_kit::Entity<InputState>,
    query: String,
    list_scroll: ScrollHandle,
    current: &'static Entry,
    guide: WeakEntity<Guide>,
    _search_events: Subscription,
}

fn hint(cx: &App) -> &'static str {
    if cx.platform_info().is_mac() {
        t("搜索组件　⌘K")
    } else {
        t("搜索组件　Ctrl K")
    }
}

impl Directory {
    pub(super) fn new(
        current: &'static Entry,
        guide: WeakEntity<Guide>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(hint(cx)));
        let events = cx.subscribe_in(
            &search,
            window,
            |this, search, event, window, cx| match event {
                InputEvent::Change => {
                    this.query = search.read(cx).value().trim().to_ascii_lowercase();
                    this.list_scroll.set_offset(Default::default());
                    cx.notify();
                }
                InputEvent::PressEnter { .. } if !search.read(cx).is_composing() => {
                    if let Some(entry) = entries(cx).find(|entry| entry.matches(&this.query)) {
                        this.pick(entry, window, cx);
                    }
                }
                _ => {}
            },
        );
        Self {
            search,
            query: String::new(),
            list_scroll: ScrollHandle::new(),
            current,
            guide,
            _search_events: events,
        }
    }

    pub(super) fn relabel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.update(cx, |search, cx| {
            search.set_placeholder(hint(cx), window, cx)
        });
        cx.notify();
    }

    /// Mark an entry that was opened from elsewhere, and bring it into view.
    pub(super) fn reveal(&mut self, entry: &'static Entry, cx: &mut Context<Self>) {
        self.current = entry;
        // The title of a group is a line of its own.
        let mut lines = groups(cx).flat_map(|(_, parts)| {
            std::iter::once(None).chain(parts.iter().copied().flatten().map(Some))
        });
        if let Some(line) = lines.position(|it| it.is_some_and(|it| it.name == entry.name)) {
            self.list_scroll.scroll_to_item(line);
        }
    }

    /// Mark the entry here, then open it in the guide, which must not update this view again.
    fn pick(&mut self, entry: &'static Entry, window: &mut Window, cx: &mut Context<Self>) {
        self.current = entry;
        cx.notify();
        self.guide
            .update(cx, |guide, cx| guide.select(entry, window, cx))
            .ok();
    }

    pub(super) fn has_query(&self) -> bool {
        !self.query.is_empty()
    }
}

impl Guide {
    pub(super) fn directory_button(&self, cx: &Context<Self>) -> quirekit_ui::Button {
        let label = if self.show_list {
            t("返回组件")
        } else {
            t("组件目录")
        };
        tool_button(
            "directory",
            label,
            if self.show_list {
                IconName::ChevronLeft
            } else {
                IconName::DocumentOutline
            },
        )
        .label(label)
        .h(px(44.))
        .mx(px(12.))
        .on_click(cx.listener(|this, _, window, cx| {
            this.show_list = !this.show_list;
            this.focus.focus(window, cx);
            cx.notify();
        }))
    }
}

impl Directory {
    fn navigation(
        &self,
        layout: Layout,
        dense: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let Layout { colors, ui, .. } = layout;
        let mut list = div()
            .id("guide-list")
            .test_support()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.list_scroll)
            .px(px(12.))
            .pb(px(18.));
        let mut any = false;
        for &(title, parts) in groups(cx) {
            let mut matches = parts
                .iter()
                .copied()
                .flatten()
                .filter(|item| item.matches(&self.query))
                .peekable();
            if matches.peek().is_none() {
                continue;
            }
            any = true;
            list = list
                .child(
                    div()
                        .pt(px(if dense { 8. } else { 14. }))
                        .pb(px(if dense { 4. } else { 6. }))
                        .px(px(10.))
                        .font_weight(quirekit_ui::MEDIUM)
                        .text_size(px(12.))
                        .text_color(colors.muted)
                        .child(t(title)),
                )
                .children(matches.map(|item| self.item(item, layout, dense, cx)));
        }
        div()
            .flex()
            .flex_col()
            .min_h_0()
            .bg(colors.workspace)
            .size_full()
            .child(
                div().flex_none().pt(px(16.)).px(px(16.)).pb(px(4.)).child(
                    ui.input("docs-search", t("搜索组件"), &self.search)
                        .clearable(true),
                ),
            )
            .child(list.when(!any, |list| {
                list.child(
                    div()
                        .p(px(12.))
                        .text_color(colors.muted)
                        .text_size(px(13.))
                        .child(t("没有匹配的组件"))
                        .child(
                            div().mt(px(8.)).child(
                                ui.button(
                                    "clear-query",
                                    t("显示全部"),
                                    quirekit_ui::ButtonKind::Ghost,
                                )
                                .on_click(cx.listener(
                                    |this, _, window, cx| {
                                        this.search.update(cx, |s, cx| s.set_value("", window, cx));
                                    },
                                )),
                            ),
                        ),
                )
            }))
    }

    fn item(
        &self,
        entry: &'static Entry,
        layout: Layout,
        dense: bool,
        cx: &Context<Self>,
    ) -> Button {
        let colors = layout.colors;
        let selected = self.current.name == entry.name;
        Button::new(entry.name)
            .ghost()
            .cursor_pointer()
            .tab_stop(true)
            .toggled(selected)
            .accessibility_label(format!("{} {}", entry.name, t(entry.label)))
            .w_full()
            .h(px(if layout.narrow {
                44.
            } else if dense {
                28.
            } else {
                32.
            }))
            .px(px(10.))
            .rounded(px(6.))
            .when(selected, |b| b.bg(colors.selected))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .text_size(px(if layout.narrow { 14. } else { 13. }))
                    .text_color(if selected { colors.accent } else { colors.text })
                    .when(selected, |s| s.font_weight(FontWeight::SEMIBOLD))
                    .child(entry.name)
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(if selected {
                                colors.accent
                            } else {
                                colors.muted
                            })
                            .child(t(entry.label)),
                    ),
            )
            .on_click(cx.listener(move |this, _, window, cx| this.pick(entry, window, cx)))
    }
}

#[cfg(test)]
thread_local! {
    pub(super) static RENDERS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl Render for Directory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(test)]
        RENDERS.with(|count| count.set(count.get() + 1));
        let bounds = window.fully_visible_bounds().size;
        let narrow = gpui_kit::is_mobile() || bounds.width < px(720.);
        let layout = Layout::new(Colors::current(cx), narrow);
        self.navigation(layout, !narrow && bounds.height < px(636.), cx)
    }
}
