//! What a message remembers while it is shown, apart from its data.
use super::question::Draft;
use gpui_kit::{App, Context, Entity, ScrollHandle, SharedString, prelude::*};
use quirekit_prose::Markdown;
use quirekit_ui::Thumbnails;
use std::collections::HashMap;

/// Keyed by the path of the part.
#[derive(Default)]
pub(super) struct Keep {
    /// What the reader opened or closed.
    open: HashMap<SharedString, bool>,
    texts: HashMap<SharedString, Shown>,
    scrolls: HashMap<SharedString, ScrollHandle>,
    thumbnails: HashMap<SharedString, Entity<Thumbnails>>,
    pub drafts: HashMap<SharedString, Draft>,
}

struct Shown {
    markdown: Entity<Markdown>,
    source: SharedString,
    arriving: bool,
}

fn same(a: &SharedString, b: &SharedString) -> bool {
    std::ptr::eq(a.as_ref() as *const str, b.as_ref()) || a == b
}

impl Keep {
    pub fn is_open(&self, part: &str, or: bool) -> bool {
        self.open.get(part).copied().unwrap_or(or)
    }

    pub fn set_open(&mut self, part: &SharedString, open: bool, cx: &mut Context<Self>) {
        self.open.insert(part.clone(), open);
        cx.notify();
    }

    /// The formatted text of a part, brought up to date.
    pub fn markdown(
        &mut self,
        part: &SharedString,
        source: &SharedString,
        arriving: bool,
        cx: &mut App,
    ) -> Entity<Markdown> {
        let shown = self.texts.entry(part.clone()).or_insert_with(|| Shown {
            markdown: cx.new(Markdown::new),
            source: SharedString::default(),
            arriving: false,
        });
        if !same(&shown.source, source) || shown.arriving != arriving {
            shown.markdown.update(cx, |markdown, cx| {
                if shown.arriving != arriving {
                    markdown.set_streaming(arriving, cx);
                }
                markdown.update(source, cx);
            });
            (shown.source, shown.arriving) = (source.clone(), arriving);
        }
        shown.markdown.clone()
    }

    pub fn scroll(&mut self, part: &SharedString) -> ScrollHandle {
        self.scrolls.entry(part.clone()).or_default().clone()
    }

    pub fn thumbnails(
        &mut self,
        part: &SharedString,
        cx: &mut Context<Self>,
    ) -> Entity<Thumbnails> {
        let made = self.thumbnails.entry(part.clone()).or_insert_with(|| {
            let thumbnails = cx.new(|_| Thumbnails::default());
            cx.observe(&thumbnails, |_, _, cx| cx.notify()).detach();
            thumbnails
        });
        made.clone()
    }

    /// Lets go of layouts and images. Choices and drafts stay. Returns
    /// whether anything is left worth keeping.
    pub fn rest(&mut self, cx: &App) -> bool {
        self.texts
            .retain(|_, shown| shown.markdown.read(cx).selected_text().is_some());
        self.scrolls.clear();
        self.thumbnails.clear();
        self.drafts.retain(|_, draft| !draft.is_blank(cx));
        !(self.open.is_empty() && self.texts.is_empty() && self.drafts.is_empty())
    }

    /// How many texts are laid out.
    pub fn laid_out(&self) -> usize {
        self.texts.len()
    }
}
