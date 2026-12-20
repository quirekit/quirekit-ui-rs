//! The guide in Chinese and English. The Chinese text in the code is also the key of its English.
mod basics;
mod data;
mod display;
mod editor;
mod feedback;
mod files;
mod forms;
mod guide;
mod overlays;
mod pickers;
#[cfg(test)]
mod tests;
mod values;
mod window;

use std::{borrow::Cow, cell::RefCell, collections::HashMap, fmt::Display, sync::LazyLock};

use quirekit_ui::{IconChoice, Swatch};

/// Chinese text with its English.
pub type Words = &'static [(&'static str, &'static str)];

const OWN: [Words; 12] = [
    window::WORDS,
    guide::WORDS,
    basics::WORDS,
    data::WORDS,
    display::WORDS,
    editor::WORDS,
    feedback::WORDS,
    files::WORDS,
    forms::WORDS,
    overlays::WORDS,
    pickers::WORDS,
    values::WORDS,
];

static ENGLISH: LazyLock<HashMap<&str, &str>> =
    LazyLock::new(|| OWN.into_iter().flatten().copied().collect());

thread_local! {
    static ADDED: RefCell<HashMap<&'static str, &'static str>> = RefCell::default();
}

/// Adds the text of an extension.
pub(crate) fn add(words: Words) {
    ADDED.with_borrow_mut(|added| added.extend(words.iter().copied()));
}

pub(crate) fn is_english() -> bool {
    quirekit_ui::locale().code == "en"
}

pub(crate) fn english(text: &str) -> Option<&'static str> {
    let own = ENGLISH.get(text).copied();
    own.or_else(|| ADDED.with_borrow(|added| added.get(text).copied()))
}

/// `text` in the current language. Text without a translation stays as it is.
pub fn t(text: &'static str) -> &'static str {
    if is_english() {
        english(text).unwrap_or(text)
    } else {
        text
    }
}

/// Puts `values` in the places marked `{}`, in order.
pub fn fill(text: &str, values: &[&dyn Display]) -> String {
    let mut values = values.iter();
    let mut parts = text.split("{}");
    let mut filled = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        if let Some(value) = values.next() {
            filled.push_str(&value.to_string());
        }
        filled.push_str(part);
    }
    filled
}

/// Code in the current language: its quoted text and its comments.
pub(crate) fn snippet(code: &'static str) -> Cow<'static, str> {
    if is_english() {
        english_snippet(code).into()
    } else {
        code.into()
    }
}

pub(crate) fn english_snippet(code: &str) -> String {
    if let Some(whole) = english(code) {
        return whole.to_owned();
    }
    let mut shown = String::with_capacity(code.len());
    let mut rest = code;
    while let Some(at) = rest.find(['"', '/']) {
        let (before, from) = rest.split_at(at);
        shown.push_str(before);
        let comment = from.starts_with("//");
        let end = if comment {
            from.find('\n')
        } else if let Some(quoted) = from.strip_prefix('"') {
            quoted.find('"').map(|end| end + 2)
        } else {
            Some(1)
        };
        let (part, after) = from.split_at(end.unwrap_or(from.len()));
        rest = after;
        match part.strip_prefix('"').and_then(|it| it.strip_suffix('"')) {
            Some(text) => {
                shown.push('"');
                shown.push_str(english(text).unwrap_or(text));
                shown.push('"');
            }
            None => shown.push_str(english(part).unwrap_or(part)),
        }
    }
    shown.push_str(rest);
    shown
}

/// Options whose names follow the language.
pub(crate) trait Named {
    fn translated(self) -> Self;
}

impl Named for Swatch {
    fn translated(self) -> Self {
        Self {
            name: t(self.name),
            ..self
        }
    }
}

impl<T> Named for IconChoice<T> {
    fn translated(self) -> Self {
        Self {
            label: t(self.label),
            ..self
        }
    }
}

pub(crate) fn named<T: Named, const N: usize>(options: [T; N]) -> [T; N] {
    options.map(Named::translated)
}

/// Samples that are built once for each language.
pub(crate) struct PerLanguage<T>(RefCell<Option<(bool, T)>>);

impl<T: Clone> PerLanguage<T> {
    pub(crate) const fn new() -> Self {
        Self(RefCell::new(None))
    }

    pub(crate) fn get(&self, build: impl FnOnce() -> T) -> T {
        let english = is_english();
        let mut kept = self.0.borrow_mut();
        match &*kept {
            Some((language, built)) if *language == english => built.clone(),
            _ => kept.insert((english, build())).1.clone(),
        }
    }
}
