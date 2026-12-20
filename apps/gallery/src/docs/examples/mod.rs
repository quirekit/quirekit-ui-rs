mod actions;
mod checks;
mod choosers;
mod form;
mod marks;
mod overlays;
mod tools;
mod variants;
use crate::words::t;
use marks::Marks;
use overlays::Overlays;
use variants::Variations;

use super::{Guide, Layout, kit::Kits};
use crate::TitleStyle;
use gpui_kit::{
    AnyElement, AppContext, Context, Entity, Subscription, Window,
    component::input::{InputEvent, InputState},
};
use quirekit_ui::ToolStyle;

pub(super) const TITLE: &str = "平江路的清晨";

// States belong to their respective examples. Moving between pages never
// redirects input to the gallery's live document or resets another control.
pub(super) struct Samples {
    pub(super) more: Variations,
    pub(super) over: Overlays,
    pub(super) kit: Kits,
    pub(super) marks: Marks,
    pub(super) action: &'static str,
    pub(super) zoom: u16,
    pub(super) title: Entity<InputState>,
    pub(super) read_only: Entity<InputState>,
    pub(super) disabled: Entity<InputState>,
    pub(super) field: Entity<InputState>,
    _field_change: Subscription,
    pub(super) checks: [bool; 2],
    pub(super) agreed: bool,
    pub(super) autosave: bool,
    pub(super) remind: bool,
    pub(super) spacing: usize,
    pub(super) align: usize,
    pub(super) style: TitleStyle,
}

impl Samples {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Guide>) -> Self {
        let mut input = |text: &'static str| {
            cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(text)
                    .placeholder(t("输入文档标题"))
            })
        };
        let title = input(t(TITLE));
        let read_only = input(t("城市漫步"));
        let disabled = input(t("未开放编辑"));
        let field = input(t(TITLE));
        let change = cx.subscribe(&field, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });
        Self {
            more: Variations::new(window, cx),
            over: Overlays::new(window, cx),
            kit: Kits::new(window, cx),
            marks: Marks::new(window, cx),
            title,
            read_only,
            disabled,
            field,
            _field_change: change,
            action: t("尚未操作"),
            zoom: 100,
            checks: [true, false],
            agreed: false,
            autosave: true,
            remind: false,
            spacing: 1,
            align: 1,
            style: TitleStyle::default(),
        }
    }
}

impl Layout {
    pub(in crate::docs) fn tools(self) -> ToolStyle {
        if self.narrow {
            ToolStyle::touch(self.colors)
        } else {
            self.colors.into()
        }
    }
}

/// Each example owns a reset operation and a code fragment for the preview beside it.
pub struct Story {
    pub title: &'static str,
    pub tip: &'static str,
    pub code: &'static str,
    pub preview: AnyElement,
    pub reset: fn(&mut Guide, &mut Window, &mut Context<Guide>),
}
