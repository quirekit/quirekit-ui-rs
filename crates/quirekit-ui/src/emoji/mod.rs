//! A panel of emoji, in groups and with a search box.
mod catalog;

use crate::locale::{Named, NamedKind};
use crate::{Controls, IconName, handler::Handler, toggle_button};
use catalog::{Emoji, GROUPS};
use gpui_kit::{
    App, ElementId, Entity, FontWeight, Role, ScrollHandle, SharedString, TestSupportExt, Window,
    component::{input::InputState, scroll::ScrollableElement},
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

const COLUMNS: usize = 10;
const WIDTH: f32 = 384.;
/// Height the groups scroll in.
const HEIGHT: f32 = 288.;
const CELL: f32 = 32.;
const GAP: f32 = 3.5;
const COMMON: [&str; 10] = ["💡", "⭐", "📌", "🚫", "✅", "❌", "❗", "📅", "🎉", "📣"];

/// Chooses an emoji. Place it inside a flush popover. Typing searches as soon as it appears.
#[derive(IntoElement)]
pub struct EmojiPicker {
    ui: Controls,
    id: ElementId,
    recent: Vec<SharedString>,
    choose: Handler<SharedString>,
}

impl Controls {
    /// The callback receives the emoji itself. The host closes the surface around it.
    pub fn emoji_picker(
        self,
        id: impl Into<ElementId>,
        choose: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> EmojiPicker {
        EmojiPicker {
            ui: self,
            id: id.into(),
            recent: Vec::new(),
            choose: Rc::new(choose),
        }
    }
}

impl EmojiPicker {
    /// The emoji used last, newest first. The host keeps them.
    pub fn recent(mut self, recent: impl IntoIterator<Item = SharedString>) -> Self {
        self.recent = recent.into_iter().collect();
        self
    }
}

struct State {
    query: Entity<InputState>,
    /// The group and the emoji the arrow keys are on.
    active: Option<(usize, usize)>,
    typed: SharedString,
    scroll: ScrollHandle,
}

struct Section {
    name: &'static str,
    icon: IconName,
    emoji: Vec<&'static Emoji>,
}

fn all() -> impl Iterator<Item = &'static Emoji> {
    GROUPS.iter().flat_map(|group| group.emoji)
}

/// What an entry of the catalog is called in the language in use.
fn name(
    kind: NamedKind,
    &(key, chinese, english): &(&'static str, &'static str, &'static str),
) -> &'static str {
    (crate::locale().name)(&Named {
        kind,
        key,
        chinese,
        english,
    })
}

/// The groups to show, or one with what a search finds.
fn sections(query: &str, recent: &[SharedString]) -> Vec<Section> {
    let pick = |wanted: &str| all().find(|emoji| emoji.0 == wanted);
    let words = query.to_lowercase();
    let words: Vec<_> = words.split_whitespace().collect();
    let mut sections = Vec::new();
    if !words.is_empty() {
        let hit = |emoji: &&Emoji| {
            let (sign, chinese, english) = **emoji;
            let own = name(NamedKind::Emoji, emoji).to_lowercase();
            let names = [sign, chinese, english, &own];
            words
                .iter()
                .all(|word| names.iter().any(|text| text.contains(word)))
        };
        sections.push(Section {
            name: crate::locale().emoji.results,
            icon: IconName::Search,
            emoji: all().filter(hit).collect(),
        });
        return sections;
    }
    sections.push(Section {
        name: crate::locale().emoji.common,
        icon: IconName::Bookmark,
        emoji: COMMON.into_iter().filter_map(pick).collect(),
    });
    sections.push(Section {
        name: crate::locale().emoji.recent,
        icon: IconName::History,
        emoji: recent.iter().filter_map(|sign| pick(sign)).collect(),
    });
    sections.extend(GROUPS.iter().map(|group| Section {
        name: name(NamedKind::EmojiGroup, &group.name),
        icon: group.icon,
        emoji: group.emoji.iter().collect(),
    }));
    sections.retain(|section| !section.emoji.is_empty());
    sections
}

/// The next emoji for a key. Up and down keep the column and go on in the next group.
fn walk(sizes: &[usize], from: Option<(usize, usize)>, key: &str) -> Option<(usize, usize)> {
    let Some((group, at)) = from else {
        return (!sizes.is_empty()).then_some((0, 0));
    };
    let size = *sizes.get(group)?;
    let column = at % COLUMNS;
    let next = match key {
        "right" if at + 1 < size => (group, at + 1),
        "right" if group + 1 < sizes.len() => (group + 1, 0),
        "left" if at > 0 => (group, at - 1),
        "left" if group > 0 => (group - 1, sizes[group - 1] - 1),
        "down" if at / COLUMNS < (size - 1) / COLUMNS => (group, (at + COLUMNS).min(size - 1)),
        "down" if group + 1 < sizes.len() => (group + 1, column.min(sizes[group + 1] - 1)),
        "up" if at >= COLUMNS => (group, at - COLUMNS),
        "up" if group > 0 => {
            let last = sizes[group - 1] - 1;
            (group - 1, (last / COLUMNS * COLUMNS + column).min(last))
        }
        _ => (group, at),
    };
    Some(next)
}

impl RenderOnce for EmojiPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        let state = window.use_keyed_state((self.id.clone(), "emoji"), cx, |window, cx| {
            let query = cx.new(|cx| crate::locale::field(|words| words.emoji.search, window, cx));
            let search = query.clone();
            // The surface around it focuses itself first.
            window.defer(cx, move |window, cx| {
                search.update(cx, |query, cx| query.focus(window, cx));
            });
            State {
                query,
                active: None,
                typed: SharedString::default(),
                scroll: ScrollHandle::new(),
            }
        });
        let query = state.read(cx).query.clone();
        let typed = query.read(cx).value();
        let searching = !typed.trim().is_empty();
        // Enter always has a target while searching.
        if state.read(cx).typed != typed {
            state.update(cx, |state, _| {
                state.typed = typed.clone();
                state.active = searching.then_some((0, 0));
                state.scroll.scroll_to_top_of_item(0);
            });
        }
        let sections = sections(&typed, &self.recent);
        let (active, scroll) = (state.read(cx).active, state.read(cx).scroll.clone());
        let none = sections.is_empty() || sections[0].emoji.is_empty();
        let shown = (0..sections.len())
            .rev()
            .find(|&at| {
                scroll.bounds_for_item(at).is_some_and(|bounds| {
                    bounds.top() + scroll.offset().y <= scroll.bounds().top() + px(1.)
                })
            })
            .unwrap_or(0);
        // The last groups can be too short to reach the top.
        let end = scroll.max_offset().y;
        let shown = match end > px(0.) && -scroll.offset().y >= end - px(1.) {
            true => sections.len() - 1,
            false => shown,
        };
        let sizes: Vec<_> = sections.iter().map(|section| section.emoji.len()).collect();
        let signs: Vec<Vec<&'static str>> = sections
            .iter()
            .map(|section| section.emoji.iter().map(|emoji| emoji.0).collect())
            .collect();
        let groups = sections.iter().enumerate().map(|(group, section)| {
            let cells = section.emoji.iter().enumerate().map(|(at, emoji)| {
                let sign = emoji.0;
                let choose = self.choose.clone();
                div()
                    .id(("emoji", at))
                    .test_support()
                    .role(Role::Button)
                    .aria_label(name(NamedKind::Emoji, emoji))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(CELL))
                    .rounded(px(4.))
                    .text_size(px(24.))
                    .line_height(px(CELL))
                    .cursor_pointer()
                    .hover(|s| s.bg(colors.overlay_hover))
                    .when(active == Some((group, at)), |s| {
                        s.bg(colors.overlay_hover).shadow(colors.inner_ring())
                    })
                    .on_click(move |_, window, cx| choose(&sign.into(), window, cx))
                    .child(sign)
            });
            div()
                .id(("group", group))
                .flex_none()
                .pb(px(if group + 1 < sections.len() { 24. } else { 6. }))
                .child(
                    div()
                        .py(px(6.))
                        .text_size(px(13.))
                        .line_height(px(21.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(section.name),
                )
                .child(div().flex().flex_wrap().gap(px(GAP)).children(cells))
        });
        let groups: Vec<_> = groups.collect();
        let jumps = sections.iter().enumerate().map(|(group, section)| {
            let state = state.clone();
            toggle_button(
                ("jump", group),
                section.name,
                section.icon,
                group == shown,
                colors,
            )
            .on_click(move |_, _, cx| {
                state.update(cx, |state, cx| {
                    state.scroll.scroll_to_top_of_item(group);
                    cx.notify();
                });
            })
        });
        let jumps: Vec<_> = jumps.collect();
        let (choose, keyed) = (self.choose.clone(), state.clone());
        let typed = query.clone();
        div()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(crate::locale().emoji.label)
            .w(px(WIDTH))
            .flex()
            .flex_col()
            .text_color(colors.text)
            .on_key_down(move |event, window, cx| {
                // The keys choose among the candidates of the input method.
                if typed.read(cx).is_composing() {
                    return;
                }
                let key = event.keystroke.key.as_str();
                match key {
                    "up" | "down" | "left" | "right" => {
                        keyed.update(cx, |state, cx| {
                            state.active = walk(&sizes, state.active, key);
                            if let Some((group, at)) = state.active {
                                reveal(&state.scroll, group, at);
                            }
                            cx.notify();
                        });
                    }
                    "enter" => {
                        let Some(sign) = keyed
                            .read(cx)
                            .active
                            .and_then(|(group, at)| signs.get(group)?.get(at))
                        else {
                            return;
                        };
                        choose(&(*sign).into(), window, cx);
                    }
                    _ => return,
                }
                cx.stop_propagation();
            })
            .child(
                div().px(px(16.)).pt(px(16.)).pb(px(6.)).child(
                    ui.input("query", crate::locale().emoji.search, &query)
                        .icon(IconName::Search),
                ),
            )
            .child(
                div()
                    .relative()
                    .child(
                        div()
                            .id("groups")
                            .flex()
                            .flex_col()
                            .h(px(HEIGHT))
                            .px(px(16.))
                            .overflow_y_scroll()
                            .track_scroll(&scroll)
                            .children(groups)
                            .when(none, |s| {
                                s.child(
                                    ui.note(crate::locale().emoji.empty)
                                        .py(px(16.))
                                        .text_center(),
                                )
                            }),
                    )
                    .vertical_scrollbar(&scroll),
            )
            .when(!searching, |s| {
                s.child(
                    div()
                        .flex()
                        .justify_center()
                        .gap(px(6.))
                        .px(px(6.))
                        .py(px(4.))
                        .border_t_1()
                        .border_color(colors.rule())
                        .children(jumps),
                )
            })
    }
}

/// Scroll just far enough to see one emoji.
fn reveal(scroll: &ScrollHandle, group: usize, at: usize) {
    let Some(bounds) = scroll.bounds_for_item(group) else {
        return;
    };
    let view = scroll.bounds();
    let top = bounds.top() - view.top() + px(33. + (at / COLUMNS) as f32 * (CELL + GAP));
    let bottom = top + px(CELL);
    let mut offset = scroll.offset();
    if top + offset.y < px(0.) {
        offset.y = -top;
    } else if bottom + offset.y > view.size.height {
        offset.y = view.size.height - bottom;
    }
    scroll.set_offset(offset);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_finds_chinese_and_english_names() {
        let found = |query: &str| {
            let sections = sections(query, &[]);
            sections[0].emoji.iter().map(|it| it.0).collect::<Vec<_>>()
        };
        assert_eq!(found("火箭"), ["🚀"]);
        assert!(found("Rocket").contains(&"🚀"));
        assert!(found("没有这个").is_empty());
    }

    #[test]
    fn recent_emoji_have_their_group_only_when_there_are_some() {
        let names = |recent: &[SharedString]| -> Vec<_> {
            sections("", recent)
                .iter()
                .map(|it| it.name)
                .take(3)
                .collect()
        };
        assert_eq!(names(&[]), ["常用", "表情与人物", "动物与自然"]);
        assert_eq!(names(&["🚀".into()])[1], "最近使用");
    }

    #[test]
    fn arrows_keep_the_column_across_groups() {
        let sizes = [10, 23];
        assert_eq!(walk(&sizes, None, "down"), Some((0, 0)));
        assert_eq!(walk(&sizes, Some((0, 4)), "down"), Some((1, 4)));
        assert_eq!(walk(&sizes, Some((1, 14)), "down"), Some((1, 22)));
        assert_eq!(walk(&sizes, Some((1, 4)), "up"), Some((0, 4)));
        assert_eq!(walk(&sizes, Some((1, 0)), "left"), Some((0, 9)));
        assert_eq!(walk(&sizes, Some((1, 22)), "right"), Some((1, 22)));
    }
}
