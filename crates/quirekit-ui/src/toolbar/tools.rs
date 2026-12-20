//! Toolbar buttons that open something, sized as the web toolbar's: a menu
//! button shows its icon and a small arrow together, a split button runs its
//! action on the left and opens more on the right. A style made with
//! [`ToolStyle::labeled`] adds their names.

use crate::{AccentIcon, Button, IconName, MathIcon, ToolStyle};
use gpui_kit::{
    AnyElement, App, ClickEvent, Div, ElementId, Hsla, Pixels, SharedString, TestSupportExt,
    Window,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px, transparent_black,
};

/// Room beside the content of a button with a label.
const LABEL_INSET: Pixels = px(6.);

/// The icon of a toolbar button: a plain one, or one that shows the color
/// the button applies.
pub enum ToolIcon {
    /// An icon in the color of the text.
    Plain(IconName),
    /// The color is 0xRRGGBB.
    Accent(IconName, u32),
    /// A kind of formula.
    #[doc(hidden)]
    Math(MathIcon),
}

#[doc(hidden)]
impl From<MathIcon> for ToolIcon {
    fn from(icon: MathIcon) -> Self {
        Self::Math(icon)
    }
}

impl From<IconName> for ToolIcon {
    fn from(icon: IconName) -> Self {
        Self::Plain(icon)
    }
}

impl ToolIcon {
    fn draw(self, style: ToolStyle) -> AnyElement {
        match self {
            Self::Plain(icon) => Icon::new(icon)
                .with_size(style.icon())
                .flex_none()
                .into_any_element(),
            Self::Math(icon) => Icon::empty()
                .path(icon.path())
                .with_size(style.icon())
                .flex_none()
                .into_any_element(),
            Self::Accent(icon, color) => AccentIcon::document(icon, color, style)
                .size(style.icon())
                .into_any_element(),
        }
    }
}

/// What a button shows before any arrow, named by `label` where `style` says
/// so.
fn face(icon: ToolIcon, label: &SharedString, style: ToolStyle) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(icon.draw(style))
        .when(style.labeled, |s| {
            s.text_size(px(13.))
                .font_weight(crate::MEDIUM)
                .whitespace_nowrap()
                .child(label.clone())
        })
}

/// A button that runs an action: its icon, with its name beside it where
/// `style` says so.
pub fn action_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon: impl Into<ToolIcon>,
    style: impl Into<ToolStyle>,
) -> Button {
    let (label, style) = (label.into(), style.into());
    let content = face(icon.into(), &label, style).justify_center();
    let button = Button::tool(id.into(), label, content)
        .h(style.target)
        .quiet(style.labeled);
    if style.labeled {
        button.px(LABEL_INSET)
    } else {
        button.w(style.target)
    }
}

fn chevron(style: ToolStyle) -> Icon {
    Icon::new(IconName::ChevronDown)
        .with_size(style.icon().min(px(16.)))
        .flex_none()
}

/// Surfaces and ink of one half of a split button; `open` keeps the pressed
/// surface on while its popup shows.
fn paint(style: ToolStyle, open: bool, available: bool) -> [Hsla; 4] {
    let tool = style.colors.tool();
    let clear = transparent_black();
    if !available {
        return [clear, clear, clear, tool.disabled.into()];
    }
    let pressed = tool.pressed.into();
    let rest = if open { pressed } else { clear };
    [rest, pressed, pressed, tool.ink.into()]
}

/// A toolbar button that only opens a menu or a panel: the icon and a small
/// arrow, centered together. Pass it to `Controls::menu` or
/// `Controls::popover`.
pub fn menu_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon: impl Into<ToolIcon>,
    style: impl Into<ToolStyle>,
) -> Button {
    let (label, style) = (label.into(), style.into());
    let content = div()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(4.))
        .child(face(icon.into(), &label, style))
        .child(chevron(style));
    let button = Button::tool(id.into(), label, content)
        .h(style.target)
        .quiet(style.labeled);
    if style.labeled {
        button.px(LABEL_INSET)
    } else {
        button.w(style.target + style.arrow())
    }
}

type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type Open = Box<dyn FnOnce(Button) -> AnyElement>;

/// Two buttons drawn as one: the left half applies the value its icon shows,
/// the right half opens the other values and looks pressed while they show.
#[derive(IntoElement)]
pub struct ToolSplit {
    id: ElementId,
    label: SharedString,
    more: SharedString,
    icon: ToolIcon,
    style: ToolStyle,
    pressed: Option<bool>,
    action_disabled: bool,
    more_disabled: bool,
    click: Option<Click>,
    open: Option<Open>,
}

/// A split toolbar button. `more` names the right half, such as 选择字体颜色.
pub fn tool_split(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    more: impl Into<SharedString>,
    icon: impl Into<ToolIcon>,
    style: impl Into<ToolStyle>,
) -> ToolSplit {
    ToolSplit {
        id: id.into(),
        label: label.into(),
        more: more.into(),
        icon: icon.into(),
        style: style.into(),
        pressed: None,
        action_disabled: false,
        more_disabled: false,
        click: None,
        open: None,
    }
}

impl ToolSplit {
    /// Whether the selection has what the left half applies. The selected face
    /// covers both halves.
    pub fn toggled(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    /// Show it as unavailable and ignore input.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.action_disabled = disabled;
        self.more_disabled = disabled;
        self
    }

    /// Disable the left half only.
    pub fn action_disabled(mut self, disabled: bool) -> Self {
        self.action_disabled = disabled;
        self
    }

    /// Disable the right half only.
    pub fn more_disabled(mut self, disabled: bool) -> Self {
        self.more_disabled = disabled;
        self
    }

    /// Run when it is pressed.
    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Box::new(click));
        self
    }

    /// Wrap the right half in what it opens: `open` receives it as the trigger
    /// for `Controls::menu` or `Controls::popover`.
    pub fn opens<E: IntoElement>(mut self, open: impl FnOnce(Button) -> E + 'static) -> Self {
        self.open = Some(Box::new(|trigger| open(trigger).into_any_element()));
        self
    }
}

impl RenderOnce for ToolSplit {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let opened = window.use_keyed_state((self.id.clone(), "opened"), cx, |_, _| false);
        let open = *opened.read(cx);
        let style = self.style;
        let tool = style.colors.tool();
        let on = self.pressed == Some(true);
        let available = !(self.action_disabled && self.more_disabled);
        let content = face(self.icon, &self.label, style);
        let action = Button::painted(
            (self.id.clone(), "action").into(),
            self.label,
            paint(style, false, !self.action_disabled),
            content,
        )
        .h(style.target)
        .map(|button| match style.labeled {
            true => button.px(LABEL_INSET),
            false => button.w(style.target),
        })
        .joined(true, false)
        .disabled(self.action_disabled)
        .when_some(self.pressed, |button, pressed| button.toggled(pressed))
        .when_some(self.click, |button, click| button.on_click(click));
        let more = Button::painted(
            (self.id.clone(), "more").into(),
            self.more,
            paint(style, open, !self.more_disabled),
            chevron(style),
        )
        .h(style.target)
        .w(style.arrow())
        .joined(false, true)
        .report_open(opened)
        .disabled(self.more_disabled);
        div()
            .id(self.id)
            .test_support()
            .flex()
            .flex_none()
            .items_center()
            .rounded(px(4.))
            .when(on, |s| s.bg(tool.selected))
            .when(open && !on, |s| s.bg(tool.hover))
            .when(available && !on, |s| s.hover(|s| s.bg(tool.hover)))
            .child(action)
            .child(match self.open {
                Some(open) => open(more),
                None => more.into_any_element(),
            })
    }
}
