<div align="center">
  <img src="docs/images/logo.svg" width="72" alt="QuireKit logo">
  <h1>QuireKit UI</h1>
  <p><b>The parts of an editor that surround the text.</b><br>Toolbars, comments, tracked changes, pickers and panels for GPUI applications.</p>
  <p><a href="https://design.quirekit.com/en/gpui/">Documentation</a> &nbsp;·&nbsp; <a href="https://design.quirekit.com/en/gpui/components/comment/">Try it in the browser</a> &nbsp;·&nbsp; <a href="#getting-started">Getting started</a> &nbsp;·&nbsp; English &nbsp;·&nbsp; <a href="README.zh-CN.md">简体中文</a></p>
  <a href="https://github.com/quirekit/quirekit-ui-rs/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/quirekit/quirekit-ui-rs/ci.yml?branch=main&label=CI&style=flat-square&labelColor=27324d" alt="CI"></a>
  <a href="https://github.com/quirekit/quirekit-ui-rs/actions/workflows/ci.yml"><img src="https://img.shields.io/badge/tested%20on-macOS%20%7C%20Windows%20%7C%20Linux-4b67f2?style=flat-square&labelColor=27324d" alt="Tested on macOS, Windows and Linux"></a>
  <a href="#platforms"><img src="https://img.shields.io/badge/runs%20in-desktop%20%7C%20browser-4b67f2?style=flat-square&labelColor=27324d" alt="Runs on the desktop and in the browser"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-4b67f2?style=flat-square&labelColor=27324d" alt="MIT license"></a>
  <br>
  <a href="rust-toolchain.toml"><img src="https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Fquirekit%2Fquirekit-ui-rs%2Fmain%2Frust-toolchain.toml&query=%24.toolchain.channel&label=Rust&color=4b67f2&style=flat-square&labelColor=27324d" alt="Rust version"></a>
  <a href="https://docs.rs/gpui/0.3.0/gpui/"><img src="https://img.shields.io/badge/GPUI-0.3-4b67f2?style=flat-square&labelColor=27324d" alt="GPUI 0.3"></a>
  <a href="https://gpui-kit.com"><img src="https://img.shields.io/badge/GPUI%20Kit-1.0-4b67f2?style=flat-square&labelColor=27324d" alt="GPUI Kit 1.0"></a>
  <a href="https://design.quirekit.com/en/gpui/"><img src="https://img.shields.io/badge/docs-online-4b67f2?style=flat-square&labelColor=27324d" alt="Documentation"></a>
  <a href="https://design.quirekit.com/en/gpui/llms.txt"><img src="https://img.shields.io/badge/AI-llms.txt-4b67f2?style=flat-square&labelColor=27324d" alt="llms.txt"></a>
</div>

<div align="center">
  <br>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/hero-dark.webp">
  <img src="docs/images/hero-light.webp" alt="A document with its toolbar, outline, floating tools, a comment thread and a tracked change">
</picture>
  <p><sub>Drawn with QuireKit UI. Everything around the sample text is a working component.</sub></p>
  <p>One design, several editions: <a href="https://design.quirekit.com/en/components/">Vue</a> &nbsp;·&nbsp; <a href="https://design.quirekit.com/en/react/components/">React</a> &nbsp;·&nbsp; <b>GPUI</b> &nbsp;·&nbsp; <a href="https://design.quirekit.com/en/design/">Design guidelines</a></p>
</div>

QuireKit UI is a Rust component library for editors and document software, built on [GPUI Kit](https://gpui-kit.com).

## Made for editors

<table>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/review-dark.webp">
        <img src="docs/images/review-light.webp" alt="Cards of tracked changes next to a comment that mentions someone">
      </picture><br>
      <b>Comments and tracked changes</b><br>
      Threads with replies and mentions, cards to accept or reject a change, and a margin that keeps each card beside its text.
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/selection-dark.webp">
        <img src="docs/images/selection-light.webp" alt="A floating toolbar above selected text and an open color panel">
      </picture><br>
      <b>Tools at the selection</b><br>
      A bar that follows the selected text and stays inside the window, with a color panel to match.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/blocks-dark.webp">
        <img src="docs/images/blocks-light.webp" alt="Handles beside headings, text, a list, a picture and a table, with an open menu">
      </picture><br>
      <b>Block handles</b><br>
      Show what kind of block it is, drag to move it, or click for its menu.
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/overflow-dark.webp">
        <img src="docs/images/overflow-light.webp" alt="The same toolbar wrapped, scrolling and collapsed into a menu">
      </picture><br>
      <b>Toolbars that fit</b><br>
      When space runs out, the buttons wrap, scroll or move into a menu. You choose which.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/touch-dark.webp">
        <img src="docs/images/touch-light.webp" alt="A phone layout with selection handles and an editing bar">
      </picture><br>
      <b>Sizes for touch</b><br>
      Targets of at least 44 pixels, handles for both ends of a selection, and a bar above the keyboard.
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/diff-dark.webp">
        <img src="docs/images/diff-light.webp" alt="A text file with one removed and two added lines">
      </picture><br>
      <b>Diff viewer</b><br>
      Added and removed lines with their numbers, sections that fold, and the source one click away.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/insert-dark.webp">
        <img src="docs/images/insert-light.webp" alt="A table size picker next to a grid of symbols">
      </picture><br>
      <b>Pickers for documents</b><br>
      Choose the size of a new table, a symbol, a style or a color without leaving the keyboard.
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/calendar-dark.webp">
        <img src="docs/images/calendar-light.webp" alt="The same month in English, starting on Sunday, and in Chinese, starting on Monday">
      </picture><br>
      <b>Two languages, one switch</b><br>
      Button names, hints, dates and even the first day of the week follow at once in open windows.
    </td>
  </tr>
</table>

Ten seconds with real clicks and keys: format a phrase, accept a change, answer a comment, then switch the theme from the command palette.

<img src="docs/images/demo.webp" alt="Formatting text, accepting a change, replying to a comment and switching to the dark theme">

## Built with it

QuireKit's own native document editor takes its toolbar, dialogs, menus, comment and change cards and pickers from this library. Its interface is in Chinese for now.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/editor-dark.webp">
  <img src="docs/images/editor-light.webp" alt="The native document editor: tabs and toolbar, outline, a page of a report, and comments and changes at its side">
</picture>

<table>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/formula-dark.webp">
        <img src="docs/images/formula-light.webp" alt="The dialog that edits a formula">
      </picture><br>
      A dialog with a toolbar of its own.
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/find-dark.webp">
        <img src="docs/images/find-light.webp" alt="The panel that finds and replaces text">
      </picture><br>
      A floating panel with fields, segments and checkboxes.
    </td>
  </tr>
</table>

That editor is still in development and is **not part of this repository**. Page layout, formula editing and Word features belong to the editor. This repository has the components around them.

## What is in it

A selection by purpose. The [documentation](https://design.quirekit.com/en/gpui/components/) lists them all, and each page runs the real components in your browser.

| Group | Components |
| --- | --- |
| Essentials | [Button](https://design.quirekit.com/en/gpui/components/button/), [ToolButton](https://design.quirekit.com/en/gpui/components/tool-button/), [ToggleButton](https://design.quirekit.com/en/gpui/components/toggle-button/), [Icon](https://design.quirekit.com/en/gpui/components/icon/), [FileIcon](https://design.quirekit.com/en/gpui/components/file-icon/), [Kbd](https://design.quirekit.com/en/gpui/components/kbd/) |
| Editor tools | [Toolbar](https://design.quirekit.com/en/gpui/components/toolbar/), [EditBar](https://design.quirekit.com/en/gpui/components/edit-bar/), [BlockHandle](https://design.quirekit.com/en/gpui/components/block-handle/), [SelectionHandles](https://design.quirekit.com/en/gpui/components/selection-handles/), [SelectionGesture](https://design.quirekit.com/en/gpui/components/selection-gesture/), [SplitButton](https://design.quirekit.com/en/gpui/components/split-button/), [ToolSplit](https://design.quirekit.com/en/gpui/components/tool-split/) |
| Review | [Comment](https://design.quirekit.com/en/gpui/components/comment/), [DiffViewer](https://design.quirekit.com/en/gpui/components/diff-viewer/), [Timeline](https://design.quirekit.com/en/gpui/components/timeline/), [Avatar](https://design.quirekit.com/en/gpui/components/avatar/) |
| Pickers | [ColorPicker](https://design.quirekit.com/en/gpui/components/color-picker/), [Swatches](https://design.quirekit.com/en/gpui/components/swatches/), [SymbolPicker](https://design.quirekit.com/en/gpui/components/symbol-picker/), [GridPicker](https://design.quirekit.com/en/gpui/components/table-size-picker/), [EmojiPicker](https://design.quirekit.com/en/gpui/components/emoji-picker/), [PresetGallery](https://design.quirekit.com/en/gpui/components/preset-gallery/), [IconChoices](https://design.quirekit.com/en/gpui/components/icon-choices/) |
| Forms | [Form](https://design.quirekit.com/en/gpui/components/form/), [Input](https://design.quirekit.com/en/gpui/components/input/), [NumberInput](https://design.quirekit.com/en/gpui/components/input-number/), [TagsInput](https://design.quirekit.com/en/gpui/components/tags-input/), [Select](https://design.quirekit.com/en/gpui/components/select/), [Combobox](https://design.quirekit.com/en/gpui/components/combobox/), [Cascader](https://design.quirekit.com/en/gpui/components/cascader/), [TreeSelect](https://design.quirekit.com/en/gpui/components/tree-select/), [DatePicker](https://design.quirekit.com/en/gpui/components/date-picker/), [DropZone](https://design.quirekit.com/en/gpui/components/file-upload/) |
| Data and navigation | [Table](https://design.quirekit.com/en/gpui/components/table/), [Tree](https://design.quirekit.com/en/gpui/components/tree-view/), [Tabs](https://design.quirekit.com/en/gpui/components/tabs/), [Breadcrumb](https://design.quirekit.com/en/gpui/components/breadcrumb/), [Steps](https://design.quirekit.com/en/gpui/components/steps/), [Pagination](https://design.quirekit.com/en/gpui/components/pagination/), [Descriptions](https://design.quirekit.com/en/gpui/components/descriptions/) |
| Panels | [Dialog](https://design.quirekit.com/en/gpui/components/dialog/), [Drawer](https://design.quirekit.com/en/gpui/components/drawer/), [Popover](https://design.quirekit.com/en/gpui/components/popover/), [Menu](https://design.quirekit.com/en/gpui/components/menu/), [ContextMenu](https://design.quirekit.com/en/gpui/components/context-menu/), [CommandPalette](https://design.quirekit.com/en/gpui/components/command-palette/), [Inspector](https://design.quirekit.com/en/gpui/components/inspector/), [FloatingPanel](https://design.quirekit.com/en/gpui/components/floating-panel/), [Split](https://design.quirekit.com/en/gpui/components/splitter/) |
| Feedback | [Toast](https://design.quirekit.com/en/gpui/components/toast/), [Alert](https://design.quirekit.com/en/gpui/components/alert/), [Progress](https://design.quirekit.com/en/gpui/components/progress/), [Skeleton](https://design.quirekit.com/en/gpui/components/skeleton/), [Empty](https://design.quirekit.com/en/gpui/components/empty-state/), [Tooltip](https://design.quirekit.com/en/gpui/components/tooltip/) |
| Images | [Image](https://design.quirekit.com/en/gpui/components/image/), [ImagePreview](https://design.quirekit.com/en/gpui/components/image-preview/), [Carousel](https://design.quirekit.com/en/gpui/components/carousel/), [Attachments](https://design.quirekit.com/en/gpui/components/attachments/) |
| AI chat | [MessageList](https://design.quirekit.com/en/gpui/components/message-list/), [Message](https://design.quirekit.com/en/gpui/components/message/), [Composer](https://design.quirekit.com/en/gpui/components/composer/), [MessageActions](https://design.quirekit.com/en/gpui/components/message-actions/), [Confirmation](https://design.quirekit.com/en/gpui/components/confirmation/), [Process](https://design.quirekit.com/en/gpui/components/process/), [ChatControls](https://design.quirekit.com/en/gpui/components/chat-controls/) |

Your application keeps the values. A component receives the current value, draws it, and reports what the person did.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/comment-dark.png">
  <img src="docs/images/comment-light.png" alt="The gallery page of the comment component">
</picture>

It does not include a text editor or file formats. A few crates beside it go further:

- `quirekit-chat` draws the conversation with an AI assistant: the message list, parts such as thinking, tool steps, confirmations and questions, actions and versions of an answer, and a composer with mentions and drafts. Your application gives the data and receives events; nothing in it talks to a model.
- `quirekit-prose` lays out Markdown, code and formulas for reading, also while an answer is still arriving.
- `quirekit-markdown` is an incremental Markdown parser with GFM and extensions such as formulas, footnotes and containers.
- `quirekit-math` parses LaTeX, converts between LaTeX and Word OMML, and lays out formulas.
- `quirekit-text` lays out paragraphs, with spacing and justification for Chinese.

## What you can check

| Detail | Where to look |
| --- | --- |
| Every push is linted and tested on macOS, Windows and Linux. | [CI workflow](.github/workflows/ci.yml), [latest runs](https://github.com/quirekit/quirekit-ui-rs/actions/workflows/ci.yml) |
| Every component has working examples, its parameters and its keyboard behavior. A test fails when a page misses one. | [Gallery test](apps/gallery/src/tests/reference.rs) |
| One gallery runs as a desktop application and in the browser. | [Desktop](apps/gallery/src/main.rs), [browser](apps/gallery-web/src/lib.rs) |
| Controls carry roles and names for assistive technology and work from the keyboard. | [Tables, for example](crates/quirekit-ui/src/data/table.rs) |
| Open windows follow a change of language at once. | [Language test](crates/quirekit-ui/tests/locale.rs) |
| Tables and trees with a set height only create the rows in view. | [Rows](crates/quirekit-ui/src/data/rows.rs) |
| Icons for document work are built into the program, so there are no files to ship. | [Icons](crates/quirekit-ui/src/icons/mod.rs) |
| The documentation is also plain text that a coding assistant can read. | [llms.txt](https://design.quirekit.com/en/gpui/llms.txt), [guide for AI](https://design.quirekit.com/en/gpui/components/ai-guide/) |

## Together with GPUI Kit

[GPUI Kit](https://github.com/longbridge/gpui-kit) provides the foundation: windows, text input, scrolling, overlays and a broad set of general components. QuireKit UI builds on it, adds what editors need, and gives everything one look. It is an addition, not a replacement. You can use components of both in the same window, and `apply_theme` gives them the same colors and fonts.

## Getting started

### Install

The crate is not on crates.io yet. Depend on this repository:

```toml
[dependencies]
gpui-kit = "1"
quirekit-ui = { git = "https://github.com/quirekit/quirekit-ui-rs" }
```

### The first window

A complete application, also in [examples/hello.rs](crates/quirekit-ui/examples/hello.rs):

```rust
//! The smallest application: a field, a button and a message.
use gpui_kit::{component::input::InputState, *};
use quirekit_ui::{ButtonKind, Colors, Controls, Locale, Toast, Tone};

struct Hello {
    title: Entity<InputState>,
}

impl Render for Hello {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::current(cx);
        let ui = Controls::desktop(colors);
        let title = self.title.clone();
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .bg(colors.surface)
            .child(div().w(px(240.)).child(ui.input("title", "Title", &title)))
            .child(
                ui.button("save", "Save", ButtonKind::Primary)
                    .on_click(move |_, window, cx| {
                        Toast::new(format!("Saved {}", title.read(cx).value()))
                            .tone(Tone::Success)
                            .show(window, cx);
                    }),
            )
    }
}

fn main() {
    application().with_assets(quirekit_ui::Assets).run(|cx| {
        gpui_kit::init(cx);
        quirekit_ui::set_locale(Locale::english(), cx);
        quirekit_ui::apply_theme(cx);
        gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            let title = cx.new(|cx| InputState::new(window, cx).default_value("Draft"));
            cx.new(|_| Hello { title })
        })
        .detach_and_log_err(cx);
    });
}
```

Run it from a copy of the repository:

```sh
git clone https://github.com/quirekit/quirekit-ui-rs
cd quirekit-ui-rs
cargo run -p quirekit-ui --example hello
```

`Assets` registers the icons. `apply_theme` gives GPUI Kit the same colors and fonts. `Controls::desktop` has compact sizes; `Controls::touch` has targets of at least 44 pixels.

The toolchain is pinned in [rust-toolchain.toml](rust-toolchain.toml), and Rustup installs it on first use. On macOS you also need the Command Line Tools.

## Themes

There is a light and a dark theme. Call `apply_theme` again after each change:

```rust
use gpui_kit::{App, Window, component::{Theme, ThemeMode}};

fn use_dark(window: &mut Window, cx: &mut App) {
    Theme::change(ThemeMode::Dark, Some(window), cx);
    quirekit_ui::apply_theme(cx);
}
```

Take `Colors::current(cx)` in every render so that open windows follow. The two palettes are built in, and there is no setting to replace them for a whole application yet.

## Languages

The text that components write themselves, such as button names, hints and dates, comes in Chinese and English. **Chinese is the default.** Open windows follow a change at once:

```rust
use gpui_kit::App;
use quirekit_ui::{Locale, set_locale};

fn use_system_language(tag: &str, cx: &mut App) {
    let mut locale = Locale::find(tag).unwrap_or_else(Locale::english);
    if locale.code == "en" {
        locale.common.cancel = "Never mind";
    }
    set_locale(locale, cx);
}
```

Every message is a field of `Locale`, so you can change one or start another language from a built-in one. Text that your application passes in is never changed.

## Gallery

The gallery shows every component with working examples, its parameters and its keyboard behavior:

```sh
cargo run -p quirekit-gallery -- --docs --english
```

The pages of the chat components and of Markdown reading come with `cargo run -p quirekit-chat-gallery -- --docs --english`. Leave out `--docs` to start with a sample that uses the components together. `--compact` opens a window the size of a phone. Language and theme can be switched at the top right.

The gallery also runs in a browser. Build it, then open <http://localhost:8473/>:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
sh scripts/web-gallery.sh
python3 -m http.server 8473 --bind 127.0.0.1 --directory target/web-gallery
```

The [documentation site](https://design.quirekit.com/en/gpui/) has a page for every component, in both languages, with the gallery running inside it. Building it needs the same tools. Give it the address it will have, then open <http://localhost:8474/en/gpui/>:

```sh
sh scripts/docs-site.sh http://localhost:8474
python3 -m http.server 8474 --bind 127.0.0.1 --directory target/docs-site
```

## Platforms

| Platform | State |
| --- | --- |
| macOS, Apple silicon | Supported. The interface is used and checked here. |
| Windows, x86-64 | Compiles and passes the tests on Windows. Nobody has opened and checked the interface there yet. |
| Linux, x86-64 | Compiles and passes the tests on Linux. Nobody has opened and checked the interface there yet. |
| iOS | The gallery has an entry for it, and the code passes the compiler's checks. It has not been opened on a device or simulator. |
| Browser | The gallery runs in Chromium. Choosing files does not work, and the page cannot be read by a screen reader. Safari and Firefox have not been tried. |

## Development

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

The interface may still change between releases. Anything under `quirekit_ui::internal` is for QuireKit's own products and can change or go away at any time.

## About QuireKit

[QuireKit](https://quirekit.com/en/) makes document editors and the parts they are built from. Some are open source, some need a commercial license.

| Project | What it is |
| --- | --- |
| [QuireKit Design](https://design.quirekit.com/en/) | The design guidelines behind this library, with MIT components for [Vue](https://design.quirekit.com/en/components/) (`@quirekit/ui`) and [React](https://design.quirekit.com/en/react/components/) (`@quirekit/ui-react`). Each edition is implemented in its own framework. |
| [QuireKit Core](https://docs.quirekit.com/en/) | An editor framework for the web with its own page layout. The core is MIT; the Word features are commercial. |
| [MSFE](https://msfe.quirekit.com/en/) | A Markdown editor framework that always saves the Markdown you wrote. MIT. |
| [lit-docx](https://lit-docx.quirekit.com/en/) | Reads and writes DOCX in browsers and Node. Commercial. |
| [OFD Editor](https://ofd.quirekit.com/en/) | Opens, edits and saves OFD, the Chinese standard for fixed-layout documents. Commercial. |
| [Online editors](https://app.quirekit.com) | Open DOCX, OFD, Markdown and more in the browser, without an account. |

## License

[MIT](LICENSE). Most icons come from Lucide; see the [third-party notices](crates/quirekit-ui/THIRD_PARTY_NOTICES.md). GPUI and GPUI Kit have their own licenses. `quirekit-markdown` and `quirekit-math` name the work they draw on in their `NOTICE.md`, with its licenses beside it, and `vendor/parley` is a changed copy of parley under its own license.
