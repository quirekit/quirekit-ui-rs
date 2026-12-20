//! Examples of surfaces that open above the page, with the state they share.
mod dialog;
mod menu;
mod popover;
mod tooltip;

use super::{Guide, Layout, Story, variants::stack};
use crate::INKS;
use crate::words::t;
use gpui_kit::{
    App, AppContext, Context, Entity, SharedString, Subscription, Window,
    component::input::{InputEvent, InputState},
    div,
    prelude::*,
    px,
};

pub(super) const FONTS: [(&str, &str); 6] = [
    ("Songti SC", "宋体"),
    ("PingFang SC", "苹方"),
    ("Kaiti SC", "楷体"),
    ("STFangsong", "仿宋"),
    ("Heiti SC", "黑体"),
    ("Georgia", "Georgia"),
];

#[derive(Clone, Copy, PartialEq)]
pub(in crate::docs) enum Panel {
    Outline,
    Comments,
    History,
}

pub(in crate::docs) struct Overlays {
    pub font: &'static str,
    pub city: Option<usize>,
    pub street: usize,
    pub points: u16,
    pub panel: Panel,
    pub section: usize,
    pub scope: usize,
    bold: bool,
    italic: bool,
    landscape: bool,
    page_number: bool,
    columns: usize,
    guide_open: bool,
    ink: u32,
    ink_open: bool,
    last: &'static str,
    ruler: bool,
    marks: bool,
    zoom: u16,
    inserted: &'static str,
    title: SharedString,
    name: Entity<InputState>,
    renaming: bool,
    confirming: bool,
    removed: bool,
    reading: bool,
    _name_change: Subscription,
}

const NAME: &str = "苏州游记";

impl Overlays {
    pub fn new(window: &mut Window, cx: &mut Context<Guide>) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx).placeholder(t("输入文档名称")));
        let change = cx.subscribe(&name, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });
        Self {
            font: FONTS[0].0,
            city: None,
            street: usize::MAX,
            points: 12,
            panel: Panel::Outline,
            section: 0,
            scope: 0,
            bold: true,
            italic: false,
            landscape: false,
            page_number: true,
            columns: 1,
            guide_open: false,
            ink: INKS[1].rgb,
            ink_open: false,
            last: t("尚未操作"),
            ruler: true,
            marks: false,
            zoom: 100,
            inserted: t("尚未插入"),
            title: t(NAME).into(),
            name,
            renaming: false,
            confirming: false,
            removed: false,
            reading: false,
            _name_change: change,
        }
    }

    pub fn reset_select(&mut self) {
        self.font = FONTS[0].0;
    }

    pub fn reset_tabs(&mut self) {
        self.panel = Panel::Outline;
    }

    pub fn reset_tooltip(&mut self) {
        (self.bold, self.italic) = (true, false);
    }

    pub fn reset_popover(&mut self) {
        (self.landscape, self.page_number, self.columns) = (false, true, 1);
    }

    pub fn reset_menu(&mut self) {
        self.last = t("尚未操作");
    }

    pub fn reset_dialog(&mut self) {
        self.title = t(NAME).into();
        self.renaming = false;
    }
}

/// Bind a command without an event payload to the example state.
fn run(
    cx: &Context<Guide>,
    change: impl Fn(&mut Guide, &mut Window, &mut Context<Guide>) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let guide = cx.weak_entity();
    move |window, cx| {
        let _ = guide.update(cx, |guide, cx| {
            change(guide, window, cx);
            cx.notify();
        });
    }
}

fn note(layout: Layout, text: impl Into<SharedString>) -> impl IntoElement {
    div()
        .text_size(px(13.))
        .text_color(layout.colors.muted)
        .child(text.into())
}
