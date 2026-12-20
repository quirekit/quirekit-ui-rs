# QuireKit UI

[English](README.md) | 简体中文

做编辑器和文档软件用的组件，用 Rust 编写，基于 [GPUI Kit](https://gpui-kit.com)。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/editor-dark.png">
  <img src="docs/images/editor-light.png" alt="标题排版示例，上方是格式工具栏">
</picture>

## 能做什么

- **编辑工具**：可以滚动、换行或把按钮收进菜单的工具栏，属性面板，段落手柄，颜色、样式、符号和表格尺寸选择，触控选区手柄。
- **审阅**：带回复和提及的批注，修订卡片，让卡片对齐正文的侧栏，差异对比。
- **表单与选择**：文字、数字、日期、时间和文件输入，下拉、组合框、级联和树形选择，表单校验。
- **数据与导航**：表格、树、列表、标签页、步骤和分页。表格和树设了高度后只创建看得见的行。
- **面板与反馈**：对话框、抽屉、菜单、弹出面板、浮动面板、轻提示、进度和图片预览。
- **文档图标**：QuireKit 图标、文件类型图标和加载图形，都编入程序。

数据由你的应用保存。组件接收当前值并显示出来，再把用户的操作告诉你。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/comment-dark.png">
  <img src="docs/images/comment-light.png" alt="组件目录中的批注页">
</picture>

这里不含文字编辑器、排版引擎和文件格式读写。

## 开始使用

还没有发布到 crates.io，先直接引用这个仓库：

```toml
[dependencies]
gpui-kit = "1"
quirekit-ui = { git = "https://github.com/quirekit/quirekit-ui-rs" }
```

下面是一个完整的应用，源码在 [examples/hello.rs](crates/quirekit-ui/examples/hello.rs)：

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

在本仓库里运行：

```sh
cargo run -p quirekit-ui --example hello
```

`Assets` 注册图标，`apply_theme` 让 GPUI Kit 使用同样的颜色和字体。`Controls::desktop` 尺寸紧凑，`Controls::touch` 的点击区域至少 44 像素。

工具链版本写在 [rust-toolchain.toml](rust-toolchain.toml) 里，首次使用时由 Rustup 安装。macOS 上还需要 Command Line Tools。

## 主题

有浅色和深色两套。每次切换后再调用一次 `apply_theme`：

```rust
use gpui_kit::{App, Window, component::{Theme, ThemeMode}};

fn use_dark(window: &mut Window, cx: &mut App) {
    Theme::change(ThemeMode::Dark, Some(window), cx);
    quirekit_ui::apply_theme(cx);
}
```

每次渲染时取 `Colors::current(cx)`，已打开的窗口才会跟着变。两套颜色是内置的，目前不能为整个应用换成自己的配色。

## 界面语言

组件自己写的文字，如按钮名称、提示和日期，有中文和英文，**默认中文**。切换后已打开的窗口立即更新：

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

每条文字都是 `Locale` 的一个字段，可以只改一条，也可以在内置语言的基础上做别的语言。应用传入的文字不受影响。

## 组件目录

组件目录里有每个组件的可操作示例、参数和键盘操作：

```sh
cargo run -p quirekit-gallery -- --docs
```

加上 `--english` 以英文启动。去掉 `--docs` 会先打开第一张图里的标题示例，`--compact` 打开手机大小的窗口。语言和主题都可以在右上角切换。

组件目录也能在浏览器里运行。构建后打开 <http://localhost:8473/>：

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
sh scripts/web-gallery.sh
python3 -m http.server 8473 --bind 127.0.0.1 --directory target/web-gallery
```

文档站为每个组件准备了中英文页面，里面嵌入可操作的组件目录。构建需要同样的工具，参数是网站将来的地址：

```sh
sh scripts/docs-site.sh http://localhost:8474
python3 -m http.server 8474 --bind 127.0.0.1 --directory target/docs-site
```

## 平台

| 平台 | 状态 |
| --- | --- |
| macOS（Apple 芯片） | 支持，界面在这里使用和检查。 |
| Windows（x86-64） | 可以在 Windows 上编译，界面还没有人工打开检查过。 |
| Linux（x86-64） | 可以在 Linux 上编译，界面还没有人工打开检查过。 |
| iOS | 组件目录有 iOS 入口，代码通过了编译器检查，还没有在设备或模拟器上打开过。 |
| 浏览器 | 组件目录可以在 Chromium 里运行。不能选择文件，读屏软件读不到内容。还没有在 Safari 和 Firefox 里试过。 |

## 开发

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

各版本之间接口仍可能变动。`quirekit_ui::internal` 里的内容供 QuireKit 自己的产品使用，随时可能改动或移除。

## 许可

[MIT](LICENSE)。图标大多来自 Lucide，见[第三方声明](crates/quirekit-ui/THIRD_PARTY_NOTICES.md)。GPUI 和 GPUI Kit 有各自的许可。
