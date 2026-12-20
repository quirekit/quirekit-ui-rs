//! The settings beside a document: a titled panel of sections, with one place
//! that says when they cannot change or did not.
use crate::{ControlSize, Controls, Spinner, SpinnerSize, Tone};
use gpui_kit::{
    AnyElement, App, Div, FontWeight, Pixels, Role, SharedString, TestSupportExt, Window, div,
    prelude::*, px,
};

/// Settings of what is selected. The host sets its height; the sections
/// scroll between the header and the footer.
#[derive(IntoElement)]
pub struct Inspector {
    ui: Controls,
    title: SharedString,
    heading: Option<AnyElement>,
    description: Option<SharedString>,
    actions: Vec<AnyElement>,
    error: Option<SharedString>,
    busy: Option<SharedString>,
    disabled: Option<SharedString>,
    mixed: bool,
    footer: Vec<AnyElement>,
    width: f32,
    on_left: bool,
    embedded: bool,
    whole: bool,
    body: Vec<AnyElement>,
}

/// One titled part of an inspector. Parts stack with a line between them.
#[derive(IntoElement)]
pub struct InspectorSection {
    ui: Controls,
    title: SharedString,
    status: Option<SharedString>,
    description: Option<SharedString>,
    actions: Vec<AnyElement>,
    first: bool,
    content: Vec<AnyElement>,
}

impl Controls {
    /// Controls up to `ControlSize::Sm` sit in narrower margins.
    pub fn inspector(self, title: impl Into<SharedString>) -> Inspector {
        Inspector {
            ui: self,
            title: title.into(),
            heading: None,
            description: None,
            actions: Vec::new(),
            error: None,
            busy: None,
            disabled: None,
            mixed: false,
            footer: Vec::new(),
            width: 288.,
            on_left: false,
            embedded: false,
            whole: false,
            body: Vec::new(),
        }
    }

    /// A titled group of properties.
    pub fn inspector_section(self, title: impl Into<SharedString>) -> InspectorSection {
        InspectorSection {
            ui: self,
            title: title.into(),
            status: None,
            description: None,
            actions: Vec::new(),
            first: false,
            content: Vec::new(),
        }
    }

    /// Space around the parts of an inspector.
    fn margin(self) -> Pixels {
        px(if self.size <= ControlSize::Sm {
            12.
        } else {
            16.
        })
    }
}

impl Inspector {
    setters! {
        /// Text below the title.
        maybe description: SharedString;
        /// Say that the last change did not take. It hides the other states.
        maybe error: SharedString;
        /// Say what is going on, with a turning mark.
        maybe busy: SharedString;
        /// Say why nothing here can change. The controls are disabled by their owner.
        maybe disabled: SharedString;
        /// Width in logical pixels.
        value width: f32;
        /// Stand left of the document, with the line on the other side.
        flag on_left;
        /// Be part of another panel: no face, no line, no header, the width of its place.
        flag embedded;
        /// Give the content all of the body, without margins or scrolling, for a view
        /// that scrolls itself.
        flag whole;
    }

    /// Say that what is selected differs.
    pub fn mixed(mut self, mixed: bool) -> Self {
        self.mixed = mixed;
        self
    }

    /// Stand on the line below the header in place of the title, as tabs do.
    pub fn heading(mut self, heading: impl IntoElement) -> Self {
        self.heading = Some(heading.into_any_element());
        self
    }

    /// Add a button at the end of the header.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    /// Add a button below the sections, which stays in view.
    pub fn footer(mut self, button: impl IntoElement) -> Self {
        self.footer.push(button.into_any_element());
        self
    }
}

impl InspectorSection {
    setters! {
        /// Name the current value beside the title.
        maybe status: SharedString;
        /// Text below the title.
        maybe description: SharedString;
        /// Leave out the line above.
        flag first;
    }

    /// Add a button across from the title.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
}

impl ParentElement for Inspector {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

impl ParentElement for InspectorSection {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

fn aside(ui: Controls, text: SharedString) -> Div {
    div()
        .text_size(px(12.))
        .line_height(px(20.))
        .text_color(ui.colors.aside())
        .child(text)
}

fn actions(buttons: Vec<AnyElement>) -> Option<Div> {
    let row = || div().flex().flex_none().items_center().gap(px(4.));
    (!buttons.is_empty()).then(|| row().children(buttons))
}

impl Inspector {
    fn header(
        ui: Controls,
        title: SharedString,
        heading: Option<AnyElement>,
        description: Option<SharedString>,
        buttons: Vec<AnyElement>,
    ) -> Div {
        let line = div()
            .flex()
            .flex_none()
            .justify_between()
            .border_b_1()
            .border_color(ui.colors.rule());
        if let Some(heading) = heading {
            return line
                .items_end()
                .h(px(44.))
                .px(px(8.))
                .child(heading)
                .children(actions(buttons).map(|s| s.h_full()));
        }
        line.items_start()
            .gap(px(12.))
            .px(ui.margin())
            .py(px(8.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .pb(px(2.))
                    .min_w_0()
                    .gap(px(4.))
                    .child(
                        div()
                            .truncate()
                            .text_size(px(16.))
                            .line_height(px(24.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .children(description.map(|text| aside(ui, text))),
            )
            .children(actions(buttons))
    }

    /// The most pressing of what there is to say.
    fn status(&mut self) -> Option<impl IntoElement + use<>> {
        let colors = self.ui.colors;
        let danger = colors.tone(Tone::Danger);
        let plain = (colors.overlay_hover, colors.menu_ink());
        let (text, (face, ink), name) = if let Some(text) = self.error.take() {
            (text, (danger.soft, danger.text), "inspector-error")
        } else if let Some(text) = self.busy.take() {
            (text, plain, "inspector-busy")
        } else if let Some(text) = self.disabled.take() {
            (
                text,
                (plain.0, colors.choice.disabled_text),
                "inspector-disabled",
            )
        } else if self.mixed {
            (
                crate::locale().display.mixed.into(),
                plain,
                "inspector-mixed",
            )
        } else {
            return None;
        };
        Some(
            div()
                .id(name)
                .test_support()
                .role(if name == "inspector-error" {
                    Role::Alert
                } else {
                    Role::Status
                })
                .aria_label(text.clone())
                .flex()
                .flex_none()
                .items_center()
                .gap(px(8.))
                .mx(self.ui.margin())
                .mt(px(12.))
                .px(px(12.))
                .py(px(8.))
                .rounded(px(4.))
                .bg(face)
                .text_size(px(12.))
                .line_height(px(20.))
                .text_color(ink)
                .when(name == "inspector-busy", |s| {
                    s.child(Spinner::new(text.clone(), colors).size(SpinnerSize::Tiny))
                })
                .child(div().min_w_0().child(text)),
        )
    }
}

impl RenderOnce for Inspector {
    fn render(mut self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        let margin = ui.margin();
        let status = self.status();
        let header = (!self.embedded).then(|| {
            Self::header(
                ui,
                self.title.clone(),
                self.heading,
                self.description,
                self.actions,
            )
        });
        let body = div().id("body").flex_1().min_h_0().w_full();
        let body = match self.whole {
            true => body,
            false => body.overflow_y_scroll().px(margin),
        };
        div()
            .id(self.title.clone())
            .test_support()
            .role(Role::Complementary)
            .aria_label(self.title)
            .flex()
            .flex_col()
            .h_full()
            .min_h_0()
            .text_size(px(13.))
            .line_height(px(21.))
            .text_color(colors.text)
            .map(|s| match self.embedded {
                true => s.w_full(),
                false => {
                    let s = s
                        .flex_none()
                        .max_w_full()
                        .w(px(self.width))
                        .bg(colors.choice.page)
                        .border_color(colors.rule());
                    match self.on_left {
                        true => s.border_r_1(),
                        false => s.border_l_1(),
                    }
                }
            })
            .children(header)
            .children(status)
            .child(body.children(self.body))
            .when(!self.footer.is_empty(), |s| {
                s.child(
                    div()
                        .flex()
                        .flex_none()
                        .flex_wrap()
                        .items_center()
                        .justify_end()
                        .gap(px(8.))
                        .px(margin)
                        .py(px(8.))
                        .border_t_1()
                        .border_color(colors.rule())
                        .children(self.footer),
                )
            })
    }
}

impl RenderOnce for InspectorSection {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let colors = ui.colors;
        div()
            .id(self.title.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(self.title.clone())
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .gap(px(12.))
            .py(ui.margin())
            .when(!self.first, |s| s.border_t_1().border_color(colors.rule()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex()
                            .min_w_0()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(13.))
                                    .line_height(px(21.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(colors.text)
                                    .child(self.title),
                            )
                            .children(self.status.map(|status| {
                                aside(ui, status)
                                    .flex_none()
                                    .px(px(6.))
                                    .rounded(px(4.))
                                    .bg(colors.overlay_hover)
                            })),
                    )
                    .children(actions(self.actions)),
            )
            .children(self.description.map(|text| aside(ui, text)))
            .children(self.content)
    }
}
