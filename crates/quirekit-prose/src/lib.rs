//! Formatted text from Markdown, for reading: documents, and answers that are
//! still arriving.

// The GPUI derive macros resolve their traits through the canonical crate name.
extern crate gpui_kit as gpui;

mod code;
mod formula;
mod images;
mod layout;
mod page;
mod palette;
mod select;
mod text;

use std::{collections::HashMap, ops::Range, rc::Rc, sync::Arc, time::Duration};

use gpui_kit::{
    App, ClipboardItem, Context, ElementId, Entity, FocusHandle, ImageSource, KeyDownEvent, Pixels,
    Point, RenderImage, Resource, Role, ScrollHandle, SharedString, Window, component::input::Copy,
    div, prelude::*,
};
use quirekit_markdown::{
    Parser,
    reading::{ReadBlock, Reader},
};

use layout::{Laid, Setting, lay_out};
use palette::Palette;
use quirekit_ui::Controls;
use select::Position;
use text::TextSystem;

/// How long one frame may parse.
const BUDGET: Duration = Duration::from_millis(4);
/// How long a copy button shows that it has copied.
const COPIED: Duration = Duration::from_millis(1500);

/// Lays formatted text out also in these fonts, given as whole font files.
/// Needed where the system lists no fonts, such as in a browser: pass the
/// fonts the application gives GPUI.
pub fn add_fonts(files: Vec<Vec<u8>>, cx: &mut App) {
    TextSystem::with(cx, |system, _| system.add_fonts(files));
}

type OpenLink = Rc<dyn Fn(&str, &mut Window, &mut App)>;
type FindImage = Rc<dyn Fn(&str, &mut Window, &mut App) -> Option<ImageSource>>;

/// A Markdown text and how it is being read: what is selected, folded and
/// scrolled. Show it in one place with [`Controls::markdown`].
pub struct Markdown {
    reader: Reader,
    placed: Vec<Placed>,
    width: f32,
    height: f32,
    palette: Option<Palette>,
    controls: Option<Controls>,
    open_link: Option<OpenLink>,
    find_image: Option<FindImage>,
    images: HashMap<String, Option<Arc<RenderImage>>>,
    /// Where images came from that the app keeps until told otherwise.
    resources: Vec<Resource>,
    scroll: Option<ScrollHandle>,
    bare: bool,
    focus: FocusHandle,
    folds: HashMap<usize, HashMap<usize, bool>>,
    /// How far the wide parts are scrolled, by block and part.
    offsets: HashMap<(usize, usize), f32>,
    selection: Option<(Position, Position)>,
    /// The word or paragraph a drag started with, while the button is down.
    dragged: Option<(Position, Position)>,
    clicks: usize,
    /// Where the content was painted last.
    origin: Point<Pixels>,
    hovered: Option<(usize, usize, usize)>,
    copied: Option<(usize, usize)>,
    /// A place to bring into view with the next frame.
    reveal: Option<(usize, usize)>,
}

/// A top-level block and where it is.
struct Placed {
    block: Arc<ReadBlock>,
    laid: Rc<Laid>,
    y: f32,
    /// To be laid out again although its content is the same.
    stale: bool,
}

impl Markdown {
    /// An empty text, read with everything QuireKit's Markdown has.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self::with_parser(Parser::default(), cx)
    }

    pub fn with_parser(parser: Parser, cx: &mut Context<Self>) -> Self {
        cx.on_release(Self::drop_images).detach();
        Self {
            reader: Reader::new(parser),
            placed: Vec::new(),
            width: 0.,
            height: 0.,
            palette: None,
            controls: None,
            open_link: None,
            find_image: None,
            images: HashMap::new(),
            resources: Vec::new(),
            scroll: None,
            bare: false,
            focus: cx.focus_handle(),
            folds: HashMap::new(),
            offsets: HashMap::new(),
            selection: None,
            dragged: None,
            clicks: 0,
            origin: Point::default(),
            hovered: None,
            copied: None,
            reveal: None,
        }
    }

    /// Adds text that has just arrived. Any number of calls between two
    /// frames costs as much as one.
    pub fn append(&mut self, chunk: &str, cx: &mut Context<Self>) {
        self.reader.append(chunk);
        cx.notify();
    }

    /// Makes `text` the whole text. One that only got longer is read on; any
    /// other starts anew.
    pub fn update(&mut self, text: &str, cx: &mut Context<Self>) {
        if self.replace(text) {
            cx.notify();
        }
    }

    /// Says whether more text is expected. Until then, syntax that has only
    /// begun at the end is shown as if it were complete or held back.
    pub fn set_streaming(&mut self, streaming: bool, cx: &mut Context<Self>) {
        self.reader.set_open(streaming);
        cx.notify();
    }

    pub fn is_streaming(&self) -> bool {
        self.reader.is_open()
    }

    /// The Markdown source.
    pub fn source(&self) -> String {
        String::from_utf16_lossy(self.reader.stream().text())
    }

    /// The selected text as it is copied.
    pub fn selected_text(&self) -> Option<String> {
        let (from, to) = self.selected()?;
        Some(select::copied(&self.placed, from, to))
    }

    fn replace(&mut self, text: &str) -> bool {
        let before = self.reader.stream().text();
        let mut units = text.encode_utf16();
        let grows = before.iter().all(|unit| units.next() == Some(*unit));
        if grows && units.next().is_none() {
            return false;
        }
        self.reader.update(text);
        if !grows {
            self.selection = None;
            self.dragged = None;
            self.folds.clear();
            self.offsets.clear();
        }
        true
    }

    /// The two ends of the selection in order, unless it is empty.
    fn selected(&self) -> Option<(Position, Position)> {
        let (anchor, head) = self.selection?;
        let (from, to) = (anchor.min(head), anchor.max(head));
        (from < to).then_some((from, to))
    }

    /// Lays out what changed since the last time and returns the height.
    fn arrange(&mut self, width: f32, system: &mut TextSystem) -> f32 {
        let Some(palette) = self.palette else {
            return 0.;
        };
        let blocks = self.reader.blocks();
        let mut old: Vec<Option<Placed>> = std::mem::take(&mut self.placed)
            .into_iter()
            .map(Some)
            .collect();
        let kept = width == self.width;
        // A change in the middle moves the blocks after it.
        let moved = blocks.len().abs_diff(old.len());
        let longer = blocks.len() > old.len();
        let none = HashMap::new();
        let (mut y, mut below) = (0f32, 0f32);
        for (index, block) in blocks.iter().enumerate() {
            let other = match longer {
                true => index.checked_sub(moved),
                false => Some(index + moved),
            };
            let same = |at: &usize| {
                let placed = old.get(*at).and_then(Option::as_ref);
                placed.is_some_and(|placed| Arc::ptr_eq(&placed.block, block))
            };
            let found = [Some(index), other].into_iter().flatten().find(same);
            let before = old.get_mut(found.unwrap_or(index)).and_then(Option::take);
            let laid = match before {
                Some(placed) if found.is_some() && kept && !placed.stale => placed.laid,
                before => {
                    let setting = Setting {
                        system,
                        palette,
                        folds: self.folds.get(&index).unwrap_or(&none),
                        images: &self.images,
                        bare: self.bare,
                    };
                    let before = before.as_ref().map(|placed| &*placed.laid);
                    Rc::new(lay_out(block, width, setting, before))
                }
            };
            if index > 0 {
                y += below.max(laid.above);
            }
            below = laid.below;
            let height = laid.height;
            self.placed.push(Placed {
                block: block.clone(),
                laid,
                y,
                stale: false,
            });
            y += height;
        }
        self.width = width;
        self.height = y;
        y
    }

    fn select_all(&mut self, cx: &mut Context<Self>) {
        self.selection = select::ends(&self.placed);
        cx.notify();
    }

    fn copy(&self, cx: &mut App) -> bool {
        let Some(text) = self.selected_text() else {
            return false;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        true
    }

    fn copy_code(&mut self, block: usize, code: usize, cx: &mut Context<Self>) {
        let Some(found) = self
            .placed
            .get(block)
            .and_then(|placed| placed.laid.codes.get(code))
        else {
            return;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(found.text.clone()));
        self.copied = Some((block, code));
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(COPIED).await;
            let _ = this.update(cx, |this, cx| {
                this.copied = None;
                cx.notify();
            });
        })
        .detach();
    }

    fn fold(&mut self, block: usize, part: usize, open: bool, cx: &mut Context<Self>) {
        self.folds.entry(block).or_default().insert(part, open);
        if let Some(placed) = self.placed.get_mut(block) {
            placed.stale = true;
        }
        self.selection = None;
        cx.notify();
    }

    /// Blocks at heights in `range`.
    fn shown(&self, range: Range<f32>) -> Range<usize> {
        let from = self
            .placed
            .partition_point(|placed| placed.y + placed.laid.height < range.start);
        let to = self.placed.partition_point(|placed| placed.y < range.end);
        from..to.max(from)
    }
}

impl Render for Markdown {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.reader.advance(BUDGET) {
            window.request_animation_frame();
        }
        self.load_images(window, cx);
        div()
            .id(("markdown", cx.entity_id()))
            .w_full()
            .role(Role::Document)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Copy, _, cx| {
                if !this.copy(cx) {
                    cx.propagate();
                }
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                let keystroke = &event.keystroke;
                if !keystroke.modifiers.secondary(cx) {
                    return;
                }
                let done = match keystroke.key.as_str() {
                    "a" => {
                        this.select_all(cx);
                        true
                    }
                    "c" => this.copy(cx),
                    _ => false,
                };
                if done {
                    cx.stop_propagation();
                }
            }))
            .child(page::Page::new(cx.entity()))
    }
}

/// Formatted text from Markdown.
#[derive(IntoElement)]
pub struct Prose {
    controls: Controls,
    content: Content,
    open_link: Option<OpenLink>,
    find_image: Option<FindImage>,
    scroll: Option<ScrollHandle>,
    bare: bool,
}

enum Content {
    Text(ElementId, SharedString),
    Entity(Entity<Markdown>),
}

impl Prose {
    /// Called when the reader follows a link to an `http`, `https` or `mailto`
    /// address, in place of opening it in the system's browser.
    pub fn on_link(mut self, open: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.open_link = Some(Rc::new(open));
        self
    }

    /// Finds the image for an address. Without it, or where it returns `None`,
    /// only images contained in the text are shown and others by their
    /// description, so that reading a text does not tell anyone.
    pub fn images(
        mut self,
        find: impl Fn(&str, &mut Window, &mut App) -> Option<ImageSource> + 'static,
    ) -> Self {
        self.find_image = Some(Rc::new(find));
        self
    }

    /// The scroll area the text is in. Dragging a selection past its edge and
    /// following a footnote then scroll it. Not needed in a `list`.
    pub fn track_scroll(mut self, handle: &ScrollHandle) -> Self {
        self.scroll = Some(handle.clone());
        self
    }

    /// Show code without a frame and a title, inside a surface of its own.
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }
}

/// What [`Controls`] draws of formatted text.
pub trait ProseControls {
    /// A text that keeps its state in `markdown`, for long documents and
    /// answers that are still arriving.
    fn markdown(self, markdown: &Entity<Markdown>) -> Prose;

    /// A short finished text.
    fn prose(self, id: impl Into<ElementId>, markdown: impl Into<SharedString>) -> Prose;

    /// Highlighted source without other text around it.
    fn code_block(self, id: impl Into<ElementId>, language: &str, code: impl AsRef<str>) -> Prose;
}

impl ProseControls for Controls {
    fn markdown(self, markdown: &Entity<Markdown>) -> Prose {
        show(self, Content::Entity(markdown.clone()))
    }

    fn prose(self, id: impl Into<ElementId>, markdown: impl Into<SharedString>) -> Prose {
        show(self, Content::Text(id.into(), markdown.into()))
    }

    fn code_block(self, id: impl Into<ElementId>, language: &str, code: impl AsRef<str>) -> Prose {
        let code = code.as_ref().trim_end();
        // A longer fence keeps a sample that contains Markdown fences intact.
        self.prose(id, format!("`````{language}\n{code}\n`````"))
    }
}

fn show(controls: Controls, content: Content) -> Prose {
    Prose {
        controls,
        content,
        open_link: None,
        find_image: None,
        scroll: None,
        bare: false,
    }
}

impl RenderOnce for Prose {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let markdown = match self.content {
            Content::Entity(markdown) => markdown,
            Content::Text(id, text) => {
                let markdown = window.use_keyed_state(id, cx, |_, cx| Markdown::new(cx));
                markdown.update(cx, |markdown, _| markdown.replace(&text));
                markdown
            }
        };
        markdown.update(cx, |markdown, _| {
            let dark = self.controls.colors().dark;
            if markdown.palette.is_none_or(|palette| palette.dark != dark) {
                for placed in &mut markdown.placed {
                    placed.stale = true;
                }
            }
            markdown.palette = Some(Palette::new(self.controls.colors()));
            markdown.controls = Some(self.controls);
            markdown.open_link = self.open_link;
            markdown.find_image = self.find_image;
            markdown.scroll = self.scroll;
            markdown.bare = self.bare;
        });
        div().w_full().child(markdown)
    }
}

#[cfg(test)]
mod tests;
