<div align="center">
  <img src="docs/images/logo.svg" width="72" alt="QuireKit 标志">
  <h1>QuireKit UI</h1>
  <p><b>编辑器里，正文之外的那些界面</b><br>为 GPUI 应用准备的工具栏、批注、修订、选择器和面板</p>
  <p><a href="https://design.quirekit.com/gpui/">文档</a> &nbsp;·&nbsp; <a href="https://design.quirekit.com/gpui/components/comment/">在线试用</a> &nbsp;·&nbsp; <a href="#开始使用">快速开始</a> &nbsp;·&nbsp; <a href="README.md">English</a> &nbsp;·&nbsp; 简体中文</p>
  <a href="https://github.com/quirekit/quirekit-ui-rs/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/quirekit/quirekit-ui-rs/ci.yml?branch=main&label=CI&style=flat-square&labelColor=27324d" alt="CI"></a>
  <a href="https://github.com/quirekit/quirekit-ui-rs/actions/workflows/ci.yml"><img src="https://img.shields.io/badge/tested%20on-macOS%20%7C%20Windows%20%7C%20Linux-4b67f2?style=flat-square&labelColor=27324d" alt="Tested on macOS, Windows and Linux"></a>
  <a href="#平台"><img src="https://img.shields.io/badge/runs%20in-desktop%20%7C%20browser-4b67f2?style=flat-square&labelColor=27324d" alt="Runs on the desktop and in the browser"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-4b67f2?style=flat-square&labelColor=27324d" alt="MIT license"></a>
  <br>
  <a href="rust-toolchain.toml"><img src="https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Fquirekit%2Fquirekit-ui-rs%2Fmain%2Frust-toolchain.toml&query=%24.toolchain.channel&label=Rust&color=4b67f2&style=flat-square&labelColor=27324d" alt="Rust version"></a>
  <a href="https://docs.rs/gpui/0.3.0/gpui/"><img src="https://img.shields.io/badge/GPUI-0.3-4b67f2?style=flat-square&labelColor=27324d" alt="GPUI 0.3"></a>
  <a href="https://gpui-kit.com"><img src="https://img.shields.io/badge/GPUI%20Kit-1.0-4b67f2?style=flat-square&labelColor=27324d" alt="GPUI Kit 1.0"></a>
  <a href="https://design.quirekit.com/gpui/"><img src="https://img.shields.io/badge/docs-online-4b67f2?style=flat-square&labelColor=27324d" alt="Documentation"></a>
  <a href="https://design.quirekit.com/gpui/llms.txt"><img src="https://img.shields.io/badge/AI-llms.txt-4b67f2?style=flat-square&labelColor=27324d" alt="llms.txt"></a>
</div>

<div align="center">
  <br>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/zh/hero-dark.webp">
  <img src="docs/images/zh/hero-light.webp" alt="一份文档，带有工具栏、大纲、浮动工具、批注和修订">
</picture>
  <p><sub>用 QuireKit UI 画出的画面，示例正文之外都是可以操作的组件。</sub></p>
  <p>同一套设计的其他版本：<a href="https://design.quirekit.com/components/">Vue</a> &nbsp;·&nbsp; <a href="https://design.quirekit.com/react/components/">React</a> &nbsp;·&nbsp; <b>GPUI</b> &nbsp;·&nbsp; <a href="https://design.quirekit.com/design/">设计规范</a></p>
</div>

QuireKit UI 是面向编辑器和文档软件的 Rust 组件库，基于 [GPUI Kit](https://gpui-kit.com)。

## 为编辑器而做

<table>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/zh/review-dark.webp">
        <img src="docs/images/zh/review-light.webp" alt="修订卡片，旁边是正在提及同事的批注">
      </picture><br>
      <b>批注与修订</b><br>
      批注支持回复和提及，修订可以逐条接受或拒绝，侧栏让每张卡片对齐对应的正文。
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/zh/selection-dark.webp">
        <img src="docs/images/zh/selection-light.webp" alt="选中文字上方的浮动工具条和展开的颜色面板">
      </picture><br>
      <b>选区旁的工具</b><br>
      工具条跟随选中的文字，始终留在窗口内，颜色面板也在手边。
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/zh/blocks-dark.webp">
        <img src="docs/images/zh/blocks-light.webp" alt="标题、正文、列表、图片和表格旁的手柄，以及展开的菜单">
      </picture><br>
      <b>段落手柄</b><br>
      显示段落类型，拖动可以移动，点击打开菜单。
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/zh/overflow-dark.webp">
        <img src="docs/images/zh/overflow-light.webp" alt="同一个工具栏的换行、滚动和收起三种方式">
      </picture><br>
      <b>放得下的工具栏</b><br>
      空间不够时，按钮可以换行、滚动或收进菜单，由你决定。
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/zh/touch-dark.webp">
        <img src="docs/images/zh/touch-light.webp" alt="手机布局中的选区手柄和编辑栏">
      </picture><br>
      <b>触屏尺寸</b><br>
      点击区域不小于 44 像素，选区两端有拖动手柄，键盘上方有编辑栏。
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/zh/diff-dark.webp">
        <img src="docs/images/zh/diff-light.webp" alt="一份文本文件，删除一行，增加两行">
      </picture><br>
      <b>差异对比</b><br>
      标出增删的行和行号，分段可以折叠，也能切换到原文。
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/zh/insert-dark.webp">
        <img src="docs/images/zh/insert-light.webp" alt="表格尺寸选择和符号列表">
      </picture><br>
      <b>文档常用的选择器</b><br>
      表格尺寸、符号、样式和颜色，都可以用键盘选择。
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/calendar-dark.webp">
        <img src="docs/images/calendar-light.webp" alt="同一个月份，英文从周日开始，中文从周一开始">
      </picture><br>
      <b>中英文即时切换</b><br>
      按钮名称、提示、日期和每周的第一天，在已打开的窗口里立即更新。
    </td>
  </tr>
</table>

十秒钟的实际操作：设置文字格式，接受修订，回复批注，再从命令面板切换到深色。

<img src="docs/images/zh/demo.webp" alt="设置文字格式，接受修订，回复批注，切换到深色外观">

## 实际应用

QuireKit 自己的原生文档编辑器，工具栏、对话框、菜单、批注和修订卡片、各种选择器都来自这个组件库。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/editor-dark.webp">
  <img src="docs/images/editor-light.webp" alt="原生文档编辑器：页签和工具栏、大纲、一页报告，以及旁边的批注和修订">
</picture>

<table>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/formula-dark.webp">
        <img src="docs/images/formula-light.webp" alt="编辑公式的对话框">
      </picture><br>
      带工具栏的对话框
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/find-dark.webp">
        <img src="docs/images/find-light.webp" alt="查找替换面板">
      </picture><br>
      由输入框、分段选择和复选框组成的浮动面板
    </td>
  </tr>
</table>

这个编辑器还在开发中，**不包含在本仓库里**。分页排版、公式编辑和 Word 功能属于编辑器，本仓库提供的是它们周围的组件。

## 能做什么

下面按用途列出一部分。[文档站](https://design.quirekit.com/gpui/components/)有完整目录，每个页面都能在浏览器里直接操作真实组件。

| 分类 | 组件 |
| --- | --- |
| 基础 | [Button](https://design.quirekit.com/gpui/components/button/)、[ToolButton](https://design.quirekit.com/gpui/components/tool-button/)、[ToggleButton](https://design.quirekit.com/gpui/components/toggle-button/)、[Icon](https://design.quirekit.com/gpui/components/icon/)、[FileIcon](https://design.quirekit.com/gpui/components/file-icon/)、[Kbd](https://design.quirekit.com/gpui/components/kbd/) |
| 编辑 | [Toolbar](https://design.quirekit.com/gpui/components/toolbar/)、[EditBar](https://design.quirekit.com/gpui/components/edit-bar/)、[BlockHandle](https://design.quirekit.com/gpui/components/block-handle/)、[SelectionHandles](https://design.quirekit.com/gpui/components/selection-handles/)、[SelectionGesture](https://design.quirekit.com/gpui/components/selection-gesture/)、[SplitButton](https://design.quirekit.com/gpui/components/split-button/)、[ToolSplit](https://design.quirekit.com/gpui/components/tool-split/) |
| 审阅 | [Comment](https://design.quirekit.com/gpui/components/comment/)、[DiffViewer](https://design.quirekit.com/gpui/components/diff-viewer/)、[Timeline](https://design.quirekit.com/gpui/components/timeline/)、[Avatar](https://design.quirekit.com/gpui/components/avatar/) |
| 选择 | [ColorPicker](https://design.quirekit.com/gpui/components/color-picker/)、[Swatches](https://design.quirekit.com/gpui/components/swatches/)、[SymbolPicker](https://design.quirekit.com/gpui/components/symbol-picker/)、[GridPicker](https://design.quirekit.com/gpui/components/table-size-picker/)、[EmojiPicker](https://design.quirekit.com/gpui/components/emoji-picker/)、[PresetGallery](https://design.quirekit.com/gpui/components/preset-gallery/)、[IconChoices](https://design.quirekit.com/gpui/components/icon-choices/) |
| 表单 | [Form](https://design.quirekit.com/gpui/components/form/)、[Input](https://design.quirekit.com/gpui/components/input/)、[NumberInput](https://design.quirekit.com/gpui/components/input-number/)、[TagsInput](https://design.quirekit.com/gpui/components/tags-input/)、[Select](https://design.quirekit.com/gpui/components/select/)、[Combobox](https://design.quirekit.com/gpui/components/combobox/)、[Cascader](https://design.quirekit.com/gpui/components/cascader/)、[TreeSelect](https://design.quirekit.com/gpui/components/tree-select/)、[DatePicker](https://design.quirekit.com/gpui/components/date-picker/)、[DropZone](https://design.quirekit.com/gpui/components/file-upload/) |
| 数据 | [Table](https://design.quirekit.com/gpui/components/table/)、[Tree](https://design.quirekit.com/gpui/components/tree-view/)、[Tabs](https://design.quirekit.com/gpui/components/tabs/)、[Breadcrumb](https://design.quirekit.com/gpui/components/breadcrumb/)、[Steps](https://design.quirekit.com/gpui/components/steps/)、[Pagination](https://design.quirekit.com/gpui/components/pagination/)、[Descriptions](https://design.quirekit.com/gpui/components/descriptions/) |
| 面板 | [Dialog](https://design.quirekit.com/gpui/components/dialog/)、[Drawer](https://design.quirekit.com/gpui/components/drawer/)、[Popover](https://design.quirekit.com/gpui/components/popover/)、[Menu](https://design.quirekit.com/gpui/components/menu/)、[ContextMenu](https://design.quirekit.com/gpui/components/context-menu/)、[CommandPalette](https://design.quirekit.com/gpui/components/command-palette/)、[Inspector](https://design.quirekit.com/gpui/components/inspector/)、[FloatingPanel](https://design.quirekit.com/gpui/components/floating-panel/)、[Split](https://design.quirekit.com/gpui/components/splitter/) |
| 反馈 | [Toast](https://design.quirekit.com/gpui/components/toast/)、[Alert](https://design.quirekit.com/gpui/components/alert/)、[Progress](https://design.quirekit.com/gpui/components/progress/)、[Skeleton](https://design.quirekit.com/gpui/components/skeleton/)、[Empty](https://design.quirekit.com/gpui/components/empty-state/)、[Tooltip](https://design.quirekit.com/gpui/components/tooltip/) |
| 图片 | [Image](https://design.quirekit.com/gpui/components/image/)、[ImagePreview](https://design.quirekit.com/gpui/components/image-preview/)、[Carousel](https://design.quirekit.com/gpui/components/carousel/)、[Attachments](https://design.quirekit.com/gpui/components/attachments/) |
| AI 对话 | [MessageList](https://design.quirekit.com/gpui/components/message-list/)、[Message](https://design.quirekit.com/gpui/components/message/)、[Composer](https://design.quirekit.com/gpui/components/composer/)、[MessageActions](https://design.quirekit.com/gpui/components/message-actions/)、[Confirmation](https://design.quirekit.com/gpui/components/confirmation/)、[Process](https://design.quirekit.com/gpui/components/process/)、[ChatControls](https://design.quirekit.com/gpui/components/chat-controls/) |

数据由你的应用保存。组件接收当前值并显示出来，再把用户的操作告诉你。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/comment-dark.png">
  <img src="docs/images/comment-light.png" alt="组件目录中的批注页">
</picture>

这里不含文字编辑器和文件格式读写。旁边还有几个 crate：

- `quirekit-chat` 画出与 AI 助手的对话：消息列表，思考、工具步骤、确认和提问等片段，回答的操作与版本，以及带提及和草稿的输入框。数据由你的应用给出，操作以事件报告，它本身不连接模型。
- `quirekit-prose` 把 Markdown、代码和公式排成适合阅读的样子，回答还在生成时也能显示。
- `quirekit-markdown` 是增量的 Markdown 解析器，支持 GFM 以及公式、脚注、容器等扩展语法。
- `quirekit-math` 解析 LaTeX，在 LaTeX 与 Word OMML 之间转换，并排版公式。
- `quirekit-text` 排版段落，支持中文的间距与两端对齐。

## 可以核对的细节

| 内容 | 出处 |
| --- | --- |
| 每次推送都在 macOS、Windows 和 Linux 上做静态检查和测试。 | [CI 配置](.github/workflows/ci.yml)、[最近的运行](https://github.com/quirekit/quirekit-ui-rs/actions/workflows/ci.yml) |
| 每个组件都有可操作的示例、参数和键盘说明，缺一项测试就会失败。 | [组件目录的测试](apps/gallery/src/tests/reference.rs) |
| 同一份组件目录既是桌面应用，也能在浏览器里运行。 | [桌面版](apps/gallery/src/main.rs)、[浏览器版](apps/gallery-web/src/lib.rs) |
| 控件带有供辅助技术读取的角色和名称，可以用键盘操作。 | [以表格为例](crates/quirekit-ui/src/data/table.rs) |
| 切换语言后，已打开的窗口立即更新。 | [语言测试](crates/quirekit-ui/tests/locale.rs) |
| 表格和树设了高度后，只创建看得见的行。 | [行的实现](crates/quirekit-ui/src/data/rows.rs) |
| 面向文档工作的图标编入程序，不需要另外附带文件。 | [图标](crates/quirekit-ui/src/icons/mod.rs) |
| 文档同时提供纯文本，AI 编程工具可以直接读取。 | [llms.txt](https://design.quirekit.com/gpui/llms.txt)、[AI 使用说明](https://design.quirekit.com/gpui/components/ai-guide/) |

## 与 GPUI Kit 的关系

[GPUI Kit](https://github.com/longbridge/gpui-kit) 提供基础能力：窗口、文字输入、滚动、浮层，以及丰富的通用组件。QuireKit UI 建立在它之上，补充编辑器需要的部分，并统一外观。两者是补充关系，不是替代。你可以在同一个窗口里混用两边的组件，`apply_theme` 会让它们使用相同的颜色和字体。

## 开始使用

### 安装

还没有发布到 crates.io，先直接引用这个仓库：

```toml
[dependencies]
gpui-kit = "1"
quirekit-ui = { git = "https://github.com/quirekit/quirekit-ui-rs" }
```

### 第一个窗口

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

克隆仓库后运行：

```sh
git clone https://github.com/quirekit/quirekit-ui-rs
cd quirekit-ui-rs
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

对话组件和 Markdown 阅读的页面用 `cargo run -p quirekit-chat-gallery -- --docs` 打开。加上 `--english` 以英文启动。去掉 `--docs` 会先打开一个组合使用多种组件的示例，`--compact` 打开手机大小的窗口。语言和主题都可以在右上角切换。

组件目录也能在浏览器里运行。构建后打开 <http://localhost:8473/>：

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
sh scripts/web-gallery.sh
python3 -m http.server 8473 --bind 127.0.0.1 --directory target/web-gallery
```

[文档站](https://design.quirekit.com/gpui/)为每个组件准备了中英文页面，里面嵌入可操作的组件目录。构建需要同样的工具，参数是网站将来的地址。构建后打开 <http://localhost:8474/gpui/>：

```sh
sh scripts/docs-site.sh http://localhost:8474
python3 -m http.server 8474 --bind 127.0.0.1 --directory target/docs-site
```

## 平台

| 平台 | 状态 |
| --- | --- |
| macOS（Apple 芯片） | 支持，界面在这里使用和检查。 |
| Windows（x86-64） | 可以在 Windows 上编译并通过测试，界面还没有人工打开检查过。 |
| Linux（x86-64） | 可以在 Linux 上编译并通过测试，界面还没有人工打开检查过。 |
| iOS | 组件目录有 iOS 入口，代码通过了编译器检查，还没有在设备或模拟器上打开过。 |
| 浏览器 | 组件目录可以在 Chromium 里运行。不能选择文件，读屏软件读不到内容。还没有在 Safari 和 Firefox 里试过。 |

## 开发

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

各版本之间接口仍可能变动。`quirekit_ui::internal` 里的内容供 QuireKit 自己的产品使用，随时可能改动或移除。

## 关于 QuireKit

[QuireKit](https://quirekit.com/) 做文档编辑器，也做构成编辑器的各个部分。其中一些开源，一些需要商业授权。

| 项目 | 简介 |
| --- | --- |
| [QuireKit Design](https://design.quirekit.com/) | 这个组件库遵循的设计规范，另有 MIT 许可的 [Vue](https://design.quirekit.com/components/)（`@quirekit/ui`）和 [React](https://design.quirekit.com/react/components/)（`@quirekit/ui-react`）组件。各版本在自己的框架里分别实现。 |
| [QuireKit Core](https://docs.quirekit.com/) | 自带分页排版的 Web 编辑器框架。内核为 MIT 许可，Word 功能需要商业授权。 |
| [MSFE](https://msfe.quirekit.com/) | 源码优先的 Markdown 编辑器框架，保存的始终是你写下的 Markdown。MIT 许可。 |
| [lit-docx](https://lit-docx.quirekit.com/) | 在浏览器和 Node 中读写 DOCX。商业授权。 |
| [OFD Editor](https://ofd.quirekit.com/) | 打开、编辑和保存 OFD 版式文档。商业授权。 |
| [在线编辑器](https://app.quirekit.com) | 在浏览器中打开 DOCX、OFD、Markdown 等文件，无需注册。 |

## 许可

[MIT](LICENSE)。图标大多来自 Lucide，见[第三方声明](crates/quirekit-ui/THIRD_PARTY_NOTICES.md)。GPUI 和 GPUI Kit 有各自的许可。`quirekit-markdown` 与 `quirekit-math` 在各自的 `NOTICE.md` 里写明所依据的项目，许可文本放在旁边；`vendor/parley` 是修改过的 parley，按它自己的许可使用。
