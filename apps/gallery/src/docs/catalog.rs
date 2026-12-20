//! The navigation, search results and reference text share this catalog.
use super::kit::{self, Sheet};
use crate::words::t;
use gpui_kit::App;

/// Name, type, default and explanation. The shared context parameters of event
/// listeners are explained once below the table.
pub type Parameter = (&'static str, &'static str, &'static str, &'static str);

/// What an example creates before its first line.
#[derive(Clone, Copy)]
enum Setup {
    Controls,
    Tools,
    Nothing,
}

/// A component in the directory.
pub struct Entry {
    pub name: &'static str,
    pub label: &'static str,
    pub summary: &'static str,
    pub sheet: &'static Sheet,
    setup: Setup,
}

/// An entry of the directory that opens a sheet.
pub const fn page(sheet: &'static Sheet, label: &'static str, summary: &'static str) -> Entry {
    Entry {
        name: sheet.name,
        label,
        summary,
        sheet,
        setup: Setup::Controls,
    }
}

impl Entry {
    /// For examples that take a `ToolStyle`.
    pub(super) const fn tools(mut self) -> Self {
        self.setup = Setup::Tools;
        self
    }

    /// For examples that need neither `Controls` nor a `ToolStyle`.
    pub(super) const fn bare(mut self) -> Self {
        self.setup = Setup::Nothing;
        self
    }

    /// Prepend the same density setting used by the running example.
    pub fn setup(&self, narrow: bool) -> &'static str {
        match (self.setup, narrow) {
            (Setup::Nothing, _) => "",
            (Setup::Tools, true) => "let tools = ToolStyle::touch(Colors::current(cx));",
            (Setup::Tools, false) => "let tools = ToolStyle::from(Colors::current(cx));",
            (Setup::Controls, true) => "let ui = Controls::touch(Colors::current(cx));",
            (Setup::Controls, false) => "let ui = Controls::desktop(Colors::current(cx));",
        }
    }

    pub fn matches(&self, query: &str) -> bool {
        self.name.to_ascii_lowercase().contains(query)
            || self.label.contains(query)
            || t(self.label).to_ascii_lowercase().contains(query)
    }
}

/// A title and the entries below it.
pub type Group = (&'static str, &'static [&'static [Entry]]);

const GROUPS: &[Group] = &[
    ("操作", &[kit::BUTTONS]),
    (
        "表单与选择",
        &[kit::FIELDS, kit::VALUES, kit::PICKERS, kit::FORMS],
    ),
    ("浮层", &[kit::POPUPS, kit::OVERLAYS, kit::SHEETS]),
    ("展示", &[kit::DISPLAY, kit::FILES]),
    ("反馈", &[kit::FEEDBACK]),
    ("数据与导航", &[kit::DATA]),
    ("批注与修订", &[kit::COMMENTS]),
    ("编辑器工具", &[kit::TOOLS, kit::EDITOR]),
    ("图标与品牌", &[kit::MARKS]),
];

/// The groups of this library and then those of an extension.
pub(super) fn groups(cx: &App) -> impl Iterator<Item = &'static Group> + use<> {
    let more = super::extension(cx).map_or(&[][..], |it| it.groups);
    GROUPS.iter().chain(more)
}

pub(super) fn entries(cx: &App) -> impl Iterator<Item = &'static Entry> + use<> {
    groups(cx).flat_map(|(_, parts)| parts.iter().copied().flatten())
}
