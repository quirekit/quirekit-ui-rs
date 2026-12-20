//! Browse native controls without binding the examples to the document or its settings.
mod catalog;
mod examples;
mod kit;
mod navigation;
mod page;
#[cfg(any(test, feature = "test-support"))]
pub(crate) mod record;

use crate::{
    Embed, Gallery,
    words::{self, Words},
};
pub use catalog::{Entry, Group, Parameter, page};
pub use examples::Story;
pub use kit::{ID, PRESS, Sheet, keep, picture, story};

use catalog::entries;
use examples::Samples;
use gpui_kit::{
    App, Context, Entity, FocusHandle, Focusable, Global, KeyDownEvent, ScrollEvent, ScrollHandle,
    StyleRefinement, Window, div, prelude::*, px,
};
use navigation::Directory;
use page::Section;
use quirekit_ui::{Colors, Controls};
use std::{any::Any, collections::HashSet};

/// Pages that another application adds to the directory.
pub struct Extension {
    /// Of the window.
    pub title: &'static str,
    pub groups: &'static [Group],
    /// What the examples of these pages keep. They read it with [`Guide::extra`].
    pub samples: fn(&mut Window, &mut Context<Guide>) -> Box<dyn Any>,
    /// Chinese text of these pages with its English.
    pub words: Words,
}

#[derive(Clone, Copy)]
struct Extended(&'static Extension);

impl Global for Extended {}

/// Add pages to every directory that opens from now on.
pub fn extend(extension: &'static Extension, cx: &mut App) {
    words::add(extension.words);
    cx.set_global(Extended(extension));
}

fn extension(cx: &App) -> Option<&'static Extension> {
    cx.try_global::<Extended>().map(|it| it.0)
}

fn extra(window: &mut Window, cx: &mut Context<Guide>) -> Box<dyn Any> {
    match extension(cx) {
        Some(extension) => (extension.samples)(window, cx),
        None => Box::new(()),
    }
}

impl Gallery {
    pub(super) fn open_guide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let guide = self
            .guide
            .get_or_insert_with(|| cx.new(|cx| Guide::new(window, cx)));
        guide.read(cx).focus.clone().focus(window, cx);
        self.reading = true;
        cx.notify();
    }
}

/// The directory and the page that is open.
pub struct Guide {
    current: &'static Entry,
    directory: Entity<Directory>,
    focus: FocusHandle,
    page_scroll: ScrollHandle,
    show_list: bool,
    section: Section,
    preview_touch: Option<bool>,
    open_code: HashSet<usize>,
    copied: Option<usize>,
    samples: Samples,
    extra: Box<dyn Any>,
    embed: Option<Embed>,
}

/// How often the directory rendered since the last reset.
#[cfg(test)]
pub(crate) fn directory_renders() -> usize {
    navigation::RENDERS.with(|count| count.get())
}

#[cfg(test)]
pub(crate) fn reset_directory_renders() {
    navigation::RENDERS.with(|count| count.set(0));
}

#[cfg(any(test, feature = "test-support"))]
pub(crate) fn pages(cx: &App) -> Vec<&'static str> {
    catalog::entries(cx).map(|entry| entry.name).collect()
}

impl Guide {
    /// Builds the examples again, in the current language.
    pub(crate) fn start_over(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.samples = Samples::new(window, cx);
        self.extra = extra(window, cx);
        self.copied = None;
        self.directory.update(cx, |it, cx| it.relabel(window, cx));
        cx.notify();
    }

    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let current = entries(cx)
            .find(|entry| entry.name == "Input")
            .expect("Input page");
        let guide = cx.weak_entity();
        let directory = cx.new(|cx| Directory::new(current, guide, window, cx));
        Self {
            current,
            directory,
            focus: cx.focus_handle(),
            page_scroll: ScrollHandle::new(),
            show_list: false,
            section: Section::Examples,
            preview_touch: None,
            open_code: HashSet::new(),
            copied: None,
            samples: Samples::new(window, cx),
            extra: extra(window, cx),
            embed: None,
        }
    }

    /// Opens the page of a component before anything is drawn.
    pub(crate) fn begin(
        &mut self,
        component: Option<&str>,
        embed: Option<Embed>,
        cx: &mut Context<Self>,
    ) {
        self.embed = embed;
        let asked =
            |entry: &&Entry| component.is_some_and(|name| entry.name.eq_ignore_ascii_case(name));
        if let Some(entry) = entries(cx).find(asked) {
            self.current = entry;
            self.directory.update(cx, |it, cx| it.reveal(entry, cx));
        }
    }

    /// Hands what a wheel turns past the ends of the page on to the document around it.
    fn scroll_past(&mut self, _: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(embed) = self.embed else {
            return;
        };
        // The page has moved already, possibly too far.
        let (mut at, most) = (self.page_scroll.offset(), self.page_scroll.max_offset().y);
        let within = at.y.clamp(-most, px(0.));
        let past = within - at.y;
        if past != px(0.) {
            at.y = within;
            self.page_scroll.set_offset(at);
            (embed.scroll)(past, cx);
        }
    }

    fn stories(&self, layout: Layout, cx: &Context<Self>) -> Vec<Story> {
        (self.current.sheet.stories)(self, layout, cx)
    }

    /// What the examples of an [`Extension`] keep.
    pub fn extra<T: 'static>(&self) -> &T {
        self.extra.downcast_ref().expect("samples of the extension")
    }

    pub fn extra_mut<T: 'static>(&mut self) -> &mut T {
        self.extra.downcast_mut().expect("samples of the extension")
    }

    fn select(&mut self, entry: &'static Entry, window: &mut Window, cx: &mut Context<Self>) {
        self.current = entry;
        self.show_list = false;
        self.section = Section::Examples;
        self.open_code.clear();
        self.copied = None;
        self.page_scroll.set_offset(Default::default());
        self.focus.focus(window, cx);
        cx.notify();
    }

    fn shortcuts(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        let search = self.directory.read(cx).search.clone();
        let held = if cx.platform_info().is_mac() {
            key.modifiers.platform
        } else {
            key.modifiers.control
        };
        if held && key.key == "k" {
            self.show_list = true;
            search.update(cx, |s, cx| {
                s.focus(window, cx);
                s.select_all(window, cx);
            });
        } else if key.key == "escape"
            && search.focus_handle(cx).is_focused(window)
            && !search.read(cx).is_composing()
        {
            if self.directory.read(cx).has_query() {
                search.update(cx, |s, cx| s.set_value("", window, cx));
            } else {
                self.show_list = false;
                self.focus.focus(window, cx);
            }
        } else {
            return;
        }
        cx.stop_propagation();
        cx.notify();
    }
}

/// The document and its examples use the same sizing policy as the gallery.
#[derive(Clone, Copy)]
pub struct Layout {
    narrow: bool,
    colors: Colors,
    pub ui: Controls,
}

impl Layout {
    fn new(colors: Colors, narrow: bool) -> Self {
        Self {
            colors,
            narrow,
            ui: if narrow {
                Controls::touch(colors)
            } else {
                Controls::desktop(colors)
            },
        }
    }
}

impl Render for Guide {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::current(cx);
        let narrow = gpui_kit::is_mobile() || window.fully_visible_bounds().size.width < px(720.);
        let layout = Layout::new(colors, narrow);
        let pin_header = !narrow && window.fully_visible_bounds().size.height >= px(500.);
        let embedded = self.embed.is_some();
        div()
            .id("guide")
            .track_focus(&self.focus)
            .flex()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .text_color(colors.text)
            .on_key_down(cx.listener(Self::shortcuts))
            .when(embedded, |s| s.on_scroll(cx.listener(Self::scroll_past)))
            .when(narrow && !embedded, |s| {
                s.flex_col().child(self.directory_button(cx))
            })
            .when(!embedded && (!narrow || self.show_list), |s| {
                // A cached view needs its size from the parent: it is not measured from its content.
                let mut place = StyleRefinement::default().min_h_0();
                place = if narrow {
                    place.flex_1()
                } else {
                    place.flex_none().w(px(224.))
                };
                s.child(self.directory.clone().cached(place))
            })
            .when(!narrow || !self.show_list, |s| {
                s.child(self.page(layout, pin_header, cx))
            })
    }
}
