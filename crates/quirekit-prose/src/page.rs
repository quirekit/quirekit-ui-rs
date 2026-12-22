//! Painting the text and answering the pointer. Only blocks in view are
//! painted; code is also colored only there.

use std::panic;

use gpui_kit::{
    AnyElement, App, Bounds, ContentMask, CursorStyle, DispatchPhase, Element, ElementId, Entity,
    GlobalElementId, Hitbox, HitboxBehavior, InspectorElementId, LayoutId, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, PathBuilder, Pixels, Point, Role, ScrollEvent,
    ScrollHandle, Style, Window, div, fill, point, prelude::*, px, quad, relative, rgba, size,
};
use quirekit_markdown::reading::ReadBlock;
use quirekit_text::paragraph::Rect;

use super::{
    Markdown, OpenLink, Position, TextSystem,
    layout::{Body, Laid, Leaf, Shape, ShapeKind, Target, WidgetKind, image_id},
    select,
    text::place,
};
use quirekit_ui::{Controls, IconName, tool_button};

/// Painted past the edges, so that glyphs reaching out of their lines show.
const OVERSCAN: f32 = 40.;

pub(super) struct Page {
    markdown: Entity<Markdown>,
}

pub(super) struct Prepared {
    hitbox: Hitbox,
    /// The numbers of the blocks in view.
    shown: std::ops::Range<usize>,
    controls: Vec<AnyElement>,
}

impl Page {
    pub fn new(markdown: Entity<Markdown>) -> Self {
        Self { markdown }
    }
}

impl Markdown {
    fn offset(&self, block: usize, scroll: Option<usize>) -> f32 {
        let offset = scroll.and_then(|scroll| self.offsets.get(&(block, scroll)));
        offset.copied().unwrap_or(0.)
    }

    /// A window point in the block at its height, and that block.
    fn locate(&self, at: Point<Pixels>) -> Option<(usize, f32, f32)> {
        let x = f32::from(at.x - self.origin.x);
        let y = f32::from(at.y - self.origin.y);
        let after = self.placed.partition_point(|placed| placed.y <= y);
        let block = after.saturating_sub(1);
        let placed = self.placed.get(block)?;
        // In the space between two, the nearer one.
        let next = self.placed.get(block + 1);
        let gap = y - placed.y - placed.laid.height;
        match next {
            Some(next) if gap > 0. && next.y - y < gap => Some((block + 1, x, y - next.y)),
            _ => Some((block, x, y - placed.y)),
        }
    }

    /// The place nearest to a window point, with the word or paragraph around
    /// it after several clicks.
    fn hit(
        &self,
        at: Point<Pixels>,
        clicks: usize,
        system: &mut TextSystem,
    ) -> Option<(Position, Position)> {
        let (block, x, y) = self.locate(at)?;
        let leaves = &self.placed[block].laid.leaves;
        let index = select::nearest(leaves, x, y, |scroll| self.offset(block, scroll))?;
        let leaf = &leaves[index];
        let x = x + self.offset(block, leaf.scroll) - leaf.rect.x;
        let y = y - leaf.rect.y;
        let range = match clicks {
            1 => {
                let caret = leaf.paragraph(system).hit(x, y);
                caret.offset..caret.offset
            }
            _ => select::around(leaf, clicks > 2, x, y, system),
        };
        let position = |offset| Position {
            block,
            leaf: index,
            offset,
        };
        Some((position(range.start), position(range.end)))
    }

    /// The link under a window point: its block, leaf and number.
    fn link_at(&self, at: Point<Pixels>, system: &mut TextSystem) -> Option<(usize, usize, usize)> {
        let (block, x, y) = self.locate(at)?;
        let laid = &self.placed[block].laid;
        let index = laid.leaves.iter().position(|leaf| {
            let (x, rect) = (x + self.offset(block, leaf.scroll), leaf.rect);
            !leaf.links.is_empty()
                && (rect.x..rect.x + rect.width).contains(&x)
                && (rect.y..rect.y + rect.height).contains(&y)
        })?;
        let leaf = &laid.leaves[index];
        let x = x + self.offset(block, leaf.scroll) - leaf.rect.x;
        let y = y - leaf.rect.y;
        let paragraph = leaf.paragraph(system);
        let link = leaf.links.iter().position(|(range, _)| {
            paragraph.selection_rects(range.clone()).iter().any(|rect| {
                (rect.x..rect.x + rect.width).contains(&x)
                    && (rect.y..rect.y + rect.height).contains(&y)
            })
        })?;
        Some((block, index, link))
    }

    /// Goes where a footnote link leads.
    fn follow_note(&mut self, target: &Target) {
        let blocks = || self.placed.iter().enumerate();
        self.reveal = match target {
            Target::Note(number) => blocks()
                .find(|(_, placed)| {
                    matches!(&*placed.block, ReadBlock::Footnote { number: own, .. } if own == number)
                })
                .map(|(block, _)| (block, 0)),
            Target::NoteUse(number) => blocks().find_map(|(block, placed)| {
                let uses = |leaf: &Leaf| {
                    let mut links = leaf.links.iter();
                    links.any(|(_, target)| *target == Target::Note(*number))
                };
                let leaf = placed.laid.leaves.iter().position(uses)?;
                Some((block, leaf))
            }),
            Target::Address(_) => None,
        };
    }

    /// Moves the wide part under the pointer. Returns whether it did.
    fn scroll_by(&mut self, at: Point<Pixels>, by: f32) -> bool {
        let Some((block, x, y)) = self.locate(at) else {
            return false;
        };
        let scrolls = &self.placed[block].laid.scrolls;
        let Some((index, scroll)) = scrolls.iter().enumerate().find(|(_, scroll)| {
            let rect = scroll.rect;
            (rect.x..rect.x + rect.width).contains(&x)
                && (rect.y..rect.y + rect.height).contains(&y)
        }) else {
            return false;
        };
        let most = scroll.content - scroll.rect.width;
        let offset = self.offsets.entry((block, index)).or_default();
        let moved = (*offset - by).clamp(0., most.max(0.));
        std::mem::replace(offset, moved) != moved
    }

    /// Scrolls while a selection is dragged past the edge of what is seen, and
    /// to a place that was asked for.
    fn follow(&mut self, window: &mut Window, cx: &mut App) {
        let view = window.content_mask().bounds;
        let show = |bounds: Bounds<Pixels>, window: &mut Window| match &self.scroll {
            Some(handle) => bring(handle, bounds, window),
            None => window.request_autoscroll(bounds),
        };
        if let Some((block, leaf)) = self.reveal.take()
            && let Some(placed) = self.placed.get(block)
            && let Some(leaf) = placed.laid.leaves.get(leaf)
        {
            let top = placed.y + leaf.rect.y - 24.;
            let height = px(leaf.rect.height + 48.);
            let origin = self.origin + point(px(0.), px(top));
            show(Bounds::new(origin, size(px(1.), height)), window);
        }
        let mouse = window.mouse_position();
        if self.dragged.is_some() && !(view.top()..view.bottom()).contains(&mouse.y) {
            let step = px(16.);
            let edge = match mouse.y < view.top() {
                true => view.top() - step,
                false => view.bottom(),
            };
            show(
                Bounds::new(point(mouse.x, edge), size(px(1.), step)),
                window,
            );
            self.drag_to(mouse, cx);
            window.request_animation_frame();
        }
    }

    fn drag_to(&mut self, at: Point<Pixels>, cx: &mut App) {
        let Some((from, to)) = self.dragged else {
            return;
        };
        let hit = TextSystem::with(cx, |system, _| self.hit(at, self.clicks, system));
        if let Some((start, end)) = hit {
            self.selection = Some(match start < from {
                true => (to, start),
                false => (from, end.max(to)),
            });
        }
    }
}

/// Scrolls `handle` until `bounds` is in view.
fn bring(handle: &ScrollHandle, bounds: Bounds<Pixels>, window: &mut Window) {
    let view = handle.bounds();
    let by = if bounds.top() < view.top() {
        view.top() - bounds.top()
    } else if bounds.bottom() > view.bottom() {
        view.bottom() - bounds.bottom()
    } else {
        return;
    };
    let offset = handle.offset();
    handle.set_offset(point(offset.x, offset.y + by));
    window.request_animation_frame();
}

impl Element for Page {
    type RequestLayoutState = ();
    type PrepaintState = Prepared;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, ()) {
        let markdown = self.markdown.clone();
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let id = window.request_measured_layout(style, move |known, available, _, cx| {
            let width = known.width.or(match available.width {
                gpui_kit::AvailableSpace::Definite(width) => Some(width),
                _ => None,
            });
            let width = width.unwrap_or(px(640.));
            let height = markdown.update(cx, |markdown, cx| {
                TextSystem::with(cx, |system, _| markdown.arrange(width.into(), system))
            });
            size(width, px(height.ceil()))
        });
        (id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Prepared {
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        let mask = window.content_mask().bounds;
        let (shown, parts) = self.markdown.update(cx, |markdown, cx| {
            // The width found while measuring may not be the final one.
            if f32::from(bounds.size.width) != markdown.width {
                TextSystem::with(cx, |system, _| {
                    markdown.arrange(bounds.size.width.into(), system)
                });
            }
            markdown.origin = bounds.origin;
            markdown.follow(window, cx);
            let top = f32::from(mask.top() - bounds.top()) - OVERSCAN;
            let bottom = f32::from(mask.bottom() - bounds.top()) + OVERSCAN;
            let shown = markdown.shown(top..bottom);
            (shown, controls(markdown, &self.markdown))
        });
        let mut elements = Vec::new();
        for (block, rect, mut element) in parts {
            if shown.contains(&block) {
                let at = place(rect, bounds.origin);
                element.prepaint_as_root(at.origin, at.size.map(Into::into), window, cx);
                elements.push(element);
            }
        }
        Prepared {
            hitbox,
            shown,
            controls: elements,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        prepared: &mut Prepared,
        window: &mut Window,
        cx: &mut App,
    ) {
        let hitbox = &prepared.hitbox;
        self.markdown.update(cx, |markdown, cx| {
            let hovering = hitbox.is_hovered(window);
            let mouse = window.mouse_position();
            markdown.hovered = match hovering && markdown.dragged.is_none() {
                true => TextSystem::with(cx, |system, _| markdown.link_at(mouse, system)),
                false => None,
            };
            let cursor = match markdown.hovered {
                Some(_) => CursorStyle::PointingHand,
                None => CursorStyle::IBeam,
            };
            window.set_cursor_style(cursor, hitbox);
            TextSystem::with(cx, |system, cx| {
                for block in prepared.shown.clone() {
                    let origin = bounds.origin + point(px(0.), px(markdown.placed[block].y));
                    paint_block(markdown, block, origin, hovering, system, window, cx);
                }
            });
        });
        for element in &mut prepared.controls {
            element.paint(window, cx);
        }
        self.listen(hitbox, window);
    }
}

/// The controls of the text and, for screen readers, an element for each
/// block; with the block they are in and their place in the text.
fn controls(markdown: &Markdown, entity: &Entity<Markdown>) -> Vec<(usize, Rect, AnyElement)> {
    let Some(ui) = markdown.controls else {
        return Vec::new();
    };
    let mut result = Vec::new();
    for (block, placed) in markdown.placed.iter().enumerate() {
        let laid = &placed.laid;
        let rect = Rect {
            x: 0.,
            y: placed.y,
            width: markdown.width,
            height: laid.height,
        };
        result.push((block, rect, described(block, &placed.block, laid)));
        for (index, widget) in laid.widgets.iter().enumerate() {
            let rect = Rect {
                y: placed.y + widget.rect.y,
                ..widget.rect
            };
            let id = ElementId::from(("prose-control", (block << 16 | index) as u64));
            let element = control(markdown, entity, ui, block, &widget.kind, id);
            result.push((block, rect, element));
        }
    }
    result
}

fn described(block: usize, content: &ReadBlock, laid: &Laid) -> AnyElement {
    let mut text = String::new();
    for leaf in &laid.leaves {
        if !text.is_empty() {
            text.push_str(leaf.gap);
        }
        text.push_str(&leaf.copied(0..usize::MAX));
    }
    let element = div()
        .id(("prose-block", block))
        .size_full()
        .aria_label(text);
    match content {
        ReadBlock::Heading { level, .. } => element.role(Role::Heading).aria_level(*level as usize),
        ReadBlock::Paragraph(_) => element.role(Role::Paragraph),
        ReadBlock::Quote(_) => element.role(Role::Blockquote),
        ReadBlock::Code { .. } => element.role(Role::Code),
        ReadBlock::Math { .. } => element.role(Role::Math),
        ReadBlock::List { .. } => element.role(Role::List),
        ReadBlock::Table { .. } => element.role(Role::Table),
        _ => element.role(Role::Group),
    }
    .into_any_element()
}

fn control(
    markdown: &Markdown,
    entity: &Entity<Markdown>,
    ui: Controls,
    block: usize,
    kind: &WidgetKind,
    id: ElementId,
) -> AnyElement {
    let entity = entity.clone();
    match kind {
        WidgetKind::Copy(code) => {
            let code = *code;
            let (label, icon) = match markdown.copied == Some((block, code)) {
                true => ("已复制", IconName::Check),
                false => ("复制代码", IconName::Copy),
            };
            tool_button(id, label, icon)
                .size(px(28.))
                .on_click(move |_, _, cx| {
                    entity.update(cx, |markdown, cx| markdown.copy_code(block, code, cx));
                })
                .into_any_element()
        }
        WidgetKind::Fold {
            part,
            open,
            label,
            row,
        } => {
            let (part, open) = (*part, *open);
            let icon = match open {
                true => IconName::ChevronDown,
                false => IconName::ChevronRight,
            };
            let turn = move |cx: &mut App| {
                entity.update(cx, |markdown, cx| markdown.fold(block, part, !open, cx));
            };
            if !row {
                let label = if open { "收起代码" } else { "展开代码" };
                return tool_button(id, label, icon)
                    .size(px(28.))
                    .on_click(move |_, _, cx| turn(cx))
                    .into_any_element();
            }
            div()
                .id(id)
                .role(Role::Button)
                .aria_label(label.clone())
                .aria_expanded(open)
                .tab_index(0)
                .size_full()
                .px(px(17.))
                .flex()
                .items_center()
                .justify_end()
                .cursor_pointer()
                .child(
                    gpui_kit::component::Icon::new(icon)
                        .size(px(16.))
                        .text_color(ui.colors().muted),
                )
                // The text below must not take this as the start of a selection.
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(move |_, _, cx| turn(cx))
                .into_any_element()
        }
    }
}

fn paint_block(
    markdown: &Markdown,
    block: usize,
    origin: Point<Pixels>,
    hovering: bool,
    system: &mut TextSystem,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(palette) = markdown.palette else {
        return;
    };
    let laid = markdown.placed[block].laid.clone();
    let mask = window.content_mask().bounds;
    let top = f32::from(mask.top() - origin.y) - OVERSCAN;
    let bottom = f32::from(mask.bottom() - origin.y) + OVERSCAN;
    let shows = |rect: &Rect| rect.y < bottom && rect.y + rect.height > top;
    let selected = markdown.selected();
    let parts = std::iter::once(None).chain((0..laid.scrolls.len()).map(Some));
    for scroll in parts {
        let clip = scroll.map(|scroll| ContentMask {
            bounds: place(laid.scrolls[scroll].rect, origin),
        });
        let origin = origin - point(px(markdown.offset(block, scroll)), px(0.));
        window.with_content_mask(clip, |window| {
            let shapes = laid.shapes.iter().filter(|shape| shape.scroll == scroll);
            for shape in shapes.filter(|shape| shows(&shape.rect)) {
                paint_shape(shape, origin, window);
            }
            if scroll.is_none() {
                for (x, y, label) in &laid.labels {
                    system.paint(label, origin + point(px(*x), px(*y)), window);
                }
            }
            for (index, leaf) in laid.leaves.iter().enumerate() {
                if leaf.scroll != scroll || !shows(&leaf.rect) {
                    continue;
                }
                let origin = origin + point(px(leaf.rect.x), px(leaf.rect.y));
                let paragraph = leaf.paragraph(system);
                let chips = leaf.chips.iter().cloned();
                for rect in chips.flat_map(|chip| paragraph.selection_rects(chip)) {
                    let chip = Rect {
                        y: rect.y + rect.height / 2. - 7.5,
                        height: 17.,
                        ..rect
                    };
                    let bounds = place(chip, origin);
                    window.paint_quad(fill(bounds, palette.subtle).corner_radii(px(4.)));
                }
                if let Some((from, to)) = selected
                    && let Some(range) = select::part((block, index), leaf.len(), from, to)
                {
                    let mut rects = paragraph.selection_rects(range.clone());
                    let line = matches!(leaf.body, Body::Line(..)) && to > from;
                    if range.is_empty() && line && leaf.len() == 0 {
                        // An empty line of code within the selection.
                        rects = vec![Rect {
                            x: 0.,
                            y: 0.,
                            width: 4.,
                            height: leaf.rect.height,
                        }];
                    }
                    for rect in rects {
                        window.paint_quad(fill(place(rect, origin), palette.selection));
                    }
                }
                system.paint(&paragraph, origin, window);
                for object in paragraph.objects() {
                    let bounds = place(object.rect, origin);
                    let image = laid.images.iter().find(|url| image_id(url) == object.id);
                    let image = image.and_then(|url| markdown.images.get(url)?.clone());
                    if let Some(image) = image {
                        let _ =
                            window.paint_image(bounds, bounds, Default::default(), image, 0, false);
                    } else if let Some(Some(figure)) = system.figures.get(&object.id).cloned() {
                        let rect = object.rect;
                        // Its baseline stays where the line has it.
                        let depth = if rect.height == 0. { 0. } else { figure.depth };
                        let baseline = rect.y + rect.height - depth;
                        let own = Rect {
                            y: baseline - figure.height + figure.depth,
                            height: figure.height,
                            ..rect
                        };
                        figure.paint(place(own, origin), palette.text.into(), window, cx);
                    }
                }
            }
        });
        if let Some(scroll) = scroll.filter(|_| hovering) {
            let area = &laid.scrolls[scroll];
            let (width, content) = (area.rect.width, area.content);
            let length = (width * width / content).max(24.);
            let way = markdown.offset(block, Some(scroll)) / (content - width).max(1.);
            let thumb = Rect {
                x: area.rect.x + way * (width - length),
                y: area.rect.y + area.rect.height - 6.,
                width: length,
                height: 4.,
            };
            let origin = origin + point(px(markdown.offset(block, Some(scroll))), px(0.));
            let color = gpui_kit::Rgba {
                a: 0.2,
                ..palette.text
            };
            window.paint_quad(fill(place(thumb, origin), color).corner_radii(px(2.)));
        }
    }
}

fn paint_shape(shape: &Shape, origin: Point<Pixels>, window: &mut Window) {
    let bounds = place(shape.rect, origin);
    match shape.kind {
        ShapeKind::Fill(color) => window.paint_quad(fill(bounds, color)),
        ShapeKind::Frame {
            fill: color,
            edge,
            radius,
        } => window.paint_quad(quad(
            bounds,
            px(radius),
            color,
            px(1.),
            edge,
            Default::default(),
        )),
        ShapeKind::Check(color) => {
            let mut path = PathBuilder::stroke(px(1.6));
            let at = |x: f32, y: f32| bounds.origin + point(px(x), px(y));
            path.move_to(at(4., 8.3));
            path.line_to(at(6.8, 11.));
            path.line_to(at(12., 5.4));
            if let Ok(path) = path.build() {
                window.paint_path(path, rgba(color.into()));
            }
        }
    }
}

impl Page {
    fn listen(&self, hitbox: &Hitbox, window: &mut Window) {
        let (markdown, area) = (self.markdown.clone(), hitbox.clone());
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
                return;
            }
            markdown.update(cx, |markdown, cx| {
                if !area.is_hovered(window) {
                    if markdown.selection.take().is_some() {
                        cx.notify();
                    }
                    return;
                }
                let clicks = event.click_count.clamp(1, 3);
                let hit =
                    TextSystem::with(cx, |system, _| markdown.hit(event.position, clicks, system));
                let Some((from, to)) = hit else {
                    return;
                };
                markdown.clicks = clicks;
                match markdown.selection.filter(|_| event.modifiers.shift) {
                    Some((anchor, _)) => {
                        markdown.dragged = Some((anchor, anchor));
                        markdown.drag_to(event.position, cx);
                    }
                    None => {
                        markdown.dragged = Some((from, to));
                        markdown.selection = Some((from, to));
                    }
                }
                cx.notify();
            });
        });

        let (markdown, area) = (self.markdown.clone(), hitbox.clone());
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble {
                return;
            }
            let hovering = area.is_hovered(window);
            markdown.update(cx, |markdown, cx| {
                if markdown.dragged.is_some() {
                    let before = markdown.selection;
                    markdown.drag_to(event.position, cx);
                    if markdown.selection != before {
                        cx.notify();
                    }
                    return;
                }
                if !hovering && markdown.hovered.is_none() {
                    return;
                }
                let hovered = TextSystem::with(cx, |system, _| {
                    let link = hovering.then(|| markdown.link_at(event.position, system));
                    link.flatten()
                });
                if hovered != markdown.hovered {
                    cx.notify();
                }
            });
        });

        let (markdown, area) = (self.markdown.clone(), hitbox.clone());
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
                return;
            }
            let follow = markdown.update(cx, |markdown, cx| {
                markdown.dragged.take()?;
                cx.notify();
                if markdown.selected().is_some() || !area.is_hovered(window) {
                    return None;
                }
                let found =
                    TextSystem::with(cx, |system, _| markdown.link_at(event.position, system));
                let (block, leaf, link) = found?;
                let target = markdown.placed[block].laid.leaves[leaf].links[link]
                    .1
                    .clone();
                markdown.follow_note(&target);
                Some((target, markdown.open_link.clone()))
            });
            if let Some((Target::Address(url), open)) = follow {
                follow_link(&url, open, window, cx);
            }
        });

        let (markdown, area) = (self.markdown.clone(), hitbox.clone());
        window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || !area.should_handle_scroll(window) {
                return;
            }
            let delta = event.delta.pixel_delta(px(22.));
            if delta.x.abs() <= delta.y.abs() {
                return;
            }
            let by = delta.x.into();
            let moved = markdown.update(cx, |markdown, cx| {
                let moved = markdown.scroll_by(event.position, by);
                if moved {
                    cx.notify();
                }
                moved
            });
            if moved {
                cx.stop_propagation();
            }
        });
    }
}

/// Opens an address the reader clicked on. Addresses are checked when the text
/// is read; this is the last gate before another program gets them.
pub(super) fn follow_link(url: &str, open: Option<OpenLink>, window: &mut Window, cx: &mut App) {
    let scheme = url
        .split(':')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !matches!(scheme.as_str(), "http" | "https" | "mailto") {
        return;
    }
    match open {
        Some(open) => open(url, window, cx),
        None => cx.open_url(url),
    }
}
