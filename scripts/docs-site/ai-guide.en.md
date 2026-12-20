# Build interfaces with AI

What a coding assistant needs to know before it writes code with QuireKit UI, and where it can read the documentation as plain text.

## Before you write code

- Start the application in this order: `application().with_assets(quirekit_ui::Assets)`, then inside `run` call `gpui_kit::init(cx)`, `quirekit_ui::set_locale(…, cx)` and `quirekit_ui::apply_theme(cx)`, and open the window last. Without `Assets` the icons stay blank.
- Open windows with `gpui_kit::open_window`. It adds the root view that `Toast` needs.
- The text that components write themselves is **Chinese by default**. For English, call `set_locale(Locale::english(), cx)`.
- After every `Theme::change`, call `apply_theme(cx)` again. Take `Colors::current(cx)` in each `render` and do not store it.
- Your application keeps the values. Pass the current value in, store the new one in the callback and call `cx.notify()`. A control whose callback stores nothing does not change.
- Text fields keep their text in an `Entity<InputState>`. Create it once with `cx.new` and keep it in your view. Creating it in `render` loses the text and the focus.
- Most controls are methods of `Controls`. `Controls::desktop(colors)` is compact, and `Controls::touch(colors)` has targets of at least 44 pixels. Every `id` must be stable and unique among its siblings.
- Public types are exported from the root of `quirekit_ui`. Do not use `quirekit_ui::internal`. It can change or go away at any time.
- Take GPUI itself from `gpui_kit`, as in `use gpui_kit::*`. Do not add `gpui` as a separate dependency.
- The crate is not on crates.io yet, so `cargo add quirekit-ui` does not work. Use the Git dependency shown in [Getting started](site:components/getting-started/).
- QuireKit also has Vue and React editions. Their component names are similar, but their props and events do not exist here.

## Documentation as plain text

Give your assistant the address of [llms.txt](site:llms.txt) together with the task. It lists every component with a link to a Markdown page that holds the examples, the parameters and the keyboard behavior. [llms-full.txt](site:llms-full.txt) has all of these pages in one file.

On each page, **Page actions** beside the title copies or opens its Markdown. The examples use the same code as the running gallery.

A request could read like this:

```text
Read the QuireKit GPUI llms.txt and the Getting started page. With quirekit-ui,
build a settings window with a name field, a searchable language picker and a
save button. Read the Markdown page of each component you use. Say where every
value is kept and how the window works with the keyboard alone.
```

## Choose components by task

| Task | Components |
| --- | --- |
| Run an action | [Button](site:components/button/), [SplitButton](site:components/split-button/) |
| Type text | [Input](site:components/input/), [Field](site:components/field/), [Editable](site:components/editable/) |
| Check input before saving | [Form](site:components/form/) |
| Choose one of a few visible options | [RadioGroup](site:components/radio-group/), [Segmented](site:components/segmented/) |
| Choose from a list | [Select](site:components/select/), or [Combobox](site:components/combobox/) to search in it |
| Choose from several levels | [Cascader](site:components/cascader/), [TreeSelect](site:components/tree-select/) |
| Show records in rows and columns | [Table](site:components/table/) with [Pagination](site:components/pagination/) |
| Offer commands | [Menu](site:components/menu/), [ContextMenu](site:components/context-menu/), [CommandPalette](site:components/command-palette/) |
| Format a document | [Toolbar](site:components/toolbar/), [Inspector](site:components/inspector/), [BlockHandle](site:components/block-handle/) |
| Discuss and review a document | [Comment](site:components/comment/), [DiffViewer](site:components/diff-viewer/) |
| Ask before a risky step | [Confirm](site:components/popconfirm/), or [Dialog](site:components/dialog/) for longer content |
| Report a result | [Toast](site:components/toast/), or [Alert](site:components/alert/) when it has to stay |
