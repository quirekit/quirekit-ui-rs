//! Pages that keep their entry, reference text and running examples in one place.
mod buttons;
mod comments;
mod data;
mod display;
mod editor;
mod extra;
mod feedback;
mod fields;
mod files;
mod forms;
mod marks;
mod nested;
mod overlays;
mod pickers;
mod popups;
mod presets;
mod selecting;
mod state;
mod tools;
mod values;
mod viewing;

pub(super) use state::Kits;
pub use viewing::picture;

use super::{
    Guide, Layout,
    catalog::{Entry, Parameter, page},
    examples::Story,
};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Div, Pixels, SharedString, Window, div, prelude::*, px,
};

/// A page: its reference text and its examples.
pub struct Sheet {
    pub name: &'static str,
    pub signature: &'static str,
    pub usage: &'static str,
    pub pointer: &'static str,
    pub keyboard: &'static [(&'static str, &'static str)],
    pub sizes: &'static str,
    pub parameters: &'static [Parameter],
    /// The first story is also the preview on the interaction page.
    pub stories: fn(&Guide, Layout, &Context<Guide>) -> Vec<Story>,
}

pub(super) const BUTTONS: &[Entry] = buttons::ENTRIES;
pub(super) const FIELDS: &[Entry] = fields::ENTRIES;
pub(super) const POPUPS: &[Entry] = popups::ENTRIES;
pub(super) const TOOLS: &[Entry] = tools::ENTRIES;
pub(super) const MARKS: &[Entry] = marks::ENTRIES;
pub(super) const DISPLAY: &[Entry] = display::ENTRIES;
pub(super) const FEEDBACK: &[Entry] = feedback::ENTRIES;
pub(super) const VALUES: &[Entry] = values::ENTRIES;
pub(super) const PICKERS: &[Entry] = pickers::ENTRIES;
pub(super) const DATA: &[Entry] = data::ENTRIES;
pub(super) const OVERLAYS: &[Entry] = overlays::ENTRIES;
pub(super) const EDITOR: &[Entry] = editor::ENTRIES;
pub(super) const FORMS: &[Entry] = forms::ENTRIES;
pub(super) const SHEETS: &[Entry] = forms::SHEETS;
pub(super) const FILES: &[Entry] = files::ENTRIES;
pub(super) const COMMENTS: &[Entry] = comments::ENTRIES;

const STILL: &[(&str, &str)] = &[("Tab", "不接收焦点，直接跳到下一项控件。")];
const ROW_OF_BUTTONS: &[(&str, &str)] = &[
    ("Tab", "按顺序访问可用按钮。"),
    ("Shift + Tab", "返回上一个可用按钮。"),
    ("Space / Enter", "激活当前按钮。"),
];
/// The keys of anything that is pressed.
pub const PRESS: &[(&str, &str)] = &[
    ("Tab", "按顺序访问可用按钮。"),
    ("Space / Enter", "激活当前按钮。"),
];
pub const ID: Parameter = (
    "id",
    "Into<ElementId>",
    "必填",
    "同级唯一且稳定。重新渲染时沿用同一个标识。",
);
const STABLE_ID: Parameter = (
    "id",
    "Into<ElementId>",
    "必填",
    "同级唯一且稳定。修改标签或切换主题时沿用同一个标识。",
);
const INERT: Parameter = (
    ".disabled",
    "bool",
    "false",
    "保持当前值，阻止点击和键盘激活。",
);
const STYLE: Parameter = (
    "style",
    "Into<ToolStyle>",
    "必填",
    "传入主题色使用桌面密度，或传入 ToolStyle::touch(colors)。",
);
const LABEL: Parameter = (
    "label",
    "Into<SharedString>",
    "必填",
    "供辅助功能读取的名称。",
);
const TONE: Parameter = (
    ".tone",
    "Tone",
    "按组件",
    "Neutral、Primary、Info、Success、Warning 或 Danger。",
);
const FILL: Parameter = (
    ".fill",
    "Fill",
    "Soft",
    "浅底 Soft，描边 Outline，或实底 Solid。",
);
const DISABLED: Parameter = (
    ".disabled",
    "bool",
    "false",
    "保持当前值，阻止点击和键盘操作。",
);
const SIZED: Parameter = (
    "ui.sized",
    "ControlSize",
    "Md",
    "从 Xs 到 Xl 共五档，作用于之后创建的控件。",
);

pub fn story(
    title: &'static str,
    tip: &'static str,
    code: &'static str,
    preview: impl IntoElement,
    reset: fn(&mut Guide, &mut Window, &mut Context<Guide>),
) -> Story {
    Story {
        title,
        tip,
        code,
        preview: preview.into_any_element(),
        reset,
    }
}

/// Resets an example that keeps nothing.
pub fn keep(_: &mut Guide, _: &mut Window, _: &mut Context<Guide>) {}

/// Examples that wrap onto the next line when the window is narrow.
fn row(gap: f32) -> Div {
    div()
        .w_full()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_center()
        .gap(px(gap))
}

fn column(gap: f32) -> Div {
    div().w_full().flex().flex_col().gap(px(gap))
}

fn text(ui: quirekit_ui::Controls, text: impl Into<SharedString>) -> AnyElement {
    div()
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(ui.colors().muted)
        .child(text.into())
        .into_any_element()
}

/// A browser gives no path to a file, so examples that take files cannot run there.
const TAKES_FILES: bool = !cfg!(target_family = "wasm");

type Run = Box<dyn Fn(&mut Window, &mut App)>;

fn act(
    cx: &Context<Guide>,
    run: impl Fn(&mut Guide, &mut Window, &mut Context<Guide>) + 'static,
) -> Run {
    let guide = cx.weak_entity();
    Box::new(move |window, cx| {
        // The page may close while its dialog or menu is finishing.
        let _ = guide.update(cx, |guide, cx| {
            run(guide, window, cx);
            cx.notify();
        });
    })
}

fn press(
    cx: &Context<Guide>,
    run: impl Fn(&mut Guide, &mut Window, &mut Context<Guide>) + 'static,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    cx.listener(move |guide, _, window, cx| {
        run(guide, window, cx);
        cx.notify();
    })
}

const WIDE: Pixels = px(320.);
