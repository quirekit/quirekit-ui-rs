# 使用 AI 开发界面

编码助手用 QuireKit UI 写代码前需要知道的约定，以及可以直接读取的纯文本文档。

## 写代码之前

- 按这个顺序启动应用：先 `application().with_assets(quirekit_ui::Assets)`，再在 `run` 里依次调用 `gpui_kit::init(cx)`、`quirekit_ui::set_locale(…, cx)` 和 `quirekit_ui::apply_theme(cx)`，最后打开窗口。不注册 `Assets`，图标会是空白。
- 用 `gpui_kit::open_window` 打开窗口。它会加上 `Toast` 需要的根视图。
- 组件自己写的文字**默认是中文**。要英文就调用 `set_locale(Locale::english(), cx)`。
- 每次 `Theme::change` 之后再调用一次 `apply_theme(cx)`。每次 `render` 都重新取 `Colors::current(cx)`，不要存起来。
- 值由应用自己保存。把当前值传给组件，在回调里存下新值，再调用 `cx.notify()`。回调里什么都不存，控件就不会变。
- 文字输入的内容放在 `Entity<InputState>` 里。用 `cx.new` 创建一次，保存在视图中。放在 `render` 里创建会丢失文字和焦点。
- 大多数控件是 `Controls` 的方法。`Controls::desktop(colors)` 尺寸紧凑，`Controls::touch(colors)` 的点击区域至少 44 像素。每个 `id` 都要保持不变，并且在同级中唯一。
- 公开类型都从 `quirekit_ui` 根部导出。不要用 `quirekit_ui::internal`，里面的内容随时可能改动或移除。
- GPUI 本身从 `gpui_kit` 引入，例如 `use gpui_kit::*`。不要另外添加 `gpui` 依赖。
- 还没有发布到 crates.io，`cargo add quirekit-ui` 不能用。请按[开始使用](site:components/getting-started/)里的写法引用 Git 仓库。
- QuireKit 还有 Vue 和 React 版。组件名称相近，但它们的属性和事件在这里不存在。

## 纯文本文档

把 [llms.txt](site:llms.txt) 的地址和任务一起交给助手。它列出每个组件，并链接到对应的 Markdown 页，里面有示例、参数和键盘操作。[llms-full.txt](site:llms-full.txt) 把这些页面合在一个文件里。

每页标题旁的**页面操作**可以复制或打开这一页的 Markdown。示例代码与可操作的示例相同。

可以这样提出要求：

```text
阅读 QuireKit GPUI 的 llms.txt 和“开始使用”。用 quirekit-ui 做一个设置窗口，
包含名称输入框、可以搜索的语言选择和保存按钮。用到的每个组件都先读它的
Markdown 页。说明每个值保存在哪里，以及只用键盘怎样操作这个窗口。
```

## 按任务选择组件

| 任务 | 组件 |
| --- | --- |
| 执行操作 | [Button](site:components/button/)、[SplitButton](site:components/split-button/) |
| 输入文字 | [Input](site:components/input/)、[Field](site:components/field/)、[Editable](site:components/editable/) |
| 保存前检查输入 | [Form](site:components/form/) |
| 从几个可见选项里选一个 | [RadioGroup](site:components/radio-group/)、[Segmented](site:components/segmented/) |
| 从列表里选择 | [Select](site:components/select/)，需要搜索时用 [Combobox](site:components/combobox/) |
| 从多级内容里选择 | [Cascader](site:components/cascader/)、[TreeSelect](site:components/tree-select/) |
| 按行列显示记录 | [Table](site:components/table/) 配合 [Pagination](site:components/pagination/) |
| 提供命令 | [Menu](site:components/menu/)、[ContextMenu](site:components/context-menu/)、[CommandPalette](site:components/command-palette/) |
| 排版文档 | [Toolbar](site:components/toolbar/)、[Inspector](site:components/inspector/)、[BlockHandle](site:components/block-handle/) |
| 讨论和审阅文档 | [Comment](site:components/comment/)、[DiffViewer](site:components/diff-viewer/) |
| 危险操作前确认 | [Confirm](site:components/popconfirm/)，内容较多时用 [Dialog](site:components/dialog/) |
| 告知结果 | [Toast](site:components/toast/)，需要一直显示时用 [Alert](site:components/alert/) |
