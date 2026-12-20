use super::Controls;
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, Role, SharedString, TestSupportExt, Window, div,
    prelude::*, px,
};

/// Fields that belong together, under a name they share.
#[derive(IntoElement)]
pub struct Fieldset {
    ui: Controls,
    id: ElementId,
    legend: SharedString,
    description: Option<SharedString>,
    error: Option<SharedString>,
    meta: Option<AnyElement>,
    unnamed: bool,
    outline: bool,
    horizontal: bool,
    disabled: bool,
    gap: f32,
    content: Vec<AnyElement>,
}

impl Controls {
    /// Fields that belong together, named by `legend`.
    pub fn fieldset(self, id: impl Into<ElementId>, legend: impl Into<SharedString>) -> Fieldset {
        Fieldset {
            ui: self,
            id: id.into(),
            legend: legend.into(),
            description: None,
            error: None,
            meta: None,
            unnamed: false,
            outline: false,
            horizontal: false,
            disabled: false,
            gap: 12.,
            content: Vec::new(),
        }
    }
}

impl Fieldset {
    setters! {
        /// Supporting text below the label.
        maybe description: SharedString;
        /// Say what is wrong with the group, in place of the description.
        value error: Option<SharedString>;
        /// Leave the legend to screen readers.
        flag unnamed;
        /// Draw an edge around the group.
        flag outline;
        /// Two fields in a row where there is room.
        flag horizontal;
        /// Draw the group as unavailable. The controls inside are disabled by the host.
        value disabled: bool;
        /// The space between fields.
        value gap: f32;
    }

    /// A count, a state or a button at the end of the legend.
    pub fn meta(mut self, meta: impl IntoElement) -> Self {
        self.meta = Some(meta.into_any_element());
        self
    }
}

impl ParentElement for Fieldset {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl RenderOnce for Fieldset {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let (ui, colors) = (self.ui, self.ui.colors);
        let pair = self.horizontal && window.viewport_size().width >= px(640.);
        let legend = (!self.unnamed).then(|| {
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(6.))
                .pb(px(6.))
                .child(
                    div()
                        .min_w_0()
                        .text_size(px(16.))
                        .line_height(px(24.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(self.legend.clone()),
                )
                .children(self.meta.map(|meta| {
                    div()
                        .flex_none()
                        .text_size(px(12.))
                        .line_height(px(20.))
                        .text_color(colors.aside())
                        .child(meta)
                }))
        });
        let message = match self.error {
            Some(text) => Some(ui.alert_note(text)),
            None => self.description.map(|text| {
                let ink = if self.disabled {
                    colors.choice.disabled_text
                } else {
                    colors.menu_ink()
                };
                ui.note(text).text_color(ink).into_any_element()
            }),
        };
        div()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(self.legend)
            .w_full()
            .min_w_0()
            .text_color(if self.disabled {
                colors.choice.disabled_text
            } else {
                colors.text
            })
            .when(self.outline, |s| {
                s.p(px(16.))
                    .rounded(px(12.))
                    .border_1()
                    .border_color(colors.line)
            })
            .children(legend)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(16.))
                    .children(message)
                    .child(
                        div()
                            .map(|s| match pair {
                                true => s.grid().grid_cols(2).gap_x(px(24.)),
                                false => s.flex().flex_col(),
                            })
                            .gap_y(px(self.gap))
                            .children(self.content),
                    ),
            )
    }
}
