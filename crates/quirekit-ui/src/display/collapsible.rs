use crate::handler::Handler;
use crate::{Controls, IconName};
use gpui_kit::{
    AnyElement, App, ElementId, SharedString, TestSupportExt, Window,
    base::{AccordionHeader, AccordionItem, AccordionPanel, AccordionTrigger, motion::transition},
    component::{Icon, Sizable},
    div,
    prelude::*,
    px, radians,
};
use std::{f32::consts::FRAC_PI_2, rc::Rc};

/// A heading that shows or hides the content below it. Stack several for an accordion.
#[derive(IntoElement)]
pub struct Collapsible {
    ui: Controls,
    id: ElementId,
    title: SharedString,
    note: Option<SharedString>,
    icon: Option<IconName>,
    open: bool,
    disabled: bool,
    filled: bool,
    plain: bool,
    change: Handler<bool>,
    content: Vec<AnyElement>,
}

impl Controls {
    /// The host owns visibility, so an accordion decides whether to close its neighbors.
    pub fn collapsible(
        self,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        open: bool,
        change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Collapsible {
        Collapsible {
            ui: self,
            id: id.into(),
            title: title.into(),
            note: None,
            icon: None,
            open,
            disabled: false,
            filled: false,
            plain: false,
            change: Rc::new(change),
            content: Vec::new(),
        }
    }
}

impl Collapsible {
    setters! {
        /// Summarize the hidden content at the trailing end of the heading.
        maybe note: SharedString;
        /// The icon beside the label.
        some icon: IconName;
        /// Show it as unavailable and ignore input.
        value disabled: bool;
        /// Give each section its own raised surface.
        flag filled;
        /// Line the heading and the content up with what is around them, the
        /// arrow at the end, for an optional part of a form.
        flag plain;
    }
}

impl ParentElement for Collapsible {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl RenderOnce for Collapsible {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let disabled = self.disabled;
        let turn = transition(
            (self.id.clone(), "arrow"),
            if self.open { 1f32 } else { 0. },
            crate::motion::transition(crate::motion::CONTROL),
            window,
            cx,
        );
        let change = self.change;
        let plain = self.plain;
        let arrow = Icon::new(IconName::ChevronRight)
            .with_size(px(14.))
            .flex_none()
            .text_color(colors.aside())
            .rotate(radians(FRAC_PI_2 * turn));
        let (before, after) = match plain {
            true => (None, Some(arrow)),
            false => (Some(arrow), None),
        };
        let trigger = AccordionTrigger::new(self.id.clone())
            .open(self.open)
            .disabled(disabled)
            .on_change(move |open, _, window, cx| change(&open, window, cx))
            .aria_label(self.title.clone())
            .w_full()
            .flex()
            .items_center()
            .gap(px(8.))
            .min_h(self.ui.height() + px(8.))
            .px(px(if plain { 8. } else { 12. }))
            .rounded(px(3.))
            .text_size(self.ui.font_size())
            .font_weight(crate::MEDIUM)
            .text_color(if disabled {
                colors.choice.disabled_text
            } else {
                colors.text
            })
            .when(disabled, |s| s.cursor_not_allowed())
            .when(!disabled, |s| {
                s.cursor_pointer()
                    .hover(|s| {
                        s.bg(if self.filled {
                            colors.overlay_hover
                        } else {
                            colors.subtle
                        })
                    })
                    .focus_visible(|s| s.shadow(colors.inner_ring()))
            })
            .children(before)
            .children(
                self.icon
                    .map(|icon| Icon::new(icon).with_size(px(16.)).flex_none()),
            )
            .child(div().flex_1().min_w_0().child(self.title))
            .children(self.note.map(|note| self.ui.note(note).flex_none()))
            .children(after);
        let panel = AccordionPanel::new()
            .id((self.id.clone(), "panel"))
            .open(self.open)
            .when(self.open, |s| {
                s.child(
                    div()
                        .opacity(turn.max(0.2))
                        .pt(px(6.))
                        .when(!plain, |s| s.pl(px(34.)).pr(px(12.)).pb(px(8.)))
                        .text_size(px(13.))
                        .line_height(px(21.))
                        .text_color(colors.menu_ink())
                        .children(self.content),
                )
            });
        div()
            .id((self.id, "section"))
            .test_support()
            .w_full()
            .when(self.filled, |s| {
                s.rounded(px(4.))
                    .border_1()
                    .border_color(colors.line)
                    .bg(colors.surface)
            })
            .child(
                AccordionItem::new()
                    .open(self.open)
                    .disabled(disabled)
                    .header(AccordionHeader::new(trigger))
                    .panel(panel),
            )
    }
}
