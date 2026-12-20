use super::Run;
use crate::{Controls, theme::mix};
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, Role, SharedString, StyleRefinement, TestSupportExt,
    Window, div, prelude::*, px,
};
use std::rc::Rc;

/// The depth of a card against the page around it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardLook {
    /// A line around it.
    #[default]
    Outline,
    /// A faint face.
    Soft,
    /// Lifted off the page.
    Raised,
}

/// Content that belongs together. With `on_click` the whole card is one button.
#[derive(IntoElement)]
pub struct Card {
    ui: Controls,
    id: ElementId,
    title: Option<SharedString>,
    description: Option<SharedString>,
    look: CardLook,
    flush: bool,
    selected: bool,
    actions: Vec<AnyElement>,
    footer: Vec<AnyElement>,
    content: Vec<AnyElement>,
    click: Option<Run>,
    style: StyleRefinement,
}

impl Controls {
    /// A framed part of a page.
    pub fn card(self, id: impl Into<ElementId>) -> Card {
        Card {
            ui: self,
            id: id.into(),
            title: None,
            description: None,
            look: CardLook::default(),
            flush: false,
            selected: false,
            actions: Vec::new(),
            footer: Vec::new(),
            content: Vec::new(),
            click: None,
            style: StyleRefinement::default(),
        }
    }
}

impl Card {
    setters! {
        /// The heading.
        maybe title: SharedString;
        /// Text below the heading.
        maybe description: SharedString;
        /// The face it is drawn with.
        value look: CardLook;
        /// Draw it as the chosen one.
        value selected: bool;
        /// Let the content reach the edges, for a table or an image.
        flag flush;
    }

    /// Place a control at the trailing end of the heading.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    /// Put something below the content.
    pub fn footer(mut self, item: impl IntoElement) -> Self {
        self.footer.push(item.into_any_element());
        self
    }

    /// Make the whole card a button.
    pub fn on_click(mut self, click: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl Styled for Card {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Card {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let pad = px(16.);
        let face = match self.look {
            CardLook::Raised => colors.raised_face(),
            CardLook::Soft => colors.faint(),
            CardLook::Outline => colors.surface,
        };
        // A heading, the content and a footer stand 12 apart inside an edge of 12 by 16.
        let gap = px(12.);
        let radius = px(6.);
        let footed = !self.footer.is_empty();
        let empty = self.content.is_empty();
        let heading = self.title.is_some() || !self.actions.is_empty();
        let name = self.title.clone().unwrap_or_default();
        let mut card =
            div()
                .id(self.id)
                .test_support()
                .flex()
                .flex_col()
                .min_w_0()
                .rounded(radius)
                .overflow_hidden()
                .bg(if self.selected { colors.selected } else { face })
                .text_size(px(13.))
                .line_height(px(21.))
                .when(self.look == CardLook::Raised, |s| {
                    s.shadow(colors.floating())
                })
                .when(self.look == CardLook::Outline, |s| {
                    s.border_1().border_color(colors.rule())
                })
                .when_some(self.click, |s, click| {
                    s.role(Role::Button)
                        .aria_label(name)
                        .tab_index(0)
                        .cursor_pointer()
                        .when(!self.selected, |s| {
                            s.hover(|s| s.bg(mix(face, colors.text, 0.035)))
                                .active(|s| s.bg(mix(face, colors.text, 0.07)))
                        })
                        .focus_visible(|s| s.shadow(colors.ring()))
                        .on_click(move |_, window, cx| click(window, cx))
                })
                .when(heading, |s| {
                    s.child(
                        div()
                            .flex()
                            .items_start()
                            .justify_between()
                            .gap(gap)
                            .px(pad)
                            .pt(gap)
                            .child(
                                div()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.))
                                    .children(self.title.map(|title| {
                                        div()
                                            .text_size(px(16.))
                                            .line_height(px(24.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(title)
                                    }))
                                    .children(self.description.map(|text| {
                                        div().text_color(colors.menu_ink()).child(text)
                                    })),
                            )
                            .child(div().flex().flex_none().gap(px(6.)).children(self.actions)),
                    )
                })
                .when(!empty, |s| {
                    s.child(
                        div()
                            .flex()
                            .flex_col()
                            .when(!self.flush, |s| s.px(pad).pb(gap))
                            .when(heading || !self.flush, |s| s.pt(gap))
                            .children(self.content),
                    )
                })
                .when(empty && !footed, |s| s.pb(gap))
                .when(footed, |s| {
                    s.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap(px(6.))
                            .px(pad)
                            .pb(gap)
                            .when(self.flush || empty, |s| s.pt(gap))
                            .children(self.footer),
                    )
                });
        card.style().refine(&self.style);
        card
    }
}
