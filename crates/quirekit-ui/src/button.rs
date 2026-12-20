use crate::{
    AccentIcon, Colors, IconName, Tone, ToolStyle, Tooltip, icons::button_spinner, theme::mix,
    toolbar::action_button,
};
use gpui_kit::{
    App, BoxShadow, ClickEvent, ElementId, Entity, FocusHandle, Hsla, Pixels, Rgba, SharedString,
    StyleRefinement, Window,
    component::{
        Disableable, Icon, Selectable, Sizable,
        button::{Button as NativeButton, ButtonCustomVariant, ButtonVariants},
    },
    div, point,
    prelude::*,
    px, transparent_black,
};

/// How a button is painted. `ButtonKind` covers the common pairs of tone and look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonLook {
    /// Filled with the tone.
    Solid,
    /// A light face lifted off the page, for the everyday action on a desktop surface.
    Raised,
    /// A line around a plain face.
    Outline,
    /// A light face of the tone.
    #[default]
    Soft,
    /// No face until the pointer arrives.
    Ghost,
    /// A label without a face. It is underlined on hover.
    Text,
    /// Text without padding, for use inside a sentence.
    Link,
}

#[derive(Clone, Copy)]
pub(crate) struct Face {
    pub colors: Colors,
    pub tone: Tone,
    pub look: ButtonLook,
}

impl Face {
    /// Resting, hovered and pressed surfaces, followed by the label.
    fn paint(self) -> [Hsla; 4] {
        let tone = self.colors.tone(self.tone);
        let clear = transparent_black();
        match self.look {
            ButtonLook::Solid => [
                tone.solid.into(),
                tone.solid_hover.into(),
                tone.solid_pressed.into(),
                tone.on_solid.into(),
            ],
            ButtonLook::Soft => [
                tone.soft.into(),
                tone.soft_hover.into(),
                tone.soft_pressed.into(),
                tone.text.into(),
            ],
            ButtonLook::Raised => {
                let face = self.colors.raised_face();
                [
                    face.into(),
                    mix(face, tone.soft, 0.55).into(),
                    tone.soft.into(),
                    tone.text.into(),
                ]
            }
            ButtonLook::Outline | ButtonLook::Ghost => [
                clear,
                tone.soft.into(),
                tone.soft_hover.into(),
                tone.text.into(),
            ],
            ButtonLook::Text | ButtonLook::Link => [clear, clear, clear, tone.text.into()],
        }
    }

    /// The surface while nothing happens.
    pub(crate) fn rest(self, disabled: bool) -> Hsla {
        use ButtonLook::*;
        match self.look {
            Solid | Raised | Soft | Outline if disabled => {
                self.colors.choice.disabled_surface.into()
            }
            _ => self.paint()[0],
        }
    }

    /// The outline, of a look that has one.
    pub(crate) fn edge(self, disabled: bool) -> Option<Rgba> {
        use ButtonLook::*;
        match self.look {
            Outline | Solid | Soft if disabled => Some(self.colors.choice.disabled_edge),
            Outline => Some(self.colors.tone(self.tone).edge),
            _ => None,
        }
    }

    pub(crate) fn shadow(self, disabled: bool) -> Vec<BoxShadow> {
        match self.look {
            ButtonLook::Solid if !disabled => self.colors.lit(self.colors.tone(self.tone).solid),
            ButtonLook::Raised if !disabled => self.colors.raised(),
            _ => Vec::new(),
        }
    }
}

/// Keep the button's cursor in sync with activation, regardless of builder order.
/// The component adds no layout node, so a trigger keeps the native focus identity.
#[derive(IntoElement)]
pub struct Button {
    inner: NativeButton,
    disabled: bool,
    loading: bool,
    tip: Option<Tooltip>,
    label: Option<SharedString>,
    /// What is said quietly after the label.
    aside: Option<SharedString>,
    trailing: Option<IconName>,
    face: Option<Face>,
    /// Text size, and the symbol before the label, of a button with a face.
    font: Option<Pixels>,
    glyph: Option<IconName>,
    /// Half of a button that draws the face they share.
    half: bool,
    /// Drawn as a field that opens a list.
    field: bool,
    /// Resting, hovered and pressed surfaces, then the ink, in place of a face.
    paint: Option<[Hsla; 4]>,
    /// Whether an icon button is on; its colors follow the current theme.
    tool: Option<bool>,
    /// Told whether what the button opens is open.
    opened: Option<Entity<bool>>,
}

impl Button {
    pub(crate) fn new(inner: NativeButton) -> Self {
        Self {
            inner,
            disabled: false,
            loading: false,
            tip: None,
            label: None,
            aside: None,
            trailing: None,
            face: None,
            font: None,
            glyph: None,
            half: false,
            field: false,
            paint: None,
            tool: None,
            opened: None,
        }
    }

    pub(crate) fn faced(
        inner: NativeButton,
        colors: Colors,
        tone: Tone,
        look: ButtonLook,
        font: Pixels,
    ) -> Self {
        Self {
            font: Some(font),
            face: Some(Face { colors, tone, look }),
            ..Self::new(inner)
        }
    }

    /// Square the edges that meet a neighbor in a button group.
    pub(crate) fn joined(mut self, first: bool, last: bool) -> Self {
        let none = px(0.);
        if !first {
            self.inner = self.inner.rounded_tl(none).rounded_bl(none);
        }
        if !last {
            self.inner = self.inner.rounded_tr(none).rounded_br(none);
        }
        self
    }

    /// Leave the resting face, its outline and its shadow to what is around it.
    pub(crate) fn half(mut self) -> Self {
        self.half = true;
        self
    }

    /// Change the meaning of the button without changing its weight.
    pub fn tone(mut self, tone: Tone) -> Self {
        if let Some(face) = &mut self.face {
            face.tone = tone;
        }
        self
    }

    /// Change the weight of the button without changing its meaning.
    pub fn look(mut self, look: ButtonLook) -> Self {
        if let Some(face) = &mut self.face {
            face.look = look;
        }
        self
    }

    /// Keep the symbol small inside a mark that is shorter than a control.
    pub(crate) fn xsmall_icon(mut self) -> Self {
        self.inner = self.inner.xsmall();
        self
    }

    /// Say something quietly after the label, such as how many there are.
    pub fn aside(mut self, text: impl Into<SharedString>) -> Self {
        self.aside = Some(text.into());
        self
    }

    /// Show an icon after the label.
    pub fn trailing(mut self, icon: IconName) -> Self {
        self.trailing = Some(icon);
        self
    }

    /// Spread the label and a down arrow over a fixed width, like a select.
    /// `room` is kept free before the arrow, for a button that lies over it.
    pub(crate) fn field(mut self, name: String, width: Pixels, room: Pixels, muted: bool) -> Self {
        let ink = self.face.filter(|_| !self.disabled).map(|face| {
            if muted {
                face.colors.muted
            } else {
                face.colors.text
            }
        });
        self.field = true;
        let pad = px(8.);
        let label = self.label.take().unwrap_or_default();
        self.inner = self.inner.accessibility_label(name).w(width).px(pad).child(
            div()
                .w(width - pad * 2.)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.))
                .when_some(self.font, |s, font| s.text_size(font))
                .when_some(ink, |s, ink| s.text_color(ink))
                .child(div().flex_1().min_w_0().truncate().child(label))
                .child(
                    Icon::new(IconName::ChevronDown)
                        .ml(room)
                        .with_size(px(16.))
                        .flex_none()
                        .when_some(self.face, |s, face| s.text_color(face.colors.aside())),
                ),
        );
        self
    }

    /// Keep `opened` at whether the popup of this trigger is open, for a
    /// parent that draws the button as part of itself.
    pub(crate) fn report_open(mut self, opened: Entity<bool>) -> Self {
        self.opened = Some(opened);
        self
    }

    /// A button of `content` only, named by `label`, that paints its own surfaces.
    pub(crate) fn painted(
        id: ElementId,
        label: SharedString,
        paint: [Hsla; 4],
        content: impl IntoElement,
    ) -> Self {
        let mut button = Self::new(
            NativeButton::new(id)
                .rounded(px(4.))
                .px_0()
                .tab_stop(true)
                .accessibility_label(label.clone())
                .child(content),
        );
        button.paint = Some(paint);
        button.tooltip(label)
    }

    /// An icon button with its own content.
    pub(crate) fn tool(id: ElementId, label: SharedString, content: impl IntoElement) -> Self {
        let mut button = Self::painted(id, label, [transparent_black(); 4], content);
        button.paint = None;
        button.tool = Some(false);
        button
    }

    pub(crate) fn ink(id: ElementId, label: SharedString, symbol: AccentIcon) -> Self {
        Self::new(
            NativeButton::new(id)
                .ghost()
                .rounded(px(4.))
                .px_0()
                .tab_stop(true)
                .accessibility_label(label.clone())
                .child(symbol),
        )
        .tooltip(label)
    }

    /// Show it as unavailable and ignore input.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Show progress in place of the icon and ignore presses.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Change the text.
    pub fn label(mut self, text: impl Into<SharedString>) -> Self {
        self.label = Some(text.into());
        self
    }

    /// Show an icon before the text.
    pub fn icon(mut self, icon: IconName) -> Self {
        if self.face.is_some() {
            self.glyph = Some(icon);
        } else {
            self.inner = self.inner.icon(icon);
        }
        self
    }

    /// Announce and draw it as on or off.
    pub fn toggled(mut self, pressed: bool) -> Self {
        self.inner = self.inner.toggled(pressed);
        self
    }

    /// Show no tooltip while `quiet`, such as over the panel it opened.
    pub(crate) fn quiet(mut self, quiet: bool) -> Self {
        if quiet {
            self.tip = None;
        }
        self
    }

    /// Name the action on hover. Add `Tooltip::shortcut` when a key is bound to it.
    pub fn tooltip(mut self, tip: impl Into<Tooltip>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    /// Append a down arrow to a button that opens a menu or a panel.
    pub fn caret(mut self) -> Self {
        self.inner = self.inner.dropdown_caret(true);
        self
    }

    /// Neither pointer nor keyboard can activate the button.
    pub(crate) fn inactive(&self) -> bool {
        self.disabled || self.loading
    }

    /// Leave it out of keyboard navigation, for a shortcut the keyboard does
    /// not need.
    pub(crate) fn pointer_only(mut self) -> Self {
        self.inner = self.inner.tab_stop(false);
        self
    }

    /// Use the host’s focus handle.
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.inner = self.inner.track_focus(handle);
        self
    }

    /// Run when it is pressed.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.inner = self.inner.on_click(handler);
        self
    }
}

impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl Selectable for Button {
    fn selected(mut self, selected: bool) -> Self {
        self.inner = self.inner.selected(selected);
        self
    }

    fn is_selected(&self) -> bool {
        self.inner.is_selected()
    }

    fn open(mut self, open: bool) -> Self {
        self.inner = self.inner.open(open);
        self
    }

    fn is_open(&self) -> bool {
        self.inner.is_open()
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let inactive = self.inactive();
        let Self {
            mut inner,
            disabled,
            loading,
            tip,
            label,
            aside,
            trailing,
            face,
            font,
            glyph,
            half,
            field,
            paint,
            tool,
            opened,
        } = self;
        let open = inner.is_open();
        let paint = match (paint, tool) {
            (Some(paint), _) => Some(paint),
            (None, Some(on)) => Some(tool_paint(Colors::current(cx), on || open, disabled)),
            (None, None) => None,
        };
        if let Some(opened) = opened
            && *opened.read(cx) != open
        {
            cx.defer(move |cx| {
                opened.update(cx, |state, cx| {
                    *state = open;
                    cx.notify();
                });
            });
        }
        let underlined =
            face.is_some_and(|face| matches!(face.look, ButtonLook::Text | ButtonLook::Link));
        if let Some([rest, hover, pressed, ink]) = paint {
            inner = inner.custom(
                ButtonCustomVariant::new(cx)
                    .color(rest)
                    .foreground(ink)
                    .hover(hover)
                    .active(pressed),
            );
            // The variant alone paints its resting color almost clear.
            if inner.style().background.is_none() {
                inner = inner.bg(rest);
            }
        }
        if let Some(face) = face {
            let [_, mut hover, pressed, mut ink] = face.paint();
            let mut rest = face.rest(disabled);
            let mut edge = face.edge(disabled);
            if field && !disabled {
                edge = edge.map(|_| face.colors.outline);
            }
            if disabled {
                ink = face.colors.choice.disabled_text.into();
            }
            if half {
                edge = None;
                rest = transparent_black();
                if open {
                    (rest, hover) = (pressed, pressed);
                }
            }
            inner = inner.custom(
                ButtonCustomVariant::new(cx)
                    .color(rest)
                    .foreground(ink)
                    .hover(hover)
                    .active(pressed),
            );
            // A caller's own colors win over the tone while the button is available.
            if disabled || inner.style().background.is_none() {
                inner = inner.bg(rest);
            }
            if disabled || inner.style().text.color.is_none() {
                inner = inner.text_color(ink);
            }
            let shadow = face.shadow(disabled);
            if !half && !shadow.is_empty() && inner.style().box_shadow.is_none() {
                inner = inner.shadow(shadow);
            }
            if let Some(edge) = edge {
                inner = inner.shadow(vec![BoxShadow {
                    color: edge.into(),
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(0.),
                    spread_radius: px(1.),
                    inset: true,
                }]);
            }
            if face.look == ButtonLook::Link {
                inner = inner.px_0().h_auto().rounded(px(0.));
            }
        }
        let label_free = underlined || label.is_none() || font.is_none();
        if underlined {
            if let Some(glyph) = glyph {
                inner = inner.icon(glyph);
            }
            inner = inner.group("text-button").when_some(label, |s, label| {
                s.child(
                    div()
                        .when_some(font, |s, font| s.text_size(font))
                        .when(!inactive, |s| {
                            s.group_hover("text-button", |s| s.underline())
                        })
                        .child(label),
                )
            });
        } else if let (Some(label), Some(font)) = (&label, font) {
            let large = font > px(13.);
            inner = inner.child(
                div()
                    .flex()
                    .min_w_0()
                    .items_center()
                    .gap(px(if large { 6. } else { 4. }))
                    .text_size(font)
                    .when(!loading, |s| {
                        s.children(glyph.map(|icon| Icon::new(icon).with_size(px(16.)).flex_none()))
                    })
                    .child(div().min_w_0().truncate().child(label.clone()))
                    .children(aside.map(|text| {
                        let muted = Colors::current(cx).muted;
                        div().flex_none().text_color(muted).child(text)
                    }))
                    .children(trailing.map(|icon| Icon::new(icon).with_size(px(16.)).flex_none())),
            );
        } else if let Some(label) = label {
            inner = inner.label(label);
        } else if let Some(glyph) = glyph {
            inner = inner.icon(glyph);
        }
        let mut button = inner
            .when_some(trailing.filter(|_| label_free), |s, icon| {
                s.child(Icon::new(icon).with_size(px(16.)).flex_none())
            })
            .disabled(disabled)
            .loading(loading);
        if loading {
            let ink = button.style().text.color;
            button = button.icon(button_spinner(
                ink.unwrap_or(Colors::current(cx).text.into()),
            ));
        }
        if let Some(tip) = tip {
            button.interactivity().tooltip(tip.build());
        }
        match (loading, inactive) {
            // It is at work rather than out of reach.
            (true, _) => button.cursor_default(),
            (_, true) => button.cursor_not_allowed(),
            _ => button.cursor_pointer(),
        }
    }
}

/// Resting, hovered and pressed surfaces of an icon button, then its ink.
pub(crate) fn tool_paint(colors: Colors, on: bool, disabled: bool) -> [Hsla; 4] {
    let tool = colors.tool();
    let clear = transparent_black();
    if disabled {
        return [clear, clear, clear, tool.disabled.into()];
    }
    if on {
        let selected = tool.selected.into();
        return [selected, selected, selected, tool.ink.into()];
    }
    [
        clear,
        tool.hover.into(),
        tool.pressed.into(),
        tool.ink.into(),
    ]
}

/// An icon button with the same accessible name and tooltip. The host binds the action.
pub fn tool_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon: IconName,
) -> Button {
    let label = label.into();
    let mut button = Button::new(
        NativeButton::new(id)
            .rounded(px(4.))
            .icon(icon)
            .tab_stop(true)
            .accessibility_label(label.clone()),
    );
    button.tool = Some(false);
    button.tooltip(label)
}

/// Pressed state is controlled by the caller, including after undo or a selection change.
pub fn toggle_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon: IconName,
    pressed: bool,
    style: impl Into<ToolStyle>,
) -> Button {
    let style = style.into();
    let mut control = action_button(id, label, icon, style);
    control.inner = control.inner.selected(pressed);
    control.tool = Some(pressed);
    control.toggled(pressed)
}

/// A toggle drawn with its own content instead of an icon, such as a sample of the text it makes.
pub fn text_toggle(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    content: impl IntoElement,
    pressed: bool,
    style: impl Into<ToolStyle>,
) -> Button {
    let mut control = Button::tool(id.into(), label.into(), content);
    control.inner = control.inner.selected(pressed);
    control.tool = Some(pressed);
    control.size(style.into().target).toggled(pressed)
}
