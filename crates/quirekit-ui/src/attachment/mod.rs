//! Files that go with a message, a document or a task.
mod card;
pub(crate) mod item;
mod thumbnails;

pub use item::{AttachmentAction, AttachmentItem, AttachmentState};
pub use thumbnails::Thumbnails;

use crate::{Button, Controls, IconName, PreviewImage};
use gpui_kit::{
    App, BoxShadow, ElementId, Entity, Role, ScrollHandle, SharedString, TestSupportExt, Window,
    canvas,
    component::{Icon, Sizable},
    div, hsla, point,
    prelude::*,
    px,
};
use std::rc::Rc;

type OnAction = Rc<dyn Fn(&SharedString, AttachmentAction, &mut Window, &mut App)>;

/// How attachments stand together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentsLayout {
    /// One below the other, with their kind and size.
    #[default]
    List,
    /// Small, one after the other in the line.
    Inline,
    /// Large pictures side by side.
    Grid,
    /// One row that scrolls, for the place a message is written.
    Strip,
}

/// Attached files. The host keeps them and does what is asked for.
#[derive(IntoElement)]
pub struct Attachments {
    ui: Controls,
    id: ElementId,
    items: Vec<AttachmentItem>,
    layout: AttachmentsLayout,
    label: SharedString,
    unlooked: bool,
    /// A single attachment, which draws its own edge.
    bare: bool,
    opened: Option<Entity<Opened>>,
    /// Which items are pictures that can be opened.
    places: Vec<usize>,
    thumbnails: Option<Entity<Thumbnails>>,
    on: OnAction,
}

impl Controls {
    /// `on` receives the id of the file and what was asked for.
    pub fn attachments(
        self,
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = AttachmentItem>,
        on: impl Fn(&SharedString, AttachmentAction, &mut Window, &mut App) + 'static,
    ) -> Attachments {
        Attachments {
            ui: self,
            id: id.into(),
            items: items.into_iter().collect(),
            layout: AttachmentsLayout::default(),
            label: crate::locale().attachment.label.into(),
            unlooked: false,
            bare: false,
            opened: None,
            places: Vec::new(),
            thumbnails: None,
            on: Rc::new(on),
        }
    }

    /// One file on its own.
    pub fn attachment(
        self,
        id: impl Into<ElementId>,
        item: AttachmentItem,
        on: impl Fn(&SharedString, AttachmentAction, &mut Window, &mut App) + 'static,
    ) -> Attachments {
        let mut one = self.attachments(id, [item], on);
        one.bare = true;
        one
    }
}

impl Attachments {
    setters! {
        /// How the files are arranged.
        value layout: AttachmentsLayout;
        /// Where the small copies are kept. They go with the set otherwise.
        some thumbnails: Entity<Thumbnails>;
    }

    /// Name the set for screen readers.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Whether pictures open in a preview they share, which they do by default.
    pub fn preview(mut self, preview: bool) -> Self {
        self.unlooked = !preview;
        self
    }

    const fn looks(&self) -> bool {
        !self.unlooked
    }
}

struct Strip {
    scroll: ScrollHandle,
    overflows: bool,
}

/// A button over an end of the strip, where there is more to see.
fn turn(ui: Controls, state: &Entity<Strip>, on: bool, cx: &App) -> Option<impl IntoElement> {
    let colors = ui.colors;
    let scroll = state.read(cx).scroll.clone();
    let (offset, most) = (-scroll.offset().x, scroll.max_offset().x);
    let (id, label, icon, ended) = match on {
        false => (
            "strip-back",
            crate::locale().attachment.earlier,
            IconName::ChevronLeft,
            offset <= px(0.5),
        ),
        true => (
            "strip-forward",
            crate::locale().attachment.later,
            IconName::ChevronRight,
            offset >= most - px(0.5),
        ),
    };
    if ended {
        return None;
    }
    let state = state.clone();
    let side = px(if ui.touch { 44. } else { 24. });
    let face = colors.surface;
    let paint = [face, colors.subtle, colors.line, colors.text].map(Into::into);
    let button = Button::painted(
        id.into(),
        label.into(),
        paint,
        Icon::new(icon).with_size(px(12.)),
    )
    .size(side)
    .rounded_full()
    .border_1()
    .border_color(colors.line)
    .shadow(vec![BoxShadow {
        color: hsla(0., 0., 0., 0.1),
        offset: point(px(0.), px(2.)),
        blur_radius: px(8.),
        spread_radius: px(0.),
        inset: false,
    }])
    .on_click(move |_, _, cx| {
        let page = scroll.bounds().size.width * 0.8;
        let to = offset + if on { page } else { -page };
        scroll.set_offset(point(-to.clamp(px(0.), most), px(0.)));
        state.update(cx, |_, cx| cx.notify());
    });
    Some(
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .flex()
            .items_center()
            .map(|s| match on {
                true => s.right(px(2.)),
                false => s.left(px(2.)),
            })
            .child(button),
    )
}

/// The large pictures of a set.
#[derive(Default)]
struct Opened {
    /// The picture that was pressed, counted among the pictures.
    at: Option<usize>,
    /// Stays set, so that the keyboard finds its way back when the preview closes.
    used: bool,
}

impl Attachments {
    fn look(
        &self,
        opened: &Entity<Opened>,
        small: &Entity<Thumbnails>,
        cx: &App,
    ) -> crate::ImagePreview {
        let seen: Vec<_> = self
            .places
            .iter()
            .map(|at| self.items[*at].clone())
            .collect();
        let images: Vec<_> = seen
            .iter()
            .filter_map(|item| {
                let mut image =
                    PreviewImage::new(item.picture.clone()?, item.name.clone()).id(item.id.clone());
                if let Some(alt) = item.alt.clone() {
                    image = image.description(alt);
                }
                if let Some(small) = small.read(cx).source(item) {
                    image = image.thumbnail(small);
                }
                Some(image)
            })
            .collect();
        let (open, opened) = (opened.read(cx).at, opened.clone());
        let on = self.on.clone();
        let id = (self.id.clone(), "preview");
        self.ui
            .image_preview(id, images, open, move |_, cx| {
                opened.update(cx, |opened, cx| {
                    opened.at = None;
                    cx.notify();
                });
            })
            .tools(move |ui, at| {
                let item = &seen[at];
                let offered = item.offered().into_iter();
                offered
                    .map(|action| card::action(ui, &on, item, action, false).into_any_element())
                    .collect()
            })
    }
}

impl RenderOnce for Attachments {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ui = self.ui;
        let key = self.id.clone();
        let opened = window.use_keyed_state((key.clone(), "opened"), cx, |_, _| Opened::default());
        self.opened = Some(opened.clone());
        let small = self
            .thumbnails
            .get_or_insert_with(|| {
                window.use_keyed_state((key.clone(), "thumbnails"), cx, |_, _| {
                    Thumbnails::default()
                })
            })
            .clone();
        small.update(cx, |small, cx| small.follow(&self.items, cx));
        self.places = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.picture.is_some() && item.shown().is_some())
            .map(|(at, _)| at)
            .collect();
        if self.places.is_empty() {
            opened.update(cx, |opened, _| opened.at = None);
        }
        let drawn = self.looks() && opened.read(cx).used;
        let preview = drawn.then(|| self.look(&opened, &small, cx));
        let items = std::mem::take(&mut self.items);
        let cards: Vec<_> = items
            .iter()
            .enumerate()
            .map(|(at, item)| self.card(at, item, window, cx))
            .collect();
        let strip = self.layout == AttachmentsLayout::Strip;
        let body = match self.layout {
            AttachmentsLayout::List => div().flex().flex_col().w_full().children(cards),
            AttachmentsLayout::Inline => div()
                .flex()
                .flex_wrap()
                .items_start()
                .gap(px(8.))
                .children(cards),
            AttachmentsLayout::Grid => {
                // As many columns of at least 160 as the set has room for.
                let width = window.use_keyed_state((self.id.clone(), "width"), cx, |_, _| px(0.));
                let room = *width.read(cx);
                let columns = (((room + px(8.)) / px(168.)).floor()).max(1.) as u16;
                div()
                    .relative()
                    .w_full()
                    .grid()
                    .grid_cols(columns)
                    .items_start()
                    .gap(px(8.))
                    .children(cards)
                    .child(crate::overlay::measure(move |bounds, cx| {
                        if *width.read(cx) != bounds.size.width {
                            width.update(cx, |width, cx| {
                                *width = bounds.size.width;
                                cx.notify();
                            });
                        }
                    }))
            }
            AttachmentsLayout::Strip => {
                let state = window.use_keyed_state((key, "strip"), cx, |_, _| Strip {
                    scroll: ScrollHandle::new(),
                    overflows: false,
                });
                let scroll = state.read(cx).scroll.clone();
                let shown = state.read(cx).overflows;
                let watch = state.clone();
                let viewport = div()
                    .id("strip")
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .py(px(3.))
                    .overflow_x_scroll()
                    .track_scroll(&scroll)
                    .children(cards);
                div()
                    .relative()
                    .w_full()
                    .child(viewport)
                    .child(
                        canvas(
                            move |_, window, cx| {
                                let overflows = scroll.max_offset().x > px(0.5);
                                if overflows != watch.read(cx).overflows {
                                    window.defer(cx, move |_, cx| {
                                        watch.update(cx, |strip, cx| {
                                            strip.overflows = overflows;
                                            cx.notify();
                                        });
                                    });
                                }
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .size_0(),
                    )
                    .when(shown, |s| {
                        s.children(turn(ui, &state, false, cx))
                            .children(turn(ui, &state, true, cx))
                    })
            }
        };
        div()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(self.label)
            .min_w_0()
            .when(!self.bare || strip, |s| s.w_full())
            .max_w_full()
            .child(body)
            .children(preview)
    }
}
