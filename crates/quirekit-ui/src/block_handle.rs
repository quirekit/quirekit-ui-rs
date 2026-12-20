//! The handle beside a block of a document, which moves it and opens its menu.
use crate::{Controls, IconName, Tone, hold::close_hand, mix};
use gpui_kit::{
    App, ClickEvent, Div, Entity, FontWeight, Interactivity, Pixels, Point, Rgba, Role,
    SharedString, Stateful, TestSupportExt, Window,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};

/// The color of a block's kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BlockTone {
    /// Blue.
    Blue,
    /// Indigo.
    Indigo,
    /// Green.
    Green,
    /// Orange.
    Orange,
    /// Teal.
    Teal,
    /// Purple.
    Purple,
    /// Gray.
    #[default]
    Neutral,
}

/// What a handle says about the kind of its block.
enum Mark {
    Badge(SharedString),
    Icon(IconName),
}

/// A small handle with the kind of the block and a grip. The host places it
/// and binds what a click and a drag do, with `on_click` and `on_drag`.
#[derive(IntoElement)]
pub struct BlockHandle {
    ui: Controls,
    label: SharedString,
    base: Stateful<Div>,
    mark: Option<Mark>,
    tone: BlockTone,
    open: bool,
    compact: bool,
}

impl Controls {
    /// `label` names the block and what the handle does, such as 二级标题，拖动移动.
    pub fn block_handle(
        self,
        id: impl Into<gpui_kit::ElementId>,
        label: impl Into<SharedString>,
    ) -> BlockHandle {
        BlockHandle {
            ui: self,
            label: label.into(),
            base: div().id(id),
            mark: None,
            tone: BlockTone::Neutral,
            open: false,
            compact: false,
        }
    }
}

impl BlockHandle {
    setters! {
        /// The color of the block’s type.
        value tone: BlockTone;
        /// Whether its menu shows.
        value open: bool;
        /// Whether it leaves out the grip, where there is no room for it.
        value compact: bool;
    }

    /// Name the kind in a letter or two, such as H2.
    pub fn badge(mut self, text: impl Into<SharedString>) -> Self {
        self.mark = Some(Mark::Badge(text.into()));
        self
    }

    /// Show the kind by a symbol.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.mark = Some(Mark::Icon(icon));
        self
    }

    /// Run when it is pressed.
    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.base = self.base.on_click(click);
        self
    }

    /// Drag `value`, shown under the pointer by `preview`.
    pub fn on_drag<T: 'static, W: 'static + Render>(
        mut self,
        value: T,
        preview: impl Fn(&T, Point<Pixels>, &mut Window, &mut App) -> Entity<W> + 'static,
    ) -> Self {
        self.base = self.base.on_drag(value, move |value, at, window, cx| {
            close_hand(window, cx);
            preview(value, at, window, cx)
        });
        self
    }

    fn ink(&self) -> Rgba {
        let colors = self.ui.colors;
        let tone = |tone| colors.tone(tone).solid;
        match self.tone {
            BlockTone::Blue => tone(Tone::Info),
            BlockTone::Indigo => tone(Tone::Primary),
            BlockTone::Green => tone(Tone::Success),
            BlockTone::Orange => tone(Tone::Warning),
            BlockTone::Teal => mix(tone(Tone::Info), tone(Tone::Success), 0.5),
            BlockTone::Purple => mix(tone(Tone::Info), tone(Tone::Danger), 0.5),
            BlockTone::Neutral => colors.aside(),
        }
    }
}

impl InteractiveElement for BlockHandle {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl StatefulInteractiveElement for BlockHandle {}

impl RenderOnce for BlockHandle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let ink = self.ink();
        let mark = self.mark.map(|mark| match mark {
            Mark::Badge(text) => div()
                .text_size(px(12.))
                .line_height(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(text)
                .into_any_element(),
            Mark::Icon(icon) => Icon::new(icon).with_size(px(16.)).into_any_element(),
        });
        self.base
            .test_support()
            .role(Role::Button)
            .aria_label(self.label)
            .aria_expanded(self.open)
            .tab_index(0)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(1.))
            .w(px(if self.compact { 24. } else { 42. }))
            .h(px(24.))
            .when(!self.compact, |s| s.pl(px(1.)).pr(px(2.)))
            .rounded(px(6.))
            .border_1()
            .border_color(colors.rule())
            .bg(if self.open {
                colors.overlay_hover
            } else {
                colors.choice.page
            })
            .hover(|s| s.bg(colors.overlay_hover))
            .focus_visible(|s| s.shadow(colors.inner_ring()))
            .cursor_grab()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .min_w(px(22.))
                    .text_color(ink)
                    .children(mark),
            )
            .when(!self.compact, |s| {
                s.child(
                    Icon::new(IconName::GripVertical)
                        .with_size(px(16.))
                        .flex_none()
                        .text_color(colors.muted),
                )
            })
    }
}
