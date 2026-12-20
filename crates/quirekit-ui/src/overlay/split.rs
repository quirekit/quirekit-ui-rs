//! One button in two halves: the common action, and a menu of less common ones.
use super::menu::MenuItem;
use crate::{Button, ButtonKind, ButtonLook, Controls, IconName, Tone, button::Face};
use gpui_kit::{
    Anchor, App, ClickEvent, ElementId, SharedString, TestSupportExt, Window, div, prelude::*, px,
};

type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Both halves share one face, one outline and one shadow.
#[derive(IntoElement)]
pub struct SplitButton {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    tone: Tone,
    look: ButtonLook,
    disabled: bool,
    click: Click,
    items: Vec<MenuItem>,
}

impl Controls {
    /// The common action beside a menu of less common ones.
    pub fn split_button(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        kind: ButtonKind,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        items: impl IntoIterator<Item = MenuItem>,
    ) -> SplitButton {
        let (tone, look) = kind.face();
        SplitButton {
            ui: self,
            id: id.into(),
            label: label.into(),
            tone,
            look,
            disabled: false,
            click: Box::new(click),
            items: items.into_iter().collect(),
        }
    }
}

impl SplitButton {
    setters! {
        /// The meaning its color carries.
        value tone: Tone;
        /// The face it is drawn with.
        value look: ButtonLook;
        /// Show it as unavailable and ignore input.
        value disabled: bool;
    }
}

impl RenderOnce for SplitButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let half = |button: Button| {
            button
                .tone(self.tone)
                .look(self.look)
                .disabled(self.disabled)
                .half()
        };
        let face = Face {
            colors: ui.colors,
            tone: self.tone,
            look: self.look,
        };
        let more = half(ui.icon_button(
            (self.id.clone(), "more"),
            (crate::locale().common.more_options)(&self.label),
            IconName::ChevronDown,
            ButtonKind::Neutral,
        ))
        .w((ui.height() - px(8.)).max(px(20.)))
        .joined(false, true);
        let action = half(ui.button(self.id.clone(), self.label, ButtonKind::Neutral))
            .pr(px(6.))
            .joined(true, false)
            .on_click(self.click);
        let edge = face.edge(self.disabled);
        div()
            .id((self.id.clone(), "split"))
            .test_support()
            .relative()
            .flex()
            .flex_none()
            .rounded(ui.radius())
            .bg(face.rest(self.disabled))
            .shadow(face.shadow(self.disabled))
            .child(action)
            .child(
                ui.menu((self.id, "menu"), more, self.items)
                    .anchor(Anchor::TopRight),
            )
            .children(edge.map(|edge| {
                div()
                    .absolute()
                    .inset_0()
                    .rounded(ui.radius())
                    .border_1()
                    .border_color(edge)
            }))
    }
}
