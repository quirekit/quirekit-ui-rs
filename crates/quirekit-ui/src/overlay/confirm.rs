use super::{GAP, appear};
use crate::handler::Run;
use crate::{Button, ButtonKind, Controls, Tone};
use gpui_kit::{
    Anchor, App, ElementId, FontWeight, SharedString, TestSupportExt, Window, base,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

/// A short question beside the button that asks it. It suits an action with a small effect.
#[derive(IntoElement)]
pub struct Confirm {
    ui: Controls,
    id: ElementId,
    trigger: Button,
    title: SharedString,
    description: Option<SharedString>,
    action: SharedString,
    tone: Tone,
    anchor: Anchor,
    run: Run,
}

impl Controls {
    /// Ask next to `trigger` before `run` is called.
    pub fn confirm(
        self,
        id: impl Into<ElementId>,
        trigger: Button,
        title: impl Into<SharedString>,
        run: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Confirm {
        Confirm {
            ui: self,
            id: id.into(),
            trigger,
            title: title.into(),
            description: None,
            action: crate::locale().common.confirm.into(),
            tone: Tone::Primary,
            anchor: Anchor::TopLeft,
            run: Rc::new(run),
        }
    }
}

impl Confirm {
    setters! {
        /// Supporting text below the label.
        maybe description: SharedString;
        /// Use `Danger` for an action that removes content.
        value tone: Tone;
        /// The corner of the trigger that the panel lines up with.
        value anchor: Anchor;
    }

    /// Name the action on its button, such as “删除”.
    pub fn action(mut self, label: impl Into<SharedString>) -> Self {
        self.action = label.into();
        self
    }
}

impl RenderOnce for Confirm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        if self.trigger.inactive() {
            return self.trigger.into_any_element();
        }
        base::Popover::new(self.id)
            .anchor(self.anchor)
            .offset(px(GAP))
            .trigger(self.trigger)
            .content(move |_, _, cx| {
                let state = cx.entity();
                let (cancel, accept, run) = (state.clone(), state, self.run.clone());
                let panel = ui
                    .overlay()
                    .id("confirm-panel")
                    .test_support()
                    .w(px(288.))
                    .p(px(16.))
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .text_size(px(14.))
                    .child(
                        div()
                            .flex()
                            .gap(px(8.))
                            .line_height(px(24.))
                            .child(
                                div().h(px(24.)).flex().items_center().child(
                                    Icon::new(Tone::Warning.icon())
                                        .with_size(px(18.))
                                        .text_color(colors.tone(Tone::Warning).solid),
                                ),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_size(px(16.))
                                            .child(self.title.clone()),
                                    )
                                    .children(self.description.clone().map(|text| {
                                        div()
                                            .pt(px(6.))
                                            .line_height(px(22.))
                                            .text_color(colors.menu_ink())
                                            .child(text)
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap(px(8.))
                            .child(
                                ui.button(
                                    "confirm-cancel",
                                    crate::locale().common.cancel,
                                    ButtonKind::Neutral,
                                )
                                .on_click(move |_, window, cx| {
                                    cancel.update(cx, |state, cx| state.dismiss(window, cx));
                                }),
                            )
                            .child(
                                ui.button(
                                    "confirm-accept",
                                    self.action.clone(),
                                    ButtonKind::Primary,
                                )
                                .tone(self.tone)
                                .on_click(move |_, window, cx| {
                                    accept.update(cx, |state, cx| state.dismiss(window, cx));
                                    run(window, cx);
                                }),
                            ),
                    );
                appear(panel, "confirm-enter", cx)
            })
            .into_any_element()
    }
}
