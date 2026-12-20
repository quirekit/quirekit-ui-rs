use super::{GAP, appear};
use crate::IconName;
use crate::{Button, Controls, tool_button};
use gpui_kit::{
    Anchor, AnyElement, App, ElementId, FontWeight, SharedString, TestSupportExt, Window, base,
    div, prelude::*, px,
};
use std::rc::Rc;

type Change = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// A light panel attached to a button. It keeps the page behind it usable.
#[derive(IntoElement)]
pub struct Popover {
    ui: Controls,
    id: ElementId,
    trigger: Button,
    title: Option<SharedString>,
    description: Option<SharedString>,
    open: Option<bool>,
    change: Option<Change>,
    anchor: Anchor,
    width: f32,
    flush: bool,
    hugging: bool,
    task: bool,
    content: Vec<AnyElement>,
}

impl Controls {
    /// The trigger opens the panel. Escape or a press outside closes it and restores focus.
    pub fn popover(self, id: impl Into<ElementId>, trigger: Button) -> Popover {
        Popover {
            ui: self,
            id: id.into(),
            trigger,
            title: None,
            description: None,
            open: None,
            change: None,
            anchor: Anchor::TopLeft,
            width: 280.,
            flush: false,
            hugging: false,
            task: false,
            content: Vec::new(),
        }
    }
}

impl Popover {
    /// Show a heading together with a close button.
    pub fn title(mut self, text: impl Into<SharedString>) -> Self {
        self.title = Some(text.into());
        self
    }

    /// Text below the title.
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Let the host own visibility. Pair it with `on_open_change`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Called when it wants to open or close. The host then sets `open`.
    pub fn on_open_change(
        mut self,
        change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.change = Some(Rc::new(change));
        self
    }

    /// The corner of the panel that meets the trigger. `TopRight` suits the end of a toolbar.
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Panel width in logical pixels. A narrow window limits it further.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Be as wide as the content.
    pub(crate) fn hugging(mut self) -> Self {
        self.hugging = true;
        self
    }

    /// Set the description as a dialog does.
    pub(crate) fn task(mut self) -> Self {
        self.task = true;
        self
    }

    /// Leave out the space around the content, for content that reaches the edges.
    pub fn flush(mut self) -> Self {
        self.flush = true;
        self
    }
}

impl ParentElement for Popover {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        if self.trigger.inactive() {
            return self.trigger.into_any_element();
        }
        let width = px(self.width).min(window.viewport_size().width - px(16.));
        base::Popover::new(self.id)
            .anchor(self.anchor)
            .offset(px(GAP))
            .trigger(self.trigger)
            .when_some(self.open, |s, open| s.open(open))
            .when_some(self.change, |s, change| {
                s.on_open_change(move |open, window, cx| change(open, window, cx))
            })
            .content(move |_, _, cx| {
                let state = cx.entity();
                let heading = self.title.map(|title| {
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.))
                        .child(
                            div()
                                .min_w_0()
                                .text_size(px(16.))
                                .line_height(px(24.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(title),
                        )
                        .child(
                            tool_button(
                                "popover-close",
                                crate::locale().common.close,
                                IconName::Close,
                            )
                            .size(ui.height())
                            .mr(px(-6.))
                            .text_color(colors.menu_ink())
                            .on_click(move |_, window, cx| {
                                state.update(cx, |state, cx| state.dismiss(window, cx));
                            }),
                        )
                });
                let described = heading.is_some() || self.description.is_some();
                let summary = self.description.map(|text| {
                    div()
                        .map(|s| match self.task {
                            true => s
                                .text_size(px(13.))
                                .line_height(px(21.))
                                .text_color(colors.aside()),
                            false => s
                                .text_size(px(14.))
                                .line_height(px(22.))
                                .text_color(colors.menu_ink()),
                        })
                        .child(text)
                });
                let panel = ui
                    .overlay()
                    .id("popover-panel")
                    .test_support()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .when(!self.hugging, |s| s.w(width))
                    .when(!self.flush, |s| s.p(px(16.)))
                    .when(described, |s| {
                        s.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(if self.task { 4. } else { 6. }))
                                .children(heading)
                                .children(summary),
                        )
                    })
                    .children(self.content);
                appear(panel, "popover-enter", cx)
            })
            .into_any_element()
    }
}
