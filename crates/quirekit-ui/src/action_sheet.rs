//! Actions on one thing, as large rows at the bottom of the window.
use crate::{Controls, IconName, Tone, handler::Run};
use gpui_kit::{
    App, Div, ElementId, Role, SharedString, TestSupportExt, Window,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

/// One row of a sheet.
pub struct SheetAction {
    id: SharedString,
    label: SharedString,
    description: Option<SharedString>,
    icon: Option<IconName>,
    danger: bool,
    disabled: bool,
    run: Option<Run>,
}

impl SheetAction {
    /// An action named `label`; `run` is called when it is tapped.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        run: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
            icon: None,
            danger: false,
            disabled: false,
            run: Some(Rc::new(run)),
        }
    }

    setters! {
        /// Supporting text below the label.
        maybe description: SharedString;
        /// The icon beside the label.
        some icon: IconName;
        /// Mark an action that takes something away.
        flag danger;
        /// Show it as unavailable and ignore input.
        value disabled: bool;
    }

    /// Run this first when the action is pressed.
    pub(crate) fn before(mut self, first: impl Fn(&mut App) + 'static) -> Self {
        if let Some(run) = self.run.take() {
            self.run = Some(Rc::new(move |window, cx| {
                first(cx);
                run(window, cx);
            }));
        }
        self
    }
}

/// Actions that belong together.
#[derive(Default)]
pub struct SheetGroup {
    label: Option<SharedString>,
    actions: Vec<SheetAction>,
}

impl SheetGroup {
    /// Actions that stand together.
    pub fn new(actions: impl IntoIterator<Item = SheetAction>) -> Self {
        Self {
            label: None,
            actions: actions.into_iter().collect(),
        }
    }

    setters! {
        /// A heading above the actions.
        maybe label: SharedString;
    }
}

/// A sheet of actions. The host owns whether it is open, and closes it once
/// an action is done.
#[derive(IntoElement)]
pub struct ActionSheet {
    ui: Controls,
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    open: bool,
    close: Run,
    groups: Vec<SheetGroup>,
    busy: bool,
    error: Option<SharedString>,
}

impl Controls {
    /// Draw the sheet on every frame and change `open`, so that the keyboard
    /// returns to where it was.
    pub fn action_sheet(
        self,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        open: bool,
        close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> ActionSheet {
        ActionSheet {
            ui: self,
            id: id.into(),
            title: title.into(),
            description: None,
            open,
            close: Rc::new(close),
            groups: Vec::new(),
            busy: false,
            error: None,
        }
    }
}

impl ActionSheet {
    setters! {
        /// Text below the title.
        maybe description: SharedString;
        /// Whether an action is running. The sheet stays open and takes no other.
        value busy: bool;
        /// Say why the last action failed. It can be pressed again.
        value error: Option<SharedString>;
    }

    /// Add a group of actions.
    pub fn group(mut self, group: SheetGroup) -> Self {
        self.groups.push(group);
        self
    }

    /// Actions without a heading.
    pub fn actions(self, actions: impl IntoIterator<Item = SheetAction>) -> Self {
        self.group(SheetGroup::new(actions))
    }
}

/// One action, all of which takes the press.
fn row(ui: Controls, action: SheetAction, busy: bool) -> impl IntoElement {
    let colors = ui.colors;
    let danger = colors.tone(Tone::Danger);
    let (ink, hover, pressed) = if action.danger {
        (danger.text, danger.soft, danger.soft_hover)
    } else {
        (colors.text, colors.overlay_hover, colors.line)
    };
    let off = action.disabled;
    let ink = if off {
        colors.choice.disabled_text
    } else {
        ink
    };
    div()
        .id(action.id)
        .test_support()
        .role(Role::Button)
        .aria_label(action.label.clone())
        .when_some(action.description.clone(), |s, text| {
            s.aria_description(text)
        })
        .flex()
        .items_center()
        .gap(px(12.))
        .min_h(px(44.))
        .px(px(8.))
        .py(px(6.))
        .rounded(px(8.))
        .text_color(ink)
        .when(off, |s| s.cursor_not_allowed())
        .when(!off && !busy, |s| {
            s.tab_index(0)
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .focus_visible(move |s| s.bg(hover))
                .active(move |s| s.bg(pressed))
                .when_some(action.run, |s, run| {
                    s.on_click(move |_, window, cx| run(window, cx))
                })
        })
        .children(
            action
                .icon
                .map(|icon| Icon::new(icon).with_size(px(20.)).flex_none()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .text_size(px(14.))
                        .line_height(px(22.))
                        .font_weight(crate::MEDIUM)
                        .child(action.label),
                )
                .children(action.description.map(|text| {
                    div()
                        .text_size(px(13.))
                        .line_height(px(21.))
                        .text_color(colors.aside())
                        .child(text)
                })),
        )
}

impl RenderOnce for ActionSheet {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (ui, busy, close) = (self.ui, self.busy, self.close);
        let empty = self.groups.iter().all(|group| group.actions.is_empty());
        let groups = self.groups.into_iter().map(|group| {
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .children(group.label.map(|text| -> Div {
                    ui.note(text)
                        .px(px(8.))
                        .py(px(4.))
                        .font_weight(crate::MEDIUM)
                }))
                .children(group.actions.into_iter().map(|one| row(ui, one, busy)))
        });
        // The icons line up with the title.
        let body = div()
            .mx(px(-8.))
            .flex()
            .flex_col()
            .gap(px(16.))
            .map(|s| match empty {
                true => s.child(
                    ui.note(crate::locale().common.no_actions)
                        .py(px(24.))
                        .text_center(),
                ),
                false => s.children(groups),
            });
        let status = if busy {
            Some(
                ui.note(crate::locale().common.working)
                    .text_color(ui.colors.menu_ink())
                    .into_any_element(),
            )
        } else {
            self.error.map(|text| ui.alert_note(text))
        };
        ui.dialog(self.id, self.title, self.open, move |window, cx| {
            if !busy {
                close(window, cx);
            }
        })
        .sheet(crate::locale().common.cancel, 640., !busy)
        .when_some(self.description, |s, text| s.description(text))
        .child(body)
        .when_some(status, |s, status| s.action(div().w_full().child(status)))
    }
}
