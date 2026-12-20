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

use super::{Guide, Layout, catalog::Demo, kit::Kits};
use crate::{INKS, TitleStyle};
use gpui_kit::{
    AnyElement, AppContext, Context, Entity, Subscription, Window,
    component::input::{InputEvent, InputState},
};
use quirekit_ui::ToolStyle;

const TITLE: &str = "平江路的清晨";

// States belong to their respective examples. Moving between pages never
// redirects input to the gallery's live document or resets another control.
pub(super) struct Samples {
    more: Variations,
    over: Overlays,
    pub(super) kit: Kits,
    marks: Marks,
    action: &'static str,
    zoom: u16,
    title: Entity<InputState>,
    read_only: Entity<InputState>,
    disabled: Entity<InputState>,
    field: Entity<InputState>,
    _field_change: Subscription,
    checks: [bool; 2],
    agreed: bool,
    autosave: bool,
    remind: bool,
    spacing: usize,
    align: usize,
    style: TitleStyle,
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

    pub(super) fn reset(&mut self, demo: Demo, window: &mut Window, cx: &mut Context<Guide>) {
        match demo {
            Demo::Input | Demo::Field => {
                let state = if demo == Demo::Input {
                    &self.title
                } else {
                    &self.field
                };
                state.update(cx, |input, cx| input.set_value(t(TITLE), window, cx));
            }
            Demo::Button => self.action = t("尚未操作"),
            Demo::ToolButton => self.zoom = 100,
            Demo::ToggleButton => {
                self.style.bold = true;
                self.style.underline = false;
                self.style.strike = false;
            }
            Demo::Checkbox => {
                self.checks = [true, false];
                self.agreed = false;
            }
            Demo::Switch => {
                self.autosave = true;
                self.remind = false;
            }
            Demo::RadioGroup => self.spacing = 1,
            Demo::Segmented => self.align = 1,
            Demo::Stepper => self.style.points = TitleStyle::default().points,
            Demo::IconChoices => self.style.align = TitleStyle::default().align,
            Demo::Swatches => self.style.ink = INKS[0].rgb,
            Demo::Icon => self.marks.reset_icons(window, cx),
            Demo::FileIcon => self.marks.reset_file(window, cx),
            Demo::Spinner => self.marks.reset_spinner(),
            Demo::Logo => self.marks.reset_logo(),
            Demo::Kit(_) => {}
            Demo::Select
            | Demo::Tabs
            | Demo::Tooltip
            | Demo::Popover
            | Demo::Menu
            | Demo::Dialog => self.over.reset(demo, window, cx),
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

impl Guide {
    pub(super) fn basic(&self, layout: Layout, cx: &Context<Self>) -> AnyElement {
        match self.current.demo {
            Demo::Button => self.buttons(layout, cx),
            Demo::ToolButton => self.zoom(layout, cx),
            Demo::ToggleButton => self.toggles(layout, cx),
            Demo::Input => self.inputs(layout),
            Demo::Field => self.field(layout, cx),
            Demo::Switch => self.switches(layout, cx),
            Demo::Checkbox => self.checkboxes(layout, cx),
            Demo::RadioGroup => self.radios(layout, cx),
            Demo::Segmented => self.segments(layout, cx),
            Demo::Stepper => self.stepper(layout, cx),
            Demo::IconChoices => self.alignment(layout, cx),
            Demo::Swatches => self.palette(layout, cx),
            Demo::Select => self.fonts(layout, cx),
            Demo::Tabs => self.sidebar(layout, cx),
            Demo::Tooltip => self.named_icons(layout, cx),
            Demo::Popover => self.page_options(layout, cx),
            Demo::Menu => self.document_menu(layout, cx),
            Demo::Dialog => self.rename(layout, cx),
            Demo::Icon => self.icon_catalog(layout, cx),
            Demo::FileIcon => self.file_icon(layout, cx),
            Demo::Spinner => self.refresh_preview(layout, cx),
            Demo::Logo => self.logo(layout, cx),
            Demo::Kit(sheet) => (sheet.stories)(self, layout, cx).remove(0).preview,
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

impl Guide {
    pub(super) fn stories(&self, layout: Layout, cx: &Context<Self>) -> Vec<Story> {
        if let Demo::Kit(sheet) = self.current.demo {
            return (sheet.stories)(self, layout, cx);
        }
        let basic = Story {
            title: self.current.basic_title(),
            tip: self.current.tip,
            code: self.current.code,
            preview: self.basic(layout, cx),
            reset: |this, window, cx| this.samples.reset(this.current.demo, window, cx),
        };
        let mut stories = vec![basic];
        stories.extend(self.variations(layout, cx));
        stories.extend(self.further(layout, cx));
        stories
    }
}
