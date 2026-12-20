//! Native component guide and typography sample. Each surface owns its own state.
mod controls;
mod docs;
mod header;
mod page;
mod settings;
#[cfg(any(test, feature = "test-support"))]
pub mod testing;
#[cfg(test)]
mod tests;
mod words;

pub use docs::{
    Entry, Extension, Group, Guide, ID, PRESS, Parameter, Sheet, Story, extend, keep, page,
    picture, story,
};
pub use words::{Words, fill, t};

use gpui_kit::{
    App, Application, Context, Entity, FocusHandle, Pixels, ScrollHandle, Subscription, TextAlign,
    Window, WindowOptions,
    component::input::{InputEvent, InputState},
    div,
    prelude::*,
    px,
};
use quirekit_ui::{Colors, Locale, Swatch};

const TITLE: &str = "平江路的清晨";
const HINT: &str = "输入标题，即时预览";
const MIN_SIZE: u16 = 14;
const MAX_SIZE: u16 = 36;
const INKS: [Swatch; 6] = [
    Swatch {
        name: "墨黑",
        rgb: 0x121c2c,
    },
    Swatch {
        name: "钴蓝",
        rgb: 0x425be1,
    },
    Swatch {
        name: "松绿",
        rgb: 0x007968,
    },
    Swatch {
        name: "琥珀",
        rgb: 0xba4e00,
    },
    Swatch {
        name: "玫红",
        rgb: 0xc82753,
    },
    Swatch {
        name: "紫藤",
        rgb: 0x814fb3,
    },
];

#[derive(Debug, Clone, Copy, PartialEq)]
struct TitleStyle {
    font: &'static str,
    points: u16,
    bold: bool,
    underline: bool,
    strike: bool,
    align: TextAlign,
    ink: u32,
    spacing: settings::Spacing,
    section: bool,
    page_number: bool,
}

impl Default for TitleStyle {
    fn default() -> Self {
        Self {
            font: controls::FONTS[0].1,
            points: 26,
            bold: true,
            underline: false,
            strike: false,
            align: TextAlign::Left,
            ink: INKS[0].rgb,
            spacing: settings::Spacing::default(),
            section: true,
            page_number: true,
        }
    }
}

/// The window: a title to style, and the directory of components.
pub struct Gallery {
    title: Entity<InputState>,
    style: TitleStyle,
    undo: Vec<TitleStyle>,
    redo: Vec<TitleStyle>,
    paper_scroll: ScrollHandle,
    draft: Option<settings::Draft>,
    settings_focus: FocusHandle,
    docs_focus: FocusHandle,
    guide: Option<Entity<docs::Guide>>,
    reading: bool,
    embedded: bool,
    ink_open: bool,
    _title_changes: Subscription,
}

impl Gallery {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let title = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t(HINT))
                .default_value(t(TITLE))
        });
        // Keep focus and caret movement local to the input.
        let changes = cx.subscribe(&title, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });
        Self {
            title,
            undo: Vec::new(),
            redo: Vec::new(),
            ink_open: false,
            paper_scroll: ScrollHandle::new(),
            draft: None,
            settings_focus: cx.focus_handle(),
            docs_focus: cx.focus_handle(),
            guide: None,
            reading: false,
            embedded: false,
            style: TitleStyle::default(),
            _title_changes: changes,
        }
    }

    /// Changes the language. The examples start over, because they keep text of their own.
    fn switch_language(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let untouched = self.title.read(cx).value() == t(TITLE);
        let next = if words::is_english() {
            Locale::chinese()
        } else {
            Locale::english()
        };
        quirekit_ui::set_locale(next, cx);
        self.title.update(cx, |title, cx| {
            title.set_placeholder(t(HINT), window, cx);
            if untouched {
                title.set_value(t(TITLE), window, cx);
            }
        });
        if let Some(guide) = &self.guide {
            guide.update(cx, |guide, cx| guide.start_over(window, cx));
        }
        cx.notify();
    }

    /// Every style command goes through here, so undo covers the toolbar, reset and settings.
    /// Title text keeps the input's own history.
    fn restyle(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut TitleStyle)) {
        let before = self.style;
        change(&mut self.style);
        if self.style != before {
            self.undo.push(before);
            self.redo.clear();
            cx.notify();
        }
    }

    fn step_history(&mut self, back: bool, cx: &mut Context<Self>) {
        let (from, to) = if back {
            (&mut self.undo, &mut self.redo)
        } else {
            (&mut self.redo, &mut self.undo)
        };
        if let Some(style) = from.pop() {
            to.push(std::mem::replace(&mut self.style, style));
            cx.notify();
        }
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::current(cx);
        // UIKit keeps the layout viewport stable as the keyboard slides in.
        // Use the unobscured rectangle once for the whole control surface.
        let visible = window.fully_visible_bounds();
        let compact = gpui_kit::is_mobile()
            || visible.size.width < px(720.)
            || visible.size.height < px(500.);
        let surface = div()
            .absolute()
            .left(visible.left())
            .top(visible.top())
            .w(visible.size.width)
            .h(visible.size.height)
            .flex()
            .flex_col()
            .text_color(colors.text)
            .text_size(px(14.))
            .when(visible.size.height >= px(300.) && !self.embedded, |v| {
                v.child(self.header(colors, compact, visible.size.width < px(360.), cx))
            });
        if self.reading
            && let Some(guide) = &self.guide
        {
            return div()
                .size_full()
                .bg(colors.surface)
                .child(surface.child(guide.clone()));
        }
        if let Some(draft) = &self.draft {
            return div().size_full().bg(colors.workspace).child(
                surface
                    .on_key_down(draft.key_handler(cx))
                    .child(self.settings_panel(draft, colors, compact, visible.size.height, cx)),
            );
        }
        let layout = if compact {
            page::Preview::Scroll {
                show_folio: visible.size.height >= px(390.),
            }
        } else {
            page::Preview::Desktop
        };
        let preview = self.preview(layout, cx);
        let toolbar = self.toolbar(colors, compact, cx);
        let content = if compact {
            surface.child(preview).child(toolbar)
        } else {
            surface
                .child(toolbar)
                .child(preview)
                .child(self.field(colors))
        };
        div().size_full().bg(colors.workspace).child(content)
    }
}

/// The font of code.
pub(crate) const MONO: &str = if cfg!(any(target_os = "macos", target_os = "ios")) {
    "Menlo"
} else if cfg!(target_os = "windows") {
    "Consolas"
} else {
    "DejaVu Sans Mono"
};

/// What the window shows first.
#[derive(Clone, Default)]
pub struct Start {
    /// The component guide in place of the title sample.
    pub docs: bool,
    /// English in place of Chinese.
    pub english: bool,
    /// Dark or light whatever the system uses.
    pub dark: Option<bool>,
    /// The page of this component, in place of the first one.
    pub component: Option<String>,
    /// Only the examples of the page, for use inside another document.
    pub embed: Option<Embed>,
}

/// Where the examples stand inside another document.
#[derive(Clone, Copy)]
pub struct Embed {
    /// Gets how far the document should scroll, for a wheel turned past either end.
    pub scroll: fn(Pixels, &mut App),
}

/// Opens the gallery in `application`. `prepare` runs before anything is drawn.
pub fn launch(
    application: Application,
    start: Start,
    extension: Option<&'static Extension>,
    prepare: impl FnOnce(&mut App) + 'static,
) {
    application.with_assets(quirekit_ui::Assets).run(move |cx| {
        prepare(cx);
        gpui_kit::init(cx);
        if start.english {
            quirekit_ui::set_locale(quirekit_ui::Locale::english(), cx);
        }
        if let Some(dark) = start.dark {
            use_dark(dark, cx);
        }
        quirekit_ui::apply_theme(cx);
        if let Some(extension) = extension {
            extend(extension, cx);
        }
        gpui_kit::open_window(window_options(cx), cx, move |window, cx| {
            window.set_window_title(extension.map_or("QuireKit UI", |it| it.title));
            cx.new(|cx| {
                let mut gallery = Gallery::new(window, cx);
                gallery.embedded = start.embed.is_some();
                if start.docs || gallery.embedded || start.component.is_some() {
                    gallery.open_guide(window, cx);
                }
                if let Some(guide) = &gallery.guide {
                    guide.update(cx, |guide, cx| {
                        guide.begin(start.component.as_deref(), start.embed, cx);
                    });
                }
                gallery
            })
        })
        .detach_and_log_err(cx);
        #[cfg(target_os = "ios")]
        cx.activate(true);
    });
}

/// Changes every window to the dark or the light theme.
pub fn use_dark(dark: bool, cx: &mut App) {
    use gpui_kit::component::{Theme, ThemeMode};

    let mode = if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::change(mode, None, cx);
    quirekit_ui::apply_theme(cx);
    cx.refresh_windows();
}

/// Opens the window, with the pages of `extension` after those of this library.
#[cfg(not(target_family = "wasm"))]
pub fn run(extension: Option<&'static Extension>) {
    #[cfg(not(target_os = "ios"))]
    use gpui_kit::application;
    #[cfg(target_os = "ios")]
    use gpui_platform::application;

    let asked = |flag: &str| std::env::args().any(|arg| arg == flag);
    let start = Start {
        docs: asked("--docs"),
        english: asked("--english"),
        ..Start::default()
    };
    launch(application(), start, extension, |_| ());
}

#[cfg(not(any(target_os = "ios", target_family = "wasm")))]
gpui_kit::actions!(gallery, [Quit]);

#[cfg(not(any(target_os = "ios", target_family = "wasm")))]
fn window_options(cx: &mut App) -> WindowOptions {
    use gpui_kit::{Bounds, KeyBinding, WindowBounds, size};

    cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            cx.quit();
        }
    })
    .detach();
    let initial = if std::env::args().any(|arg| arg == "--compact") {
        size(px(390.), px(844.))
    } else if std::env::args().any(|arg| arg == "--docs") {
        size(px(1060.), px(740.))
    } else {
        size(px(900.), px(566.))
    };
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, initial, cx))),
        window_min_size: Some(size(px(320.), px(320.))),
        // Loading graphics stay smooth while another window has focus.
        inactive_frame_interval: Some(std::time::Duration::from_micros(16_667)),
        ..Default::default()
    }
}

#[cfg(any(target_os = "ios", target_family = "wasm"))]
fn window_options(_: &mut App) -> WindowOptions {
    WindowOptions::default()
}
