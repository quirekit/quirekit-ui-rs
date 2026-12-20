# QuireKit UI

English | [简体中文](README.zh-CN.md)

Components for editors and document software, written in Rust and built on [GPUI Kit](https://gpui-kit.com).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/editor-dark.png">
  <img src="docs/images/editor-light.png" alt="A title with a formatting toolbar above it">
</picture>

## What is in it

- **Editing tools**: toolbars that scroll, wrap or move buttons into a menu; inspector panels; block handles; pickers for colors, styles, symbols and table sizes; selection handles for touch.
- **Review**: comment threads with replies and mentions, tracked change cards, a margin that keeps cards beside their text, and a diff viewer.
- **Forms and choices**: text, number, date, time and file fields; selects, comboboxes, cascading and tree selects; form validation.
- **Data and navigation**: tables, trees, lists, tabs, steps and pagination. Tables and trees with a set height only create the rows in view.
- **Panels and feedback**: dialogs, drawers, menus, popovers, floating panels, messages, progress and image preview.
- **Icons for document work**: the QuireKit icon set, file type icons and progress marks, built into the program.

Your application keeps the values. A component receives the current value, draws it, and reports what the person did.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/comment-dark.png">
  <img src="docs/images/comment-light.png" alt="The gallery page of the comment component">
</picture>

It does not include a text editor, a layout engine or file formats.

## Getting started

The crate is not on crates.io yet. Depend on this repository:

```toml
[dependencies]
gpui-kit = "1"
quirekit-ui = { git = "https://github.com/quirekit/quirekit-ui-rs" }
```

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

Run it from this repository:

```sh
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

Leave out `--docs` to start with the title sample in the first picture. `--compact` opens a window the size of a phone. Language and theme can be switched at the top right.

The gallery also runs in a browser. Build it, then open <http://localhost:8473/>:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
sh scripts/web-gallery.sh
python3 -m http.server 8473 --bind 127.0.0.1 --directory target/web-gallery
```

The documentation site has a page for every component, in both languages, with the gallery running inside it. It needs the same tools. Give it the address it will have:

```sh
sh scripts/docs-site.sh http://localhost:8474
python3 -m http.server 8474 --bind 127.0.0.1 --directory target/docs-site
```

## Platforms

| Platform | State |
| --- | --- |
| macOS, Apple silicon | Supported. The interface is used and checked here. |
| Windows, x86-64 | Compiles on Windows. Nobody has opened and checked the interface there yet. |
| Linux, x86-64 | Compiles on Linux. Nobody has opened and checked the interface there yet. |
| iOS | The gallery has an entry for it, and the code passes the compiler's checks. It has not been opened on a device or simulator. |
| Browser | The gallery runs in Chromium. Choosing files does not work, and the page cannot be read by a screen reader. Safari and Firefox have not been tried. |

## Development

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

The interface may still change between releases. Anything under `quirekit_ui::internal` is for QuireKit's own products and can change or go away at any time.

## License

[MIT](LICENSE). Most icons come from Lucide; see the [third-party notices](crates/quirekit-ui/THIRD_PARTY_NOTICES.md). GPUI and GPUI Kit have their own licenses.
