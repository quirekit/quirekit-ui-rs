use super::{
    fade, hold_focus,
    pull::{self, Pull},
    shadows,
};
use crate::IconName;
use crate::{ButtonKind, Controls, tool_button};
use gpui_kit::{
    Animation, AnimationExt, AnyElement, App, ElementId, FocusHandle, FontWeight, Global,
    KeyBinding, MouseButton, NoAction, Pixels, SharedString, Size, TestSupportExt, Window, base,
    div, prelude::*, px,
};
use std::rc::Rc;

/// The content of a dialog without a main action.
const CONTENT: &str = "QuireDialogContent";

struct Bound;

impl Global for Bound {}

/// Binds the keys once per app.
pub(crate) fn bind(cx: &mut App) {
    if cx.has_global::<Bound>() {
        return;
    }
    cx.set_global(Bound);
    // Enter goes to the content as a plain key. Otherwise this dialog, or one
    // around it, would take it to confirm.
    cx.bind_keys([KeyBinding::new("enter", NoAction, Some(CONTENT))]);
}

type Action = Rc<dyn Fn(&mut Window, &mut App)>;

/// Maximum width. Height follows the content and never exceeds the window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogSize {
    /// A single question.
    Mini,
    /// A short form.
    #[default]
    Small,
    /// For a question or a few fields.
    Medium,
    /// For forms and longer content.
    Large,
}

impl DialogSize {
    fn width(self) -> f32 {
        match self {
            Self::Mini => 360.,
            Self::Small => 480.,
            Self::Medium => 640.,
            Self::Large => 880.,
        }
    }

    /// The width the content of a centered dialog has in `window`.
    #[doc(hidden)]
    pub fn content_width(self, window: &Window) -> Pixels {
        centered(self, window.viewport_size()) - px(2. * EDGE)
    }
}

/// Room between the edges of a dialog and what is in it.
const EDGE: f32 = 16.;

/// The width of a centered dialog in a window of the size `view`.
fn centered(size: DialogSize, view: Size<Pixels>) -> Pixels {
    px(size.width()).min(view.width - px(32.))
}

/// The window edge a drawer is attached to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The left edge.
    Start,
    /// The right edge.
    End,
    /// The top edge.
    Top,
    /// The bottom edge.
    Bottom,
}

/// A task that must finish before returning to the page. The host owns visibility.
#[derive(IntoElement)]
pub struct Dialog {
    ui: Controls,
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    open: bool,
    size: DialogSize,
    side: Option<Side>,
    bare: bool,
    fitted: bool,
    persistent: bool,
    /// Names the button in place of the close mark.
    cancel: Option<SharedString>,
    /// Whether the grip can be pulled down to close.
    pulls: bool,
    /// The widest the content gets.
    measure: Option<f32>,
    focus: Option<FocusHandle>,
    close: Action,
    confirm: Option<Action>,
    content: Vec<AnyElement>,
    footer: Vec<AnyElement>,
}

impl Controls {
    /// Render the dialog on every frame and change `open`, so it can restore focus on closing.
    pub fn dialog(
        self,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        open: bool,
        close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Dialog {
        Dialog {
            ui: self,
            id: id.into(),
            title: title.into(),
            description: None,
            open,
            size: DialogSize::default(),
            side: None,
            bare: false,
            fitted: false,
            persistent: false,
            cancel: None,
            pulls: false,
            measure: None,
            focus: None,
            close: Rc::new(close),
            confirm: None,
            content: Vec::new(),
            footer: Vec::new(),
        }
    }
}

impl Dialog {
    /// Text below the title.
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// How wide it is.
    pub fn size(mut self, size: DialogSize) -> Self {
        self.size = size;
        self
    }

    /// Attach the surface to a window edge, as a drawer that fills that edge.
    pub fn side(mut self, side: Side) -> Self {
        self.side = Some(side);
        self
    }

    /// Show only the content. The title stays available to assistive technology.
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// The content is a column that fits in the room there is, with a part of
    /// its own that scrolls, instead of scrolling as a whole.
    #[doc(hidden)]
    pub fn fitted(mut self) -> Self {
        self.fitted = true;
        self
    }

    /// Require an explicit choice. A press outside no longer closes the dialog.
    pub fn persistent(mut self, persistent: bool) -> Self {
        self.persistent = persistent;
        self
    }

    /// A sheet for a finger: a grip at the top, a button that says `cancel`,
    /// and content no wider than `measure`. The grip closes it when it `pulls`.
    pub(crate) fn sheet(
        mut self,
        cancel: impl Into<SharedString>,
        measure: f32,
        pulls: bool,
    ) -> Self {
        self.pulls = pulls;
        self.side = Some(Side::Bottom);
        self.cancel = Some(cancel.into());
        self.measure = Some(measure);
        self
    }

    /// Focus this control when the dialog opens instead of the dialog itself.
    pub fn initial_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Run the main action when Enter is pressed outside a button. Without one,
    /// the content gets the key.
    pub fn on_confirm(mut self, confirm: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.confirm = Some(Rc::new(confirm));
        self
    }

    /// Buttons at the end of the dialog, in reading order.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.footer.push(action.into_any_element());
        self
    }
}

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = hold_focus(&self.id, self.open, self.focus.as_ref(), window, cx);
        if !self.open {
            return div().into_any_element();
        }
        let ui = self.ui;
        let colors = ui.colors;
        let close = self.close;
        let pull = self.cancel.is_some().then(|| {
            let id = (self.id.clone(), "pull");
            window.use_keyed_state(id, cx, |_, _| Pull::default())
        });
        let down = pull
            .as_ref()
            .map_or(0., |pull| pull::offset(pull, window, cx));
        let gone = pull.as_ref().map_or(0., |pull| pull.read(cx).gone());
        let grab = pull.as_ref().filter(|_| self.pulls).map(|pull| {
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .child(pull::handle(pull, close.clone()))
        });
        let ruler = pull.as_ref().map(pull::ruler);
        let view = window.viewport_size();
        // Wider space at the sides centers content that is held to a measure.
        let spare = self.measure.map_or(px(0.), |measure| {
            ((view.width - px(measure)) / 2.).max(px(0.))
        });
        let edge = px(EDGE);
        let sides = edge + spare;
        let grip = self.cancel.is_some().then(|| {
            div()
                .flex()
                .flex_none()
                .justify_center()
                .pt(px(21.))
                .h(px(34.))
                .child(div().w(px(32.)).h(px(2.)).rounded_full().bg(colors.outline))
        });
        let cancel = self.cancel.clone();
        let heading = div()
            .flex()
            .flex_none()
            .items_start()
            .justify_between()
            .gap(px(16.))
            .px(sides)
            .map(|s| match grip.is_some() {
                true => s,
                false => s.pt(px(16.)),
            })
            .child(
                div()
                    .min_w_0()
                    .when(grip.is_some(), |s| s.pt(px(10.)))
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(px(16.))
                            .line_height(px(24.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.title.clone()),
                    )
                    .when_some(self.description.clone(), |s, text| {
                        s.child(
                            div()
                                .text_size(px(13.))
                                .line_height(px(21.))
                                .text_color(colors.aside())
                                .child(text),
                        )
                    }),
            )
            .child({
                let close = close.clone();
                match cancel {
                    Some(text) => ui
                        .button("dialog-close", text, ButtonKind::Neutral)
                        .h(px(44.))
                        .flex_none(),
                    None => tool_button(
                        "dialog-close",
                        crate::locale().common.close,
                        IconName::Close,
                    )
                    .size(ui.height())
                    .mt(px(-2.))
                    .mr(px(-6.))
                    .text_color(colors.menu_ink()),
                }
                .on_click(move |_, window, cx| close(window, cx))
            });
        let body = (!self.content.is_empty()).then(|| {
            div()
                .id("dialog-body")
                .flex_1()
                .min_h_0()
                .when(!self.bare, |s| s.px(sides).pt(edge))
                .map(|s| match self.fitted {
                    true => s.flex().flex_col(),
                    false => s.when(!self.bare, |s| s.overflow_y_scroll()),
                })
                .text_size(px(14.))
                .line_height(px(22.))
                .children(self.content)
        });
        let footer = (!self.footer.is_empty()).then(|| {
            div()
                .flex()
                .flex_none()
                .flex_wrap()
                .justify_end()
                .gap(px(6.))
                .px(sides)
                .pt(edge)
                .children(self.footer)
        });
        let panel = div()
            .id("dialog-panel")
            .test_support()
            .occlude()
            .flex()
            .flex_col()
            .map(|s| attach(s, self.side, self.size, view))
            .when(!self.bare, |s| s.pb(edge))
            .when(self.confirm.is_none(), |s| {
                s.key_context(CONTENT).on_key_down(|event, _, cx| {
                    // The page below does not answer it either.
                    if event.keystroke.key == "enter" {
                        cx.stop_propagation();
                    }
                })
            })
            .bg(colors.overlay)
            .text_color(colors.text)
            .text_size(ui.font_size())
            .shadow(shadows(colors, true))
            .children(grip)
            .when(!self.bare, |s| s.child(heading))
            .children(body)
            .children(footer)
            .children(grab)
            .children(ruler);
        let confirm = self.confirm;
        let surface = focus.clone();
        let dismiss = (!self.persistent).then(|| close.clone());
        base::Dialog::new(cx)
            .focus_handle(focus)
            .accessibility_label(self.title)
            .when_some(self.description, |s, text| {
                s.accessibility_description(text)
            })
            .on_cancel(move |_, window, cx| {
                close(window, cx);
                false
            })
            .on_ok(move |_, window, cx| {
                let typing = window
                    .context_stack()
                    .last()
                    .is_some_and(|context| context.contains("Input"));
                if !typing && !surface.is_focused(window) {
                    // Enter belongs to the focused button, which may be the one that cancels.
                    cx.propagate();
                } else if let Some(confirm) = &confirm {
                    confirm(window, cx);
                }
                // The host decides when a confirmed dialog closes.
                false
            })
            .backdrop(fade(
                div()
                    .id("dialog-scrim")
                    .size_full()
                    // The page below neither scrolls nor answers the pointer.
                    .occlude()
                    .on_any_mouse_down(move |event, window, cx| {
                        cx.stop_propagation();
                        if event.button == MouseButton::Left
                            && let Some(close) = &dismiss
                        {
                            close(window, cx);
                        }
                    })
                    .bg(colors.scrim)
                    .opacity(1. - gone),
                "scrim-enter",
                crate::motion::OVERLAY,
                cx,
            ))
            .popup(enter(panel, self.side, px(down), cx))
            .into_any_element()
    }
}

/// Size the surface and leave a margin on the sides that face the page.
fn attach<E: Styled + FluentBuilder>(
    panel: E,
    side: Option<Side>,
    size: DialogSize,
    view: Size<Pixels>,
) -> E {
    let round = px(12.);
    match side {
        None => panel
            .w(centered(size, view))
            .max_h(view.height - px(32.))
            .rounded(round),
        Some(side @ (Side::Start | Side::End)) => panel
            .absolute()
            .top_0()
            .bottom_0()
            .w(px(size.width()).min(view.width - px(40.)))
            .map(|s| match side {
                Side::Start => s.left_0().rounded_r(round),
                _ => s.right_0().rounded_l(round),
            }),
        Some(side) => panel
            .absolute()
            .left_0()
            .right_0()
            .max_h(view.height * 0.8)
            .map(|s| match side {
                Side::Top => s.top_0().rounded_b(round),
                _ => s.bottom_0().rounded_t(round),
            }),
    }
}

/// A drawer travels a short way from its edge, and is `down` from it while
/// pulled. A centered dialog only fades.
fn enter<E: IntoElement + Styled + 'static>(
    panel: E,
    side: Option<Side>,
    down: Pixels,
    cx: &App,
) -> AnyElement {
    let panel = match side {
        Some(Side::Bottom) => panel.bottom(-down),
        _ => panel,
    };
    let Some(side) = side.filter(|_| !cx.reduce_motion()) else {
        return fade(panel, "dialog-enter", crate::motion::OVERLAY, cx);
    };
    panel
        .with_animation(
            "drawer-enter",
            Animation::new(crate::motion::OVERLAY).with_easing({
                let easing = crate::motion::enter();
                move |t| easing.sample(t)
            }),
            move |panel, progress| {
                let away = px(-48. * (1. - progress));
                let panel = panel.opacity(progress.min(1.));
                match side {
                    Side::Start => panel.left(away),
                    Side::End => panel.right(away),
                    Side::Top => panel.top(away),
                    Side::Bottom => panel.bottom(away - down),
                }
            },
        )
        .into_any_element()
}
