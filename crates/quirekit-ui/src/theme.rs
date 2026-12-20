mod choice;
mod depth;
mod fonts;
mod size;
mod tone;
pub use choice::ChoiceColors;
pub use fonts::MEDIUM;
use gpui_kit::{App, Pixels, Rgba, component::ActiveTheme, px, rgb, rgba};
pub use size::ControlSize;
pub use tone::{Fill, Tone, ToneColors};

/// QuireKit's Precision neutrals and cobalt accent for application surfaces.
#[derive(Clone, Copy)]
pub struct Colors {
    /// Window background behind raised content.
    pub workspace: Rgba,
    /// Toolbars and input surfaces.
    pub surface: Rgba,
    /// Primary label.
    pub text: Rgba,
    /// Supporting label.
    pub muted: Rgba,
    /// Outline of a field or a divider.
    pub line: Rgba,
    /// Text and symbols on a selected surface.
    pub accent: Rgba,
    /// Selected control background.
    pub selected: Rgba,
    /// Resting background for a secondary action.
    pub subtle: Rgba,
    /// Recessed track and raised selection are independent of the page surface.
    pub track: Rgba,
    /// The selected face stays lighter than hover in both themes.
    pub selection_face: Rgba,
    /// Feedback on unselected segments.
    pub segment_hover: Rgba,
    /// Choice marks use the same action ink on light and dark pages.
    pub choice: ChoiceColors,
    /// Primary button background.
    pub primary: Rgba,
    /// Resting input border.
    pub outline: Rgba,
    /// Validation feedback on a neutral surface.
    pub error: Rgba,
    /// Menus, popovers and dialogs sit above every other surface.
    pub overlay: Rgba,
    /// Highlighted row on an overlay.
    pub overlay_hover: Rgba,
    /// Dims the window behind a dialog.
    pub scrim: Rgba,
    /// Tooltip face and ink are inverted against the current theme.
    pub tip: Rgba,
    /// Text on a tooltip.
    pub tip_text: Rgba,
    /// Whether this is the dark scheme.
    pub dark: bool,
}

/// Blend two opaque colors in sRGB, matching a CSS color transition.
pub fn mix(from: impl Into<Rgba>, to: impl Into<Rgba>, amount: f32) -> Rgba {
    let (from, to) = (from.into(), to.into());
    let at = |a: f32, b: f32| a + (b - a) * amount.clamp(0., 1.);
    Rgba {
        r: at(from.r, to.r),
        g: at(from.g, to.g),
        b: at(from.b, to.b),
        a: at(from.a, to.a),
    }
}

impl Colors {
    /// The faces of a toolbar button.
    pub fn tool(self) -> ToolFace {
        let pair = |light, night| rgb(if self.dark { night } else { light });
        ToolFace {
            ink: pair(0x485161, 0x99a7b9),
            hover: pair(0xf0f3f9, 0x202a39),
            pressed: pair(0xdde2ea, 0x283344),
            selected: pair(0xeaeef5, 0x202a39),
            disabled: self.choice.disabled_text,
        }
    }

    /// Labels of controls, fields and menu rows.
    #[doc(hidden)]
    pub fn menu_ink(self) -> Rgba {
        rgb(if self.dark { 0xb5c0ce } else { 0x2b3545 })
    }

    /// The quietest face: a key cap, a plain tag, a soft card.
    pub(crate) fn faint(self) -> Rgba {
        rgb(if self.dark { 0x1a2230 } else { 0xf4f6fa })
    }

    /// A tile that is only a drawing, at rest: just enough to show its edges.
    pub(crate) fn tile(self) -> Rgba {
        rgb(if self.dark { 0x161d2a } else { 0xfafbfd })
    }

    /// The faintest line: between parts of one surface, or around a card.
    pub(crate) fn rule(self) -> Rgba {
        rgb(if self.dark { 0x202a39 } else { 0xeaeef5 })
    }

    /// Descriptions below a label, and symbols inside a field.
    pub(crate) fn aside(self) -> Rgba {
        self.tool().ink
    }

    /// Resolve again on each render so open windows follow a theme change.
    pub fn current(cx: &App) -> Self {
        Self::scheme(cx.theme().is_dark())
    }

    /// The palette of one theme.
    pub fn scheme(dark: bool) -> Self {
        if dark {
            Self {
                workspace: rgb(0x0d1117),
                surface: rgb(0x1a2230),
                text: rgb(0xe8edf4),
                muted: rgb(0x8593a5),
                line: rgb(0x283344),
                accent: rgb(0x7694ff),
                selected: rgb(0x1f2846),
                subtle: rgb(0x202a39),
                track: rgb(0x202a39),
                selection_face: rgb(0x435167),
                segment_hover: rgb(0x283344),
                choice: ChoiceColors::new(true),
                primary: rgb(0x425be1),
                outline: rgb(0x435167),
                error: rgb(0xff7484),
                overlay: rgb(0x1a2230),
                overlay_hover: rgb(0x202a39),
                scrim: rgba(0x0d1117ad),
                tip: rgb(0xe8edf4),
                tip_text: rgb(0x0d1117),
                dark: true,
            }
        } else {
            Self {
                workspace: rgb(0xf0f3f9),
                surface: rgb(0xffffff),
                text: rgb(0x121c2c),
                muted: rgb(0x656e7d),
                line: rgb(0xdde2ea),
                accent: rgb(0x3043bb),
                selected: rgb(0xf2f6ff),
                subtle: rgb(0xf0f3f9),
                track: rgb(0xf0f3f9),
                selection_face: rgb(0xffffff),
                segment_hover: rgb(0xdde2ea),
                choice: ChoiceColors::new(false),
                primary: rgb(0x425be1),
                outline: rgb(0xbdc3cc),
                error: rgb(0xb6033c),
                overlay: rgb(0xffffff),
                overlay_hover: rgb(0xf0f3f9),
                scrim: rgba(0x121c2c6b),
                tip: rgb(0x121c2c),
                tip_text: rgb(0xfbfcfe),
                dark: false,
            }
        }
    }
}

/// The ink and surfaces of a toolbar button, as the web toolbar has them.
#[derive(Clone, Copy)]
pub struct ToolFace {
    /// Icon and label.
    pub ink: Rgba,
    /// Behind a button under the pointer.
    pub hover: Rgba,
    /// Behind a button that is held down.
    pub pressed: Rgba,
    /// Behind a button that is on, or whose menu is open.
    pub selected: Rgba,
    /// Icon and label of an unavailable button.
    pub disabled: Rgba,
}

/// Keep the painted icon independent of the space needed for a finger or mouse.
#[derive(Clone, Copy)]
pub struct ToolStyle {
    pub(crate) colors: Colors,
    pub(crate) target: Pixels,
    /// Whether buttons show their name after the icon.
    pub(crate) labeled: bool,
}

impl ToolStyle {
    /// Use for touch controls at any screen width.
    pub fn touch(colors: Colors) -> Self {
        Self {
            colors,
            target: px(44.),
            labeled: false,
        }
    }

    /// The same as `ToolStyle::from`.
    pub fn dense(colors: Colors) -> Self {
        colors.into()
    }

    /// Tools in the panel of an `EditBar`: easy to hit, yet many to a row.
    pub fn compact_touch(colors: Colors) -> Self {
        Self {
            colors,
            target: px(36.),
            labeled: false,
        }
    }

    /// Show each button's name after its icon, for tools people reach for too
    /// rarely to know by their icon.
    pub fn labeled(mut self) -> Self {
        self.labeled = true;
        self
    }

    /// Size of an icon and of the arrow beside it.
    pub(crate) fn icon(self) -> Pixels {
        px(if self.target >= px(36.) { 20. } else { 16. })
    }

    /// Width of the arrow half of a split button.
    pub(crate) fn arrow(self) -> Pixels {
        px(match f32::from(self.target) {
            44.0.. => 44.,
            36.0.. => 22.,
            _ => 16.,
        })
    }

    /// Side of one square hit target in logical pixels.
    pub fn target(self) -> Pixels {
        self.target
    }
}

/// Matches the 28 pixel row of `Controls::desktop`.
impl From<Colors> for ToolStyle {
    fn from(colors: Colors) -> Self {
        Self {
            colors,
            target: px(28.),
            labeled: false,
        }
    }
}

/// Install the QuireKit palette after GPUI Kit initialization or a mode change.
/// This is an explicit host operation. Constructing a control never mutates the app theme.
///
/// ```
/// use gpui_kit::{App, Window, component::{Theme, ThemeMode}};
///
/// fn use_dark(window: &mut Window, cx: &mut App) {
///     Theme::change(ThemeMode::Dark, Some(window), cx);
///     quirekit_ui::apply_theme(cx);
/// }
/// ```
pub fn apply_theme(cx: &mut App) {
    let colors = Colors::current(cx);
    fonts::register(cx);
    crate::toolbar::bind(cx);
    crate::overlay::bind(cx);
    // Built-in text, such as the menu of a text field, matches this library.
    gpui_kit::component::set_locale(crate::locale().code);
    gpui_kit::component::Theme::update(cx, |theme| {
        theme.radius = px(4.);
        // Keep focus on the existing edge, including inside clipped or scrolling panels.
        theme.focus_ring = false;
        let primary = colors.tone(Tone::Primary);
        let neutral = colors.tone(Tone::Neutral);
        let palette = &mut theme.colors;
        palette.background = colors.surface.into();
        palette.foreground = colors.text.into();
        palette.muted_foreground = colors.muted.into();
        palette.border = colors.line.into();
        palette.input = colors.outline.into();
        palette.ring = colors.accent.into();
        palette.caret = colors.accent.into();
        // Surfaces that GPUI Kit opens itself, such as a text input's edit menu.
        palette.popover = colors.overlay.into();
        palette.popover_foreground = colors.text.into();
        palette.accent = colors.overlay_hover.into();
        palette.accent_foreground = colors.text.into();
        palette.primary = colors.primary.into();
        palette.primary_hover = primary.solid_hover.into();
        palette.primary_active = primary.solid_pressed.into();
        palette.primary_foreground = primary.on_solid.into();
        palette.secondary = colors.subtle.into();
        palette.secondary_hover = neutral.soft_hover.into();
        palette.secondary_active = neutral.soft_pressed.into();
        palette.secondary_foreground = colors.text.into();

        // GPUI Kit resolves button variants separately from the general action colors.
        palette.button_primary = palette.primary;
        palette.button_primary_hover = palette.primary_hover;
        palette.button_primary_active = palette.primary_active;
        palette.button_primary_foreground = palette.primary_foreground;
        // An icon button keeps this face while its menu or panel is open.
        palette.button_active = palette.secondary_active;
        palette.button_secondary = palette.secondary;
        palette.button_secondary_hover = palette.secondary_hover;
        palette.button_secondary_active = palette.secondary_active;
        palette.button_secondary_foreground = palette.secondary_foreground;
    });
}
