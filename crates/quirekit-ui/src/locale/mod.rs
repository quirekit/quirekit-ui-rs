//! The language of the text that controls write themselves. Chinese is the default.
//!
//! ```ignore
//! set_locale(Locale::english(), cx);
//!
//! // Other words, or another language: start from a built-in one.
//! let mut locale = Locale::english();
//! locale.common.cancel = "Never mind";
//! set_locale(locale, cx);
//! ```
mod en;
mod text;
mod zh;

use gpui_kit::{App, Context, Global, Subscription, Window, component::input::InputState};
use std::{cell::RefCell, rc::Rc};

pub use text::*;

/// Every text of this library in one language. A field added later keeps the
/// words of the language a host started from.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Locale {
    /// BCP 47 tag, such as `zh-CN`. GPUI Kit uses it for its own controls, and
    /// falls back to English.
    pub code: &'static str,
    /// Between a label and what is said of it.
    pub comma: &'static str,
    /// Between the items of a list.
    pub separator: &'static str,
    /// After a label that introduces a value.
    pub colon: &'static str,
    /// The names of icons, emoji and their groups.
    pub name: fn(&Named) -> &'static str,
    /// Words that several controls share.
    pub common: Common,
    /// Attached files.
    pub attachment: Attachment,
    /// Choosing and dropping files.
    pub files: Files,
    /// Picking presets and other choices.
    pub choice: ChoicePicker,
    /// The palette and the color editor.
    pub color: Color,
    /// Discussions beside a document.
    pub comment: Comment,
    /// Tracked changes.
    pub review: Review,
    /// The differences between two texts.
    pub diff: Diff,
    /// Tables.
    pub table: Table,
    /// Calendars, clocks and their fields.
    pub date: Date,
    /// States, steps and notices.
    pub display: Display,
    /// The emoji picker.
    pub emoji: Emoji,
    /// Forms and text fields.
    pub form: Form,
    /// Trees and levels to choose from.
    pub hierarchy: Hierarchy,
    /// Choosing the size of a table.
    pub grid: Grid,
    /// Pages of a list and of a carousel.
    pub page: Page,
    /// The handles of selected text.
    pub selection: Selection,
    /// Toolbars.
    pub toolbar: Toolbar,
    /// Fields for single values.
    pub value: Value,
    /// Pictures and their preview.
    pub image: Image,
}

/// What a [`Named`] belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NamedKind {
    /// An [`IconName`](crate::IconName).
    Icon,
    /// An [`IconGroup`](crate::IconGroup).
    IconGroup,
    /// One emoji.
    Emoji,
    /// A group of emoji.
    EmojiGroup,
}

/// Something from a catalog, with its built-in names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Named {
    /// What it is.
    pub kind: NamedKind,
    /// The emoji itself, or the name that the web packages use.
    pub key: &'static str,
    /// The built-in Chinese name.
    pub chinese: &'static str,
    /// The built-in English name.
    pub english: &'static str,
}

impl Locale {
    /// Simplified Chinese, the default.
    pub fn chinese() -> Self {
        zh::CHINESE
    }

    /// English.
    pub fn english() -> Self {
        en::ENGLISH
    }

    /// The built-in language for a tag such as `en-US`, if there is one.
    pub fn find(tag: &str) -> Option<Self> {
        let base = tag.split(['-', '_']).next().unwrap_or_default();
        match base.to_ascii_lowercase().as_str() {
            "zh" => Some(zh::CHINESE),
            "en" => Some(en::ENGLISH),
            _ => None,
        }
    }

    /// A label and what is said of it.
    pub(crate) fn said(&self, label: &str, more: &str) -> String {
        format!("{label}{}{more}", self.comma)
    }
}

thread_local! {
    static CURRENT: RefCell<Rc<Locale>> = RefCell::new(Rc::new(zh::CHINESE));
}

/// The language in use. It belongs to the thread of the user interface.
pub fn locale() -> Rc<Locale> {
    CURRENT.with_borrow(Rc::clone)
}

struct Changed;

impl Global for Changed {}

/// Change the language. Open windows follow at once.
///
/// ```
/// use gpui_kit::App;
/// use quirekit_ui::{Locale, set_locale};
///
/// fn use_system_language(tag: &str, cx: &mut App) {
///     let mut locale = Locale::find(tag).unwrap_or_else(Locale::english);
///     if locale.code == "en" {
///         locale.common.cancel = "Never mind";
///     }
///     set_locale(locale, cx);
/// }
/// ```
pub fn set_locale(locale: Locale, cx: &mut App) {
    gpui_kit::component::set_locale(locale.code);
    CURRENT.set(Rc::new(locale));
    cx.set_global(Changed);
    cx.refresh_windows();
}

/// Calls `then` after every change of the language.
pub(crate) fn changed<T: 'static>(
    cx: &mut Context<T>,
    then: impl FnMut(&mut T, &mut Context<T>) + 'static,
) -> Subscription {
    cx.observe_global::<Changed>(then)
}

/// A text field whose placeholder follows the language.
pub(crate) fn field(
    placeholder: fn(&Locale) -> &'static str,
    window: &mut Window,
    cx: &mut Context<InputState>,
) -> InputState {
    cx.observe_global_in::<Changed>(window, move |state, window, cx| {
        state.set_placeholder(placeholder(&locale()), window, cx);
    })
    .detach();
    InputState::new(window, cx).placeholder(placeholder(&locale()))
}

#[cfg(test)]
mod tests;
