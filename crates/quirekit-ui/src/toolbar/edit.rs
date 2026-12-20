//! The bar above the keyboard of a phone or a tablet, and the panels that take
//! the keyboard's place.
use super::{bar::toolbar, tools::action_button};
use crate::{
    ActionSheet, Controls, IconName, SheetAction, ToolStyle,
    handler::{Handler, Run},
};
use gpui_kit::{
    AnyElement, App, Div, ElementId, Role, SharedString, TestSupportExt, Window, div, prelude::*,
    px,
};
use std::rc::Rc;

/// Height of the bar, and of one row of a panel.
const BAR: f32 = 48.;
const ROW: f32 = 40.;
const GAP: f32 = 6.;
/// Space around the rows of a panel.
const PAD: f32 = 12.;
/// Below this height of the window a panel has one row less.
const SHORT: f32 = 560.;

/// What a bar asks of the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditRequest {
    /// Open the panel of this entry, or none.
    Panel(Option<SharedString>),
    /// Show or hide the keyboard, through the host's own input.
    Keyboard(bool),
}

/// One button of the bar: it opens a panel, or runs a command.
pub struct EditEntry {
    id: SharedString,
    label: SharedString,
    icon: IconName,
    disabled: bool,
    in_more: bool,
    panel: Option<Vec<AnyElement>>,
    run: Option<Run>,
}

impl EditEntry {
    /// An entry that does nothing until it gets a panel or a command.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: IconName,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
            disabled: false,
            in_more: false,
            panel: None,
            run: None,
        }
    }

    setters! {
        /// Show it as unavailable and ignore input.
        value disabled: bool;
        /// Stand in the menu at the end of the bar.
        flag in_more;
    }

    /// Open these tools in place of the keyboard. Make them with
    /// `ToolStyle::compact_touch`.
    pub fn panel(mut self, tools: impl IntoIterator<Item = impl IntoElement>) -> Self {
        let tools = tools.into_iter().map(IntoElement::into_any_element);
        self.panel = Some(tools.collect());
        self
    }

    /// Run a command in place of opening a panel.
    pub fn on_select(mut self, run: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.run = Some(Rc::new(run));
        self
    }
}

/// Entries spread over the width, between a button for the keyboard and a
/// menu. All panels are equally high, so the bar stays where it is.
#[derive(IntoElement)]
pub struct EditBar {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    keyboard: bool,
    open: Option<SharedString>,
    entries: Vec<EditEntry>,
    more: Vec<SheetAction>,
    on: Handler<EditRequest>,
}

impl Controls {
    /// A bar over the screen keyboard. `on` receives what it asks for.
    pub fn edit_bar(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        entries: impl IntoIterator<Item = EditEntry>,
        on: impl Fn(&EditRequest, &mut Window, &mut App) + 'static,
    ) -> EditBar {
        EditBar {
            ui: self,
            id: id.into(),
            label: label.into(),
            keyboard: false,
            open: None,
            entries: entries.into_iter().collect(),
            more: Vec::new(),
            on: Rc::new(on),
        }
    }
}

impl EditBar {
    setters! {
        /// Whether the keyboard shows. When it comes up, the open panel closes.
        value keyboard: bool;
        /// The entry whose panel is open.
        value open: Option<SharedString>;
    }

    /// Add actions to the sheet that the last button opens, below the entries
    /// that stand there.
    pub fn more(mut self, items: impl IntoIterator<Item = SheetAction>) -> Self {
        self.more.extend(items);
        self
    }
}

/// A button in the middle of its 44 pixel target, all of which takes the press.
fn target(button: crate::Button, run: Option<Run>) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(44.))
        .child(match run {
            Some(run) => button.on_click(move |_, window, cx| run(window, cx)),
            None => button,
        })
}

impl RenderOnce for EditBar {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        let style = ToolStyle::compact_touch(colors);
        let on = self.on.clone();
        let open = self.open.clone().filter(|open| {
            let mut entries = self.entries.iter();
            entries.any(|entry| entry.id == *open && entry.panel.is_some())
        });
        let shown = window.use_keyed_state((self.id.clone(), "keyboard"), cx, |_, _| self.keyboard);
        if *shown.read(cx) != self.keyboard {
            shown.update(cx, |shown, _| *shown = self.keyboard);
            if self.keyboard && open.is_some() {
                let on = on.clone();
                window.defer(cx, move |window, cx| {
                    on(&EditRequest::Panel(None), window, cx);
                });
            }
        }
        let panel = open.as_ref().and_then(|open| {
            let entry = self.entries.iter_mut().find(|entry| entry.id == *open)?;
            Some((entry.label.clone(), entry.panel.take()?))
        });
        let (closes, shows) = (open.is_some(), open.is_some() || !self.keyboard);
        let ask = on.clone();
        let keyboard = action_button(
            "edit-keyboard",
            if self.keyboard {
                crate::locale().toolbar.hide_keyboard
            } else {
                crate::locale().toolbar.keyboard
            },
            IconName::Keyboard,
            style,
        );
        let keyboard = target(
            keyboard,
            Some(Rc::new(move |window, cx| {
                if closes {
                    ask(&EditRequest::Panel(None), window, cx);
                }
                ask(&EditRequest::Keyboard(shows), window, cx);
            })),
        );
        let mut buttons = vec![keyboard.into_any_element()];
        let mut rest = Vec::new();
        for entry in self.entries {
            let active = open.as_ref() == Some(&entry.id);
            // The open panel was taken out above.
            let run = match entry.panel.is_some() || active {
                true => {
                    let (on, id) = (on.clone(), entry.id.clone());
                    let next = (!active).then_some(id);
                    Some(Rc::new(move |window: &mut Window, cx: &mut App| {
                        on(&EditRequest::Panel(next.clone()), window, cx);
                        on(&EditRequest::Keyboard(next.is_none()), window, cx);
                    }) as Run)
                }
                false => entry.run,
            };
            if entry.in_more {
                let action = SheetAction::new(entry.id, entry.label, move |window, cx| {
                    if let Some(run) = &run {
                        run(window, cx);
                    }
                });
                rest.push(action.icon(entry.icon).disabled(entry.disabled));
                continue;
            }
            let button = action_button(entry.id, entry.label, entry.icon, style)
                .toggled(active)
                .disabled(entry.disabled);
            buttons.push(target(button, run).into_any_element());
        }
        let opened = window.use_keyed_state((self.id.clone(), "more"), cx, |_, _| false);
        let more_open = *opened.read(cx);
        let set = move |open: bool, cx: &mut App| {
            opened.update(cx, |opened, cx| {
                *opened = open;
                cx.notify();
            });
        };
        let groups = [rest, self.more].map(|actions| {
            let close = set.clone();
            let actions = actions.into_iter().map(move |action| {
                let close = close.clone();
                action.before(move |cx| close(false, cx))
            });
            actions.collect::<Vec<_>>()
        });
        let sheet = groups.iter().any(|group| !group.is_empty()).then(|| {
            let open = set.clone();
            let button = action_button(
                "edit-more",
                crate::locale().common.more,
                IconName::MoreHorizontal,
                style,
            );
            buttons.push(
                target(button, Some(Rc::new(move |_, cx| open(true, cx)))).into_any_element(),
            );
            let sheet = ui.action_sheet(
                (self.id.clone(), "sheet"),
                crate::locale().common.more,
                more_open,
                move |_, cx| set(false, cx),
            );
            let groups = groups.into_iter().filter(|group| !group.is_empty());
            groups.fold(sheet, ActionSheet::actions)
        });
        let rows = if window.viewport_size().height < px(SHORT) {
            3.
        } else {
            4.
        };
        let key = self.id.clone();
        div()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(self.label.clone())
            .flex()
            .flex_col()
            .w_full()
            .border_t_1()
            .border_color(colors.rule())
            .bg(colors.overlay)
            .child(
                div().h(px(BAR)).px(px(4.)).flex().items_center().child(
                    toolbar((key.clone(), "bar"), self.label, style)
                        .edges()
                        .children(buttons),
                ),
            )
            .children(panel.map(|(label, tools)| {
                let height = rows * ROW + (rows - 1.) * GAP + 2. * PAD;
                let panel = open.unwrap_or_default();
                div()
                    .id(SharedString::from(format!("edit-panel-{panel}")))
                    .test_support()
                    .h(px(height))
                    .p(px(PAD))
                    .border_t_1()
                    .border_color(colors.rule())
                    .overflow_y_scroll()
                    .child(toolbar((key, panel), label, style).spread().children(tools))
            }))
            .children(sheet)
    }
}
