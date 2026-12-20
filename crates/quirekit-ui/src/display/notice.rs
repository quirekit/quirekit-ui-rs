use super::Run;
use crate::{Controls, Fill, IconName, Tone, tool_button};
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, Role, SharedString, TestSupportExt, Window,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px, transparent_black,
};
use std::rc::Rc;

impl Tone {
    /// The symbol that repeats a status without relying on its color.
    pub fn icon(self) -> IconName {
        match self {
            Self::Neutral | Self::Primary | Self::Info => IconName::CircleInfo,
            Self::Success => IconName::CircleCheck,
            Self::Warning => IconName::TriangleAlert,
            Self::Danger => IconName::CircleX,
        }
    }
}

/// A message that stays in the page until its cause is resolved.
#[derive(IntoElement)]
pub struct Alert {
    ui: Controls,
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    tone: Tone,
    fill: Fill,
    icon: Option<IconName>,
    actions: Vec<AnyElement>,
    close: Option<Run>,
}

impl Controls {
    /// A message that stays in the page.
    pub fn alert(self, id: impl Into<ElementId>, title: impl Into<SharedString>) -> Alert {
        Alert {
            ui: self,
            id: id.into(),
            title: title.into(),
            description: None,
            tone: Tone::Info,
            fill: Fill::Soft,
            icon: None,
            actions: Vec::new(),
            close: None,
        }
    }
}

impl Alert {
    setters! {
        /// The meaning its color carries.
        value tone: Tone;
        /// How strongly the tone is painted.
        value fill: Fill;
        /// Supporting text below the label.
        maybe description: SharedString;
        /// Replace the symbol of the tone.
        some icon: IconName;
    }

    /// Put a button at its end.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    /// Show a button that dismisses it.
    pub fn on_close(mut self, close: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.close = Some(Rc::new(close));
        self
    }
}

impl RenderOnce for Alert {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let tone = colors.tone(self.tone);
        let solid = self.fill == Fill::Solid;
        let ink = if solid { tone.on_solid } else { tone.text };
        div()
            .id(self.id)
            .test_support()
            .role(Role::Alert)
            .aria_label(match &self.description {
                Some(text) => crate::locale().said(&self.title, text).into(),
                None => self.title.clone(),
            })
            .flex()
            .items_start()
            .gap(px(12.))
            .w_full()
            .px(px(16.))
            .py(px(12.))
            .rounded(px(6.))
            .border_1()
            .border_color(transparent_black())
            .text_color(ink)
            .text_size(px(14.))
            .line_height(px(22.))
            .map(|s| match self.fill {
                Fill::Soft => s.bg(tone.soft),
                Fill::Solid => s.bg(tone.solid),
                Fill::Outline => s.border_color(tone.edge),
            })
            .child(
                div().flex_none().h(px(22.)).flex().items_center().child(
                    Icon::new(self.icon.unwrap_or(self.tone.icon()))
                        .with_size(px(20.))
                        .text_color(ink),
                ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(self.title))
                    .when_some(self.description, |s, text| s.child(text))
                    .when(!self.actions.is_empty(), |s| {
                        s.child(div().flex().gap(px(6.)).pt(px(6.)).children(self.actions))
                    }),
            )
            .when_some(self.close, |s, close| {
                s.child(
                    tool_button(
                        "alert-close",
                        crate::locale().display.dismiss,
                        IconName::Close,
                    )
                    .size(if self.ui.touch { px(44.) } else { px(22.) })
                    .my(px(-1.))
                    .text_color(ink)
                    .on_click(move |_, window, cx| close(window, cx)),
                )
            })
    }
}
