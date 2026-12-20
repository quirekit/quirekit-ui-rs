use super::{super::Guide, comments::Comments, forms::Forms, selecting::Selecting};
use crate::words::t;
use gpui_kit::{
    App, AppContext, Context, Entity, ScrollHandle, SharedString, Subscription, Window,
    component::{
        carousel::CarouselState,
        input::{InputEvent, InputState, OtpState, TextareaState},
    },
};
use quirekit_ui::{
    CalendarState, DateFieldState,
    civil::{Date, date},
};
use std::collections::HashMap;

/// Values of every example by key. A missing key means that the example is untouched.
pub(in crate::docs) struct Kits {
    numbers: HashMap<&'static str, f32>,
    sets: HashMap<&'static str, Vec<usize>>,
    names: HashMap<&'static str, Vec<SharedString>>,
    pub tags: Vec<SharedString>,
    pub open: Vec<SharedString>,
    pub branch: Option<SharedString>,
    /// The files of both upload examples.
    pub files: [Vec<SharedString>; 2],
    pub tag: Entity<InputState>,
    pub name: Entity<InputState>,
    pub title: Entity<InputState>,
    /// One input per look. A shared state would draw the caret in all of them.
    pub looks: [Entity<InputState>; 3],
    pub archived: Entity<InputState>,
    pub fonts: Entity<InputState>,
    pub search: Entity<InputState>,
    pub people: Entity<InputState>,
    pub command: Entity<InputState>,
    pub memo: Entity<TextareaState>,
    pub price: Entity<InputState>,
    pub copies: Entity<InputState>,
    pub ratio: Entity<InputState>,
    pub pin: Entity<OtpState>,
    pub secret: Entity<OtpState>,
    /// A day, a range of days, a day with a time, a range of those, a time alone,
    /// and two days that cannot change.
    pub dates: [Entity<DateFieldState>; 8],
    /// An empty field that skips weekends.
    pub workday: Entity<DateFieldState>,
    pub calendar: Entity<CalendarState>,
    pub span: Entity<CalendarState>,
    /// The colors used last, newest first.
    pub recent: Vec<u32>,
    pub slides: Entity<CarouselState>,
    /// Text to select with a finger: by its handles, and by a long press.
    pub selecting: [Entity<Selecting>; 2],
    pub forms: Forms,
    pub comments: Comments,
    /// The place in the scrolled example.
    pub facts: ScrollHandle,
    _events: Vec<Subscription>,
}

pub(super) const TAGS: [&str; 2] = ["游记", "苏州"];
pub(super) const NAME: &str = "平江路的清晨";
pub(super) const TITLE: &str = "苏州两日行程";
impl Kits {
    pub(in crate::docs) fn new(window: &mut Window, cx: &mut Context<Guide>) -> Self {
        let mut field = |value: &'static str, hint: &'static str| {
            cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(value)
                    .placeholder(hint)
            })
        };
        let tag = field("", t("输入后按回车"));
        let name = field(t(NAME), t("输入标题"));
        let title = field(t(TITLE), t("输入标题"));
        let looks = [t(NAME), t("搜索文档"), t("两日行程")].map(|value| field(value, ""));
        let archived = field("", "");
        let fonts = field("", "");
        let search = field("", t("搜索城市"));
        let people = field("", t("搜索成员"));
        let command = field("", t("输入命令"));
        let price = field("128", "0");
        let ratio = field("1.5", "");
        let copies = field("2", t("份数"));
        let memo = cx.new(|cx| {
            TextareaState::new(window, cx)
                .default_value(t("清晨的河道很安静，适合慢慢走。"))
                .placeholder(t("补充说明"))
        });
        let mut events = vec![
            cx.subscribe_in(&tag, window, |guide, tag, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) && !tag.read(cx).is_composing() {
                    let word: SharedString = tag.read(cx).value().trim().to_string().into();
                    let tags = &mut guide.samples.kit.tags;
                    if !word.is_empty() && !tags.contains(&word) {
                        tags.push(word);
                    }
                    tag.update(cx, |tag, cx| tag.set_value("", window, cx));
                    cx.notify();
                }
            }),
        ];
        for query in [&search, &people, &command] {
            events.push(cx.subscribe(query, |_, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }));
        }
        Self {
            numbers: HashMap::new(),
            sets: HashMap::new(),
            names: HashMap::new(),
            tags: TAGS.map(|tag| t(tag).into()).into(),
            open: vec!["trips".into()],
            branch: Some("suzhou".into()),
            files: Default::default(),
            tag,
            name,
            title,
            looks,
            archived,
            fonts,
            search,
            people,
            command,
            memo,
            price,
            copies,
            ratio,
            pin: cx.new(|cx| OtpState::new(6, window, cx)),
            secret: cx.new(|cx| OtpState::new(4, window, cx).masked(true)),
            dates: dates(window, cx),
            workday: cx.new(|cx| {
                let weekday = |day: Date| day.weekday().to_monday_zero_offset() < 5;
                let mut state = DateFieldState::date(window, cx).allow(weekday, cx);
                state.set_value(Some(date(2026, 9, 7).at(0, 0, 0, 0)), cx);
                state
            }),
            calendar: cx.new(CalendarState::new),
            span: cx.new(CalendarState::range),
            recent: Vec::new(),
            slides: cx.new(|_| CarouselState::new(3)),
            selecting: [true, false].map(|selected| cx.new(|_| Selecting::new(selected))),
            forms: Forms::new(window, cx),
            comments: Comments::new(window, cx),
            facts: ScrollHandle::new(),
            _events: events,
        }
    }

    pub fn number(&self, key: &'static str, or: f32) -> f32 {
        self.numbers.get(key).copied().unwrap_or(or)
    }

    pub fn is(&self, key: &'static str, or: bool) -> bool {
        self.number(key, f32::from(u8::from(or))) != 0.
    }

    pub fn index(&self, key: &'static str, or: usize) -> usize {
        self.number(key, or as f32) as usize
    }

    pub fn set(&self, key: &'static str, or: &[usize]) -> Vec<usize> {
        self.sets.get(key).cloned().unwrap_or_else(|| or.to_vec())
    }

    pub fn put_set(&mut self, key: &'static str, set: &[usize]) {
        self.sets.insert(key, set.to_vec());
    }

    pub fn names(&self, key: &'static str, or: &[&'static str]) -> Vec<SharedString> {
        let or = || or.iter().map(|&name| name.into()).collect();
        self.names.get(key).cloned().unwrap_or_else(or)
    }

    pub fn put_names(&mut self, key: &'static str, names: &[SharedString]) {
        self.names.insert(key, names.to_vec());
    }

    pub fn put(&mut self, key: &'static str, value: f32) {
        self.numbers.insert(key, value);
    }

    pub fn toggle(&mut self, key: &'static str, or: &[usize], value: usize) {
        let mut set = self.set(key, or);
        match set.iter().position(|&item| item == value) {
            Some(at) => {
                set.remove(at);
            }
            None => set.push(value),
        }
        self.sets.insert(key, set);
    }

    /// Return every example whose key starts with this name to its first state.
    pub fn clear(&mut self, name: &str) {
        self.numbers.retain(|key, _| !key.starts_with(name));
        self.sets.retain(|key, _| !key.starts_with(name));
        self.names.retain(|key, _| !key.starts_with(name));
    }
}

pub(super) fn number(
    cx: &Context<Guide>,
    key: &'static str,
) -> impl Fn(&f32, &mut Window, &mut App) + 'static {
    cx.listener(move |guide, value: &f32, _, cx| {
        guide.samples.kit.put(key, *value);
        cx.notify();
    })
}

pub(super) fn flag(
    cx: &Context<Guide>,
    key: &'static str,
) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
    cx.listener(move |guide, value: &bool, _, cx| {
        guide.samples.kit.put(key, f32::from(u8::from(*value)));
        cx.notify();
    })
}

pub(super) fn index(
    cx: &Context<Guide>,
    key: &'static str,
) -> impl Fn(&usize, &mut Window, &mut App) + 'static {
    cx.listener(move |guide, value: &usize, _, cx| {
        guide.samples.kit.put(key, *value as f32);
        cx.notify();
    })
}

pub(super) fn names(
    cx: &Context<Guide>,
    key: &'static str,
) -> impl Fn(&[SharedString], &mut Window, &mut App) + 'static {
    let guide = cx.weak_entity();
    move |names, _, cx| {
        let _ = guide.update(cx, |guide, cx| {
            guide.samples.kit.put_names(key, names);
            cx.notify();
        });
    }
}

pub(super) fn toggle(
    cx: &Context<Guide>,
    key: &'static str,
    or: &'static [usize],
) -> impl Fn(&usize, &mut Window, &mut App) + 'static {
    cx.listener(move |guide, value: &usize, _, cx| {
        guide.samples.kit.toggle(key, or, *value);
        cx.notify();
    })
}

/// The fields of the date page, each with a value.
fn dates(window: &mut Window, cx: &mut Context<Guide>) -> [Entity<DateFieldState>; 8] {
    let start = date(2026, 9, 6).at(9, 30, 0, 0);
    let end = date(2026, 9, 10).at(17, 0, 0, 0);
    let mut filled = |state: fn(&mut Window, &mut Context<DateFieldState>) -> DateFieldState| {
        cx.new(|cx| {
            let mut state = state(window, cx);
            state.set_span(Some(start), Some(end), cx);
            state
        })
    };
    [
        filled(DateFieldState::date),
        filled(|window, cx| DateFieldState::date(window, cx).range(window, cx)),
        filled(DateFieldState::date_time),
        filled(|window, cx| {
            DateFieldState::date_time(window, cx)
                .range(window, cx)
                .seconds()
        }),
        filled(DateFieldState::time),
        filled(DateFieldState::date),
        filled(DateFieldState::date),
        filled(|window, cx| {
            DateFieldState::date_time(window, cx)
                .range(window, cx)
                .dual(window, cx)
        }),
    ]
}
