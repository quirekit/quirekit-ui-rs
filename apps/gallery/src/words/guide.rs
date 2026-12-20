//! The directory and the reference text of the basic controls.
use super::Words;

pub(super) const WORDS: Words = &[
    ("操作", "Actions"),
    ("表单与选择", "Forms & choices"),
    ("浮层", "Overlays"),
    ("展示", "Display"),
    ("反馈", "Feedback"),
    ("数据与导航", "Data & navigation"),
    ("批注与修订", "Comments & revisions"),
    ("编辑器工具", "Editor tools"),
    ("图标与品牌", "Icons & brand"),
    ("按钮", "Button"),
    (
        "触发一次操作。用主按钮突出最重要的动作。",
        "Triggers one action. Use a primary button for the most important one.",
    ),
    (
        "点击按钮试试不同的操作。聚焦后也可以按空格或回车。",
        "Click the buttons to try different actions. When focused, Space and Enter work too.",
    ),
    ("图标按钮", "Icon button"),
    (
        "在工具栏内用图标表示常用操作，悬停时显示操作名称。",
        "Shows a common toolbar action as an icon, with its name on hover.",
    ),
    (
        "点击加号与减号调整缩放比例，点击复位图标回到 100%。",
        "Click plus and minus to zoom. Click the reset icon to return to 100%.",
    ),
    ("切换按钮", "Toggle button"),
    (
        "用按下状态显示格式是否生效，可同时启用多项。",
        "Looks pressed while a format is on. Several can be on at once.",
    ),
    (
        "分别切换加粗、下划线和删除线，观察下方的文字变化。",
        "Toggle bold, underline and strikethrough, and watch the text below.",
    ),
    ("输入框", "Text field"),
    (
        "输入一行文字。可以清空内容，也可以限制编辑。",
        "Takes one line of text. It can be cleared, and editing can be limited.",
    ),
    (
        "点击输入框或按 Tab 聚焦。右侧的清空按钮只在内容可编辑且非空时出现。",
        "Click the field or press Tab to focus it. The clear button appears only when the field is editable and has text.",
    ),
    ("表单字段", "Form field"),
    (
        "给输入框配上可点击的标签，以及提示或校验信息。",
        "Adds a clickable label to a field, plus a hint or an error.",
    ),
    (
        "清空标题查看错误提示。重新输入有效标题后，原来的提示会恢复。",
        "Clear the title to see the error. Enter a valid title and the hint comes back.",
    ),
    ("复选框", "Checkbox"),
    (
        "选择零个或多个项目，全选框可以显示部分选中的状态。",
        "Selects any number of items. A select-all box can show a partial selection.",
    ),
    (
        "取消全部选项，查看组标题上的提示。勾选共享条款，观察下方说明如何变化。",
        "Clear every option to see the message on the group title. Accept the sharing terms and watch the note below change.",
    ),
    ("开关", "Switch"),
    (
        "切换一项立即生效的设置，整行文字和开关都可以点击。",
        "Turns a setting on or off at once. The whole row can be clicked, text included.",
    ),
    (
        "关闭自动保存会禁用第二个开关。重新开启后，原来的选择会保留。",
        "Turning off autosave disables the second switch. Turn it back on and the earlier choice is still there.",
    ),
    ("单选组", "Radio group"),
    (
        "在一组互斥的选项中选择一项，适合表单设置。",
        "Selects one of several exclusive options. Good for settings in a form.",
    ),
    (
        "用方向键改变行距。禁用项会被跳过，整组只占一个 Tab 停靠点。",
        "Change the line spacing with the arrow keys. Disabled options are skipped, and the group is a single Tab stop.",
    ),
    ("分段控件", "Segmented control"),
    (
        "切换少量并列选项，选中块标明当前模式。",
        "Switches between a few options side by side. The selected block marks the current mode.",
    ),
    (
        "切换文字的对齐方式。重复选择当前项会保留选中状态。",
        "Change the text alignment. Choosing the current option again keeps it selected.",
    ),
    ("下拉选择", "Select"),
    (
        "从较长的列表中选择一项，收起时只占一行。",
        "Picks one item from a longer list and takes one line when closed.",
    ),
    (
        "展开后用方向键移动，按回车确认。列表打开时停在当前选项。",
        "Open it, move with the arrow keys and confirm with Enter. The list opens at the current option.",
    ),
    ("标签页", "Tabs"),
    (
        "在同一位置切换几块并列的内容。",
        "Switches between several pieces of content in the same place.",
    ),
    (
        "点击标签切换内容。用方向键移动焦点，再按回车打开。",
        "Click a tab to switch. Move the focus with the arrow keys, then press Enter to open.",
    ),
    ("文字提示", "Tooltip"),
    (
        "指针停留时说明图标的含义，并附上快捷键。",
        "Explains an icon while the pointer rests on it, with its shortcut.",
    ),
    (
        "把指针停在图标上约半秒。移开、按下或滚动后提示消失。",
        "Rest the pointer on an icon for about half a second. The tip goes away when you move off, press or scroll.",
    ),
    ("弹出面板", "Popover"),
    (
        "在按钮旁展开一小组设置，不离开当前页面。",
        "Opens a small group of settings beside a button, without leaving the page.",
    ),
    (
        "打开面板调整页面。点击外部或按 Esc 关闭，焦点回到按钮。",
        "Open the panel to adjust the page. Click outside or press Esc to close it, and the focus returns to the button.",
    ),
    ("菜单", "Menu"),
    (
        "从一个按钮展开一组命令，支持快捷键说明、勾选和子菜单。",
        "Opens a set of commands from a button, with shortcuts, check marks and submenus.",
    ),
    (
        "聚焦按钮后按回车打开，用上下键移动，再按回车执行。",
        "Focus the button and press Enter to open. Move with the up and down keys, then press Enter to run.",
    ),
    ("对话框", "Dialog"),
    (
        "暂停页面操作，先完成一个需要确认或填写的任务。",
        "Pauses the page until a task that needs an answer is done.",
    ),
    (
        "打开后直接输入新名称，按回车保存。按 Esc 放弃修改。",
        "Type a new name right after it opens and press Enter to save. Press Esc to discard the change.",
    ),
    ("步进器", "Stepper"),
    (
        "按固定步长调整整数，适合字号等有明确上下限的数值。",
        "Adjusts a whole number in fixed steps. Good for values with clear limits, such as a font size.",
    ),
    (
        "调整字号试试。到达 12 或 32 时，对应方向的按钮会禁用。",
        "Try changing the font size. At 12 or 32 the button in that direction is disabled.",
    ),
    ("图标单选", "Icon choices"),
    (
        "用一组图标表示互斥的格式选项，适合紧凑工具栏。",
        "Shows exclusive formats as a group of icons. Good for compact toolbars.",
    ),
    (
        "选择一个图标改变标题对齐，再次点击同一图标不会取消选择。",
        "Choose an icon to change how the title is aligned. Clicking the same icon again does not clear it.",
    ),
    ("色板", "Swatches"),
    (
        "从一组命名颜色里挑选墨色。选中环标明当前颜色。",
        "Picks an ink from a set of named colors. A ring marks the current one.",
    ),
    (
        "选择一种颜色，再切换明暗主题。纸面和文字的墨色保持不变。",
        "Choose a color, then switch between light and dark. The paper and its ink stay the same.",
    ),
    ("图标", "Icon"),
    (
        "与网页组件共用同一套图标，包含段落、表格、批注等编辑器专用图形。",
        "The same icons as the web components, including editor ones for paragraphs, tables and comments.",
    ),
    (
        "按分组浏览，或搜索中英文名称。点击图标复制对应的 Rust 名称。",
        "Browse by group, or search in Chinese or English. Click an icon to copy its Rust name.",
    ),
    ("文件图标", "File icon"),
    (
        "用颜色和缩写区分文件类型，可以直接按文件名识别。",
        "Tells file types apart by color and abbreviation, and can read the type from a file name.",
    ),
    (
        "把扩展名改成 pdf、xlsx 或 ofd 试试，图标会立即变化。",
        "Change the extension to pdf, xlsx or ofd. The icon changes at once.",
    ),
    ("加载", "Spinner"),
    (
        "表示操作正在进行，适合没有明确进度的短暂等待。",
        "Shows that something is in progress. Good for short waits without a known progress.",
    ),
    (
        "点击按钮切换状态。系统要求减少动态效果时，圆环保持静止。",
        "Click the button to change the state. The ring stays still when the system asks for reduced motion.",
    ),
    ("标志", "Logo"),
    (
        "QuireKit 标志，分为单独的图形和蓝底应用图标。",
        "The QuireKit logo, as a mark on its own and as an app icon on blue.",
    ),
    (
        "切换尺寸和明暗主题，查看线条在不同大小下的清晰度。",
        "Change the size and the theme to see how clear the lines stay.",
    ),
    (
        "Logo::mark().size(px(40.))\n\n// 蓝底白标，用于应用图标。\nLogo::tile().size(px(40.))",
        "Logo::mark().size(px(40.))\n\n// White on blue, for an app icon.\nLogo::tile().size(px(40.))",
    ),
    ("操作层级", "Levels of emphasis"),
    ("缩放工具", "Zoom tools"),
    ("组合文字格式", "Combined text formats"),
    ("编辑、只读与禁用", "Editable, read-only and disabled"),
    ("标题校验", "Checking a title"),
    ("全选与组校验", "Select all, and checking a group"),
    ("关联设置", "Linked settings"),
    ("选择行距", "Choose line spacing"),
    ("适应标签宽度", "Sized to the labels"),
    ("选择正文字体", "Choose a body font"),
    ("切换侧栏内容", "Switch the sidebar"),
    ("图标与快捷键", "Icons and shortcuts"),
    ("页面设置", "Page settings"),
    ("文档操作", "Document actions"),
    ("重命名文档", "Rename a document"),
    ("调整字号", "Adjust the font size"),
    ("标题对齐", "Title alignment"),
    ("浏览图标", "Browse icons"),
    ("按文件名识别", "Recognized by file name"),
    ("刷新预览", "Refresh a preview"),
    ("标志尺寸", "Logo sizes"),
    ("必填", "Required"),
    (
        "同级唯一且稳定。修改标签或切换主题时沿用同一个标识。",
        "Unique among siblings and stable. Keep the same id when the label or theme changes.",
    ),
    (
        "传入主题色使用桌面密度，或传入 ToolStyle::touch(colors)。",
        "Pass the theme colors for desktop density, or ToolStyle::touch(colors).",
    ),
    (
        "保持当前值，阻止点击和键盘激活。",
        "Keeps the current value and blocks clicks and keys.",
    ),
    (
        "QuireKit 图标名称。在 Icon 页面搜索并复制。",
        "Name of a QuireKit icon. Find and copy it on the Icon page.",
    ),
    ("未绑定", "Not bound"),
    (
        "鼠标或键盘激活时执行回调。",
        "Runs when activated with the mouse or keyboard.",
    ),
    (
        "接收下一状态，更新宿主中的布尔值。",
        "Receives the next state, to update the host's boolean.",
    ),
    (
        "任意按钮。展开时保持按下的底色，禁用时不会展开。",
        "Any button. It stays pressed while open, and does not open when disabled.",
    ),
    (
        "与触发器对齐的一角。工具栏右端适合使用 TopRight。",
        "The corner aligned with the trigger. TopRight suits the right end of a toolbar.",
    ),
    (
        "可见按钮文字，同时作为辅助功能名称。",
        "The visible text, also used as the accessible name.",
    ),
    (
        "操作名称，同时用作图标的悬停提示和辅助功能名称。",
        "Name of the action, also used as the icon's tooltip and accessible name.",
    ),
    (
        "供辅助功能读取的名称。占位文字由 InputState 单独设置。",
        "The accessible name. The placeholder is set on InputState.",
    ),
    (
        "显示在输入框上方。点击标签会聚焦输入框。",
        "Shown above the field. Clicking it focuses the field.",
    ),
    (
        "显示在控件旁。点击文字也会切换当前值。",
        "Shown beside the control. Clicking the text changes the value too.",
    ),
    (
        "供辅助功能读取的组名。每个选项有自己的标签。",
        "The accessible name of the group. Each option has its own label.",
    ),
    (
        "Primary 主操作，Neutral 次操作，Ghost 轻量操作，Danger 危险操作。",
        "Primary for the main action, Neutral for a secondary one, Ghost for a light one, Danger for a risky one.",
    ),
    ("无", "None"),
    ("在文字前添加图标。", "Adds an icon before the text."),
    ("布局方法", "Layout method"),
    ("按内容", "From the content"),
    (
        "使按钮占满父容器的可用宽度。",
        "Makes the button fill the width of its parent.",
    ),
    ("按布局", "From the layout"),
    (
        "设置图标按钮的宽与高。触控布局可用 .size(px(44.))。",
        "Sets the width and height of an icon button. Use .size(px(44.)) for touch.",
    ),
    (
        "按下时显示选中底色，并同步辅助功能的按下状态。",
        "Shows the selected background while pressed and reports it to assistive technology.",
    ),
    (
        "补充可见文字。图标按钮需要同时给文字留出宽度。",
        "Adds visible text. Leave room for it next to the icon.",
    ),
    (
        "等待操作完成，阻止再次激活。无图标时显示进度动画。",
        "Waits for the action to finish and blocks another one. Without an icon it shows a spinner.",
    ),
    ("按用途", "By purpose"),
    (
        "声明按下状态。切换按钮默认跟随 pressed。",
        "States whether it is pressed. A toggle button follows pressed by default.",
    ),
    (
        "指针停留时显示的说明。图标按钮默认使用 label。",
        "Shown while the pointer rests on it. Icon buttons use label by default.",
    ),
    ("无参数", "No arguments"),
    ("不显示", "Hidden"),
    (
        "在文字后添加向下箭头，用于打开菜单或面板的按钮。",
        "Adds a down arrow after the text, for buttons that open a menu or panel.",
    ),
    ("内部管理", "Managed internally"),
    (
        "保存焦点句柄，便于关闭面板后恢复焦点。",
        "Keeps a focus handle, to restore the focus after a panel closes.",
    ),
    (
        "由宿主创建并持有，复用文字、选区与输入法状态。",
        "Created and kept by the host. It holds the text, the selection and the input method state.",
    ),
    (
        "None 仅显示标签，Hint 显示说明，Error 显示校验信息。",
        "None shows only the label, Hint a note, Error what is wrong.",
    ),
    (
        "可编辑且非空时提供清空按钮。",
        "Offers a clear button while editable and not empty.",
    ),
    (
        "可以选中和复制，禁止修改。",
        "Can be selected and copied, but not changed.",
    ),
    (
        "在创建 InputState 时设置占位文字。",
        "Set the placeholder when you create the InputState.",
    ),
    ("输入事件", "Input events"),
    ("按需订阅", "Subscribe as needed"),
    (
        "需要实时校验时订阅输入状态，渲染时读取 value()。",
        "Subscribe to the input state to check while typing, and read value() when rendering.",
    ),
    (
        "Unchecked 未选，Checked 已选，Indeterminate 部分选中。",
        "Unchecked, Checked, or Indeterminate for a partial selection.",
    ),
    (
        "半选时激活请求选中。父项状态由子项推导。",
        "Activating a partial box asks for checked. The state of a parent is derived from its children.",
    ),
    (
        "说明位于标签下方，方框对齐首行。",
        "The note sits below the label. The box lines up with the first line.",
    ),
    (
        "Xs、Sm、Md、Lg、Xl，方框依次为 12、14、16、18、20。",
        "Xs, Sm, Md, Lg and Xl. The boxes are 12, 14, 16, 18 and 20.",
    ),
    (
        "优先突出说明，没有说明时突出标签。方框保留选择状态。",
        "Highlights the note, or the label without one. The box keeps its state.",
    ),
    ("可选", "Optional"),
    (
        "error 接收 Option<SharedString>。共享错误由组标题展示一次。",
        "error takes an Option<SharedString>. The group title shows a shared error once.",
    ),
    (
        "表示当前开关值。点击标签和滑块共用一次回调。",
        "Whether it is on. The label and the knob share one callback.",
    ),
    ("Choice<T> 序列", "A sequence of Choice<T>"),
    (
        "用 Choice::new(id, value, label) 创建，标识和业务值各自唯一。",
        "Create with Choice::new(id, value, label). Each id and each value must be unique.",
    ),
    (
        "T 需实现 PartialEq。当前值与某一项匹配时显示选中。",
        "T must implement PartialEq. The option that matches the value is selected.",
    ),
    (
        "选中其他可用项时接收其业务值。",
        "Receives the value of another available option when it is chosen.",
    ),
    (
        "禁用单个选项，方向键会跳过该项。",
        "Disables one option. The arrow keys skip it.",
    ),
    (
        "占满父容器，所有分段依旧等宽。",
        "Fills the parent. All segments stay the same width.",
    ),
    ("请选择", "Select"),
    (
        "当前值不在列表中时显示。",
        "Shown when the value is not in the list.",
    ),
    ("占满容器", "Fills the container"),
    (
        "固定触发器宽度，避免工具栏随文字长短移动。",
        "Fixes the width of the trigger, so a toolbar does not shift with the text.",
    ),
    ("横向", "Horizontal"),
    (
        "标签纵向排列，指示线移到右侧。",
        "Stacks the tabs and moves the indicator to the right.",
    ),
    (
        "简短说明控件的作用，超过 280 宽时换行。",
        "Briefly says what the control does. Wraps beyond 280.",
    ),
    (
        "显示在说明右侧。按键由宿主绑定。",
        "Shown to the right of the text. The host binds the keys.",
    ),
    ("提示构建函数", "Function that builds the tooltip"),
    ("按需", "As needed"),
    (
        "传给任意带 id 的 GPUI 元素的 .tooltip(...)。",
        "Pass it to .tooltip(...) of any GPUI element with an id.",
    ),
    (
        "显示标题，同时提供关闭按钮。",
        "Shows a title, with a close button.",
    ),
    (
        "在标题下方补充一行说明。",
        "Adds a line of explanation below the title.",
    ),
    (
        "面板内容，依次纵向排列。",
        "The content of the panel, stacked from the top.",
    ),
    (
        "由宿主控制显示状态，需要同时设置 on_open_change。",
        "The host controls whether it shows. Set on_open_change as well.",
    ),
    (
        "打开或关闭时接收新状态。",
        "Receives the new state when it opens or closes.",
    ),
    (
        "面板宽度，窄窗口中自动收窄。",
        "Width of the panel. It narrows in a narrow window.",
    ),
    ("MenuItem 序列", "A sequence of MenuItem"),
    (
        "每次渲染时生成，文字和勾选状态跟随宿主。",
        "Built on every render, so text and check marks follow the host.",
    ),
    (
        "一条命令，用 on_select 绑定操作。菜单先关闭，再执行操作。",
        "A command. Bind it with on_select. The menu closes first, then the command runs.",
    ),
    (
        "在右侧展开下一级，空间不足时改到左侧。",
        "Opens the next level on the right, or on the left without enough room.",
    ),
    (
        "在右侧展开其他内容，例如色板。选完后用 MenuHandle 关闭菜单。",
        "Opens other content on the right, such as swatches. Close the menu with MenuHandle after a choice.",
    ),
    (
        "没有按钮的菜单，由宿主用 MenuHandle 打开和关闭。",
        "A menu without a button. The host opens and closes it with MenuHandle.",
    ),
    ("分组", "Groups"),
    (
        "分组标题和分隔线不接收焦点。",
        "Group titles and dividers do not take the focus.",
    ),
    ("图标 / 文字", "Icon / text"),
    (
        "图标位于文字左侧，快捷键说明靠右。",
        "The icon is on the left of the text, the shortcut on the right.",
    ),
    (
        "名称后的图示，例如线型。",
        "A picture after the name, such as a line style.",
    ),
    ("普通命令", "Plain command"),
    (
        "声明为可勾选项，对号显示在行尾。未选中的选项也要传 false，各行才能对齐。",
        "Makes it checkable, with a mark at the end of the line. Pass false for the others too, so the rows line up.",
    ),
    (
        "声明为单选项，外观与 .checked 相同，辅助功能读作单选。",
        "Makes it one of several. It looks like .checked and is announced as a radio item.",
    ),
    ("状态", "State"),
    ("普通", "Normal"),
    (
        "禁用项会被方向键跳过。危险操作显示为红色。",
        "The arrow keys skip disabled items. Risky actions are red.",
    ),
    ("菜单最小宽度。", "Least width of the menu."),
    (
        "说明任务，同时作为辅助功能名称。",
        "Says what the task is, and is the accessible name.",
    ),
    (
        "由宿主持有。关闭时也要渲染，以便恢复焦点。",
        "Kept by the host. Render it while closed too, so the focus can be restored.",
    ),
    ("回调", "Callback"),
    (
        "按 Esc、点击外部或关闭按钮时触发。",
        "Called on Esc, a click outside or the close button.",
    ),
    (
        "Mini 360、Small 480、Medium 640、Large 880，高度随内容变化。",
        "Mini 360, Small 480, Medium 640, Large 880. The height follows the content.",
    ),
    (
        "在标题下方说明影响范围。",
        "Says below the title what will be affected.",
    ),
    (
        "正文内容，超出窗口高度时单独滚动。",
        "The body. It scrolls on its own when taller than the window.",
    ),
    (
        "底部按钮，按阅读顺序添加，主按钮放在最后。",
        "Buttons at the bottom in reading order, with the primary one last.",
    ),
    (
        "打开后聚焦指定控件，例如第一个输入框。",
        "Focuses a control after opening, such as the first field.",
    ),
    (
        "焦点不在按钮上时，按回车执行主操作。",
        "Enter runs the primary action when no button has the focus.",
    ),
    (
        "点击外部不再关闭，适合需要明确选择的操作。",
        "A click outside no longer closes it. For actions that need a clear choice.",
    ),
    (
        "显示值会被限制在给定范围内。",
        "The shown value is kept within the range.",
    ),
    (
        "非空闭区间，例如 1..=3。上下限相等时两个按钮都禁用。",
        "A closed range that is not empty, such as 1..=3. Both buttons are disabled when the limits are equal.",
    ),
    (
        "仅显示单位，不进行数值换算。",
        "Only shows the unit. Nothing is converted.",
    ),
    (
        "每次增加或减少 1，接收范围内的新值。",
        "Adds or subtracts 1 and passes the new value within the range.",
    ),
    (
        "每项包含 value、label、icon。标签同时用作悬停提示。",
        "Each has a value, label and icon. The label is the tooltip too.",
    ),
    (
        "T 实现 Copy 与 PartialEq，确保仅有一项匹配。",
        "T implements Copy and PartialEq. Make sure only one item matches.",
    ),
    (
        "仅在选中值发生变化时触发。",
        "Called only when the selected value changes.",
    ),
    (
        "每项由名称 name 和不透明颜色 rgb 构成。",
        "Each has a name and an opaque rgb color.",
    ),
    (
        "以 0xRRGGBB 表示，文档颜色独立于应用主题。",
        "Written as 0xRRGGBB. Document colors do not depend on the app theme.",
    ),
    (
        "接收选中的色值。重复选择不会触发。",
        "Receives the chosen color. Choosing it again does nothing.",
    ),
    (
        "带当前颜色色条的图标按钮，可作为 Popover 的触发器，把色板收进工具栏。",
        "An icon button with a bar of the current color. Use it to open the swatches in a Popover from a toolbar.",
    ),
    (
        "名称与 @quirekit/ui 对应，例如 lineSpacing 写作 LineSpacing。",
        "Names match @quirekit/ui, so lineSpacing is LineSpacing.",
    ),
    ("随字号", "From the font size"),
    (
        "设置边长。工具栏与菜单使用 16。",
        "Sets the side. Toolbars and menus use 16.",
    ),
    ("继承", "Inherited"),
    (
        "图标只有一种颜色，默认沿用所在位置的文字颜色。",
        "Icons have one color, by default that of the text around them.",
    ),
    (
        "绘制带颜色层的图标。没有颜色层的图标按普通图标显示。",
        "Draws an icon with a color layer. Icons without one look as usual.",
    ),
    (
        "按分组列出全部图标，label() 返回中文名称。",
        "Lists every icon by group. label() returns the name in the current language.",
    ),
    (
        "启动时用 .with_assets(quirekit_ui::Assets) 注册一次。",
        "Register once at startup with .with_assets(quirekit_ui::Assets).",
    ),
    (
        "按扩展名识别，不区分大小写。仅用于显示，不检查文件内容。",
        "Recognized by extension, ignoring case. For display only. The content is not checked.",
    ),
    (
        "已知类型时直接指定，不再解析文件名。",
        "Give the type directly when you know it, without reading the file name.",
    ),
    (
        "高度始终为宽度的 1.25 倍。",
        "The height is always 1.25 times the width.",
    ),
    (
        "说明正在进行的操作，供辅助功能读取。",
        "Says what is in progress, for assistive technology.",
    ),
    ("当前主题颜色。", "Colors of the current theme."),
    (
        "Small 16，Medium 20，Large 24。",
        "Small 16, Medium 20, Large 24.",
    ),
    (
        "在圆环右侧显示说明文字。",
        "Shows text to the right of the ring.",
    ),
    ("品牌蓝", "Brand blue"),
    (
        "替换转动弧线的颜色。",
        "Replaces the color of the turning arc.",
    ),
    (
        "蓝底白标，用于应用图标和启动画面。",
        "White on blue, for an app icon or a launch screen.",
    ),
    (
        "图形默认 24，蓝底图标默认 32。",
        "The mark is 24 by default, the icon on blue 32.",
    ),
    (
        "用于保存、取消等一次性操作。同一区域只突出一个主要动作。",
        "For one-time actions such as saving or canceling. Highlight one main action per area.",
    ),
    (
        "给反复使用的动作配上易辨认的图标。名称应说清动作，例如“放大”。",
        "Give repeated actions an icon that is easy to recognize. The name should say what it does, such as “Zoom in”.",
    ),
    (
        "适合加粗或下划线等可以单独开关的格式。多种格式可以同时生效。",
        "For formats that switch on and off on their own, such as bold or underline. Several can apply together.",
    ),
    (
        "适合单行内容。需要可见标签、说明或校验时，可以组合成 Field。",
        "For one line of text. Combine it into a Field when it needs a visible label, a note or an error.",
    ),
    (
        "用标签说明填写内容，用一条消息提供帮助或校验结果。内容有效后恢复原说明。",
        "The label says what to enter, and one message helps or reports a problem. The note returns when the value is valid.",
    ),
    (
        "用于多选或确认。把全选状态从可选子项推导出来，避免将禁用项计入。",
        "For several choices or a confirmation. Derive select-all from the options that can be chosen, leaving out disabled ones.",
    ),
    (
        "用于立即生效的二元设置。关闭上级设置时，可以禁用下级并保留原有偏好。",
        "For on/off settings that apply at once. When a parent setting is off, disable the ones below it and keep their values.",
    ),
    (
        "用于从若干带文字的选项中选一项。给同一组提供清晰的名称。",
        "For choosing one of several options with text. Give the group a clear name.",
    ),
    (
        "适合在少量模式间即时切换。标签很长或需要换行时，使用单选组。",
        "For switching between a few modes at once. Use a radio group for long labels or labels that wrap.",
    ),
    (
        "选项多于五个，或工具栏空间有限时使用。选项很少时，分段控件更直接。",
        "Use it for more than five options, or when a toolbar is short of room. For a few options, a segmented control is more direct.",
    ),
    (
        "用于切换同级内容，切换后留在当前页面。设置某个值时改用分段控件。",
        "For content on the same level, without leaving the page. Use a segmented control to set a value.",
    ),
    (
        "用于说明只有图标的按钮。重要信息应直接写在页面上，触控设备没有悬停。",
        "Explains buttons that only have an icon. Write important information on the page. Touch devices have no hover.",
    ),
    (
        "适合两到五项相关设置。内容较多或需要确认时，改用对话框。",
        "For two to five related settings. Use a dialog when there are more, or when they need confirming.",
    ),
    (
        "适合收纳不常用的命令。反复使用的格式按钮应直接放在工具栏上。",
        "For commands that are used less often. Put formats that are used all the time on the toolbar.",
    ),
    (
        "用于重命名、删除确认等需要先完成的任务。普通提示不要打断用户。",
        "For tasks that must be finished first, such as renaming or confirming a deletion. Do not interrupt people with ordinary messages.",
    ),
    (
        "适合小范围的整数微调，例如字号或份数。上下限由宿主决定。",
        "For small changes to a whole number, such as a font size or copies. The host sets the limits.",
    ),
    (
        "适合一组含义明确的互斥图标。为每个图标保留可读的操作名称。",
        "For a set of exclusive icons with clear meanings. Give every icon a readable name.",
    ),
    (
        "适合从命名颜色中选择一个值。色板应包含当前颜色，并避免重复色值。",
        "For choosing one of several named colors. Include the current color and avoid duplicates.",
    ),
    (
        "同一个图标只表示一种含义。单独使用图标时，用图标按钮提供名称。",
        "Let each icon mean one thing. Use an icon button to name an icon that stands alone.",
    ),
    (
        "放在文件名旁边帮助辨认。颜色不能代替文件名。",
        "Helps to recognize a file next to its name. Color does not replace the name.",
    ),
    (
        "用于较短的等待。能够得知进度时，应直接显示百分比或步骤。",
        "For short waits. Show a percentage or steps when the progress is known.",
    ),
    (
        "用于标题栏、启动画面和关于页面。周围留出不少于图形四分之一的空白。",
        "For title bars, launch screens and about pages. Leave at least a quarter of its size free around it.",
    ),
    (
        "文本区显示 I 形指针，可拖动选字。清空按钮显示手形，禁用框显示禁止符号。只读框仍可选字。",
        "The pointer is an I-beam over the text, which can be selected by dragging. It is a hand over the clear button and a no sign over a disabled field. Read-only text can still be selected.",
    ),
    (
        "加减按钮显示手形，达到边界的一侧显示禁止符号。中间的数值仅供阅读。",
        "The pointer is a hand over plus and minus, and a no sign at a limit. The number between them is only to read.",
    ),
    (
        "标签和图形共用一个点击区域。可操作时显示手形，禁用时显示禁止符号。",
        "The label and the graphic share one click area. The pointer is a hand when available and a no sign when disabled.",
    ),
    (
        "移动到可用项显示手形，移到禁用项显示禁止符号。再次点击当前项会保留选择。",
        "The pointer is a hand over available options and a no sign over disabled ones. Clicking the current option keeps it.",
    ),
    (
        "悬停显示手形和选项名称。再次点击当前项不会取消选择。",
        "Hover shows a hand and the name of the option. Clicking the current option does not clear it.",
    ),
    (
        "点击展开，再次点击收起。选项显示手形，禁用项显示禁止符号。点击外部关闭列表。",
        "Click to open, click again to close. The pointer is a hand over options and a no sign over disabled ones. Click outside to close the list.",
    ),
    (
        "未选中的标签悬停时显示浅底色。禁用的标签显示禁止符号。",
        "Tabs that are not selected get a light background on hover. Disabled tabs show a no sign.",
    ),
    (
        "停留约半秒后在指针旁出现，移开立即消失。提示本身不接收点击。",
        "Appears beside the pointer after about half a second and goes away as soon as it leaves. The tip itself takes no clicks.",
    ),
    (
        "按下按钮展开面板，再次按下收起。点击外部关闭，面板内的下拉列表不受影响。",
        "Press the button to open the panel, and again to close it. A click outside closes it, but lists inside the panel are not affected.",
    ),
    (
        "点击展开。指针移到带箭头的选项上会打开子菜单，点击命令后整个菜单关闭。",
        "Click to open. Pointing at an item with an arrow opens its submenu, and a command closes the whole menu.",
    ),
    (
        "背景变暗，页面暂不响应。点击外部或右上角按钮关闭，需要确认的操作除外。",
        "The background darkens and the page stops responding. Click outside or on the button at the top right to close, except when a choice is required.",
    ),
    (
        "图形本身不响应点击，指针保持不变。需要操作时放进按钮。",
        "The graphic takes no clicks and does not change the pointer. Put it in a button when it needs an action.",
    ),
    (
        "不响应点击。等待期间应禁用会重复触发的按钮。",
        "Takes no clicks. Disable buttons that would start the same action again while waiting.",
    ),
    (
        "悬停显示手形。禁用或加载时指针变为禁止符号，点击不会重复触发操作。",
        "Hover shows a hand. When disabled or loading, the pointer is a no sign and clicks do nothing.",
    ),
    (
        "聚焦输入框或移到下一项。",
        "Focuses the field or moves to the next control.",
    ),
    (
        "按字符扩展选区。",
        "Extends the selection by one character.",
    ),
    (
        "全选、复制。只读模式也可以使用。",
        "Selects all, copies. Works in read-only fields too.",
    ),
    (
        "整组只有一个停靠点，从当前选项进入。",
        "The group is a single stop, entered at the current option.",
    ),
    (
        "移动选择并跳过禁用项。",
        "Moves the choice and skips disabled options.",
    ),
    ("回到上一项控件。", "Returns to the previous control."),
    (
        "展开列表，或确认高亮的选项。",
        "Opens the list, or confirms the highlighted option.",
    ),
    (
        "展开列表，移动高亮并跳过禁用项。",
        "Opens the list, moves the highlight and skips disabled options.",
    ),
    (
        "移到第一项或最后一项。",
        "Moves to the first or last option.",
    ),
    (
        "收起列表，保留原来的选择。",
        "Closes the list and keeps the current choice.",
    ),
    (
        "整组只有一个停靠点，从当前标签进入。",
        "The group is a single stop, entered at the current tab.",
    ),
    (
        "移动焦点。纵向排列时使用上下键。",
        "Moves the focus. Use the up and down keys for vertical tabs.",
    ),
    (
        "移到第一个或最后一个标签。",
        "Moves to the first or last tab.",
    ),
    ("打开聚焦的标签。", "Opens the focused tab."),
    (
        "聚焦按钮。屏幕阅读器读取按钮的名称。",
        "Focuses the button. A screen reader reads its name.",
    ),
    ("对应快捷键", "The shortcut shown"),
    (
        "由宿主绑定，提示只负责显示。",
        "Bound by the host. The tip only shows it.",
    ),
    (
        "打开面板，焦点移入其中。",
        "Opens the panel and moves the focus into it.",
    ),
    (
        "在面板内的控件间移动。",
        "Moves between the controls of the panel.",
    ),
    (
        "关闭面板，焦点回到按钮。",
        "Closes the panel and returns the focus to the button.",
    ),
    (
        "打开菜单，或执行高亮的命令。",
        "Opens the menu, or runs the highlighted command.",
    ),
    (
        "移动高亮，跳过禁用项并首尾循环。",
        "Moves the highlight, skips disabled items and wraps around.",
    ),
    (
        "进入子菜单，或返回上一级。",
        "Enters a submenu, or returns to the level above.",
    ),
    (
        "关闭菜单，焦点回到按钮。",
        "Closes the menu and returns the focus to the button.",
    ),
    (
        "焦点只在对话框内循环。",
        "The focus stays within the dialog.",
    ),
    (
        "激活聚焦的按钮，或执行主操作。",
        "Activates the focused button, or runs the primary action.",
    ),
    (
        "关闭对话框，焦点回到打开前的位置。",
        "Closes the dialog and returns the focus to where it was.",
    ),
    ("聚焦下一个可用选项。", "Focuses the next available option."),
    (
        "切换当前值。半选的复选框会请求全选。",
        "Changes the value. A partial checkbox asks for checked.",
    ),
    (
        "不接收焦点，直接跳到下一项控件。",
        "Takes no focus. Moves straight to the next control.",
    ),
    (
        "移到下一个可用控件，跳过禁用的开关。",
        "Moves to the next available control and skips disabled switches.",
    ),
    (
        "打开或关闭当前开关。",
        "Turns the current switch on or off.",
    ),
    (
        "按顺序访问可用按钮。",
        "Visits the available buttons in order.",
    ),
    (
        "返回上一个可用按钮。",
        "Returns to the previous available button.",
    ),
    ("激活当前按钮。", "Activates the current button."),
    (
        "桌面单行控件高 28，触控布局高 44。标签和说明另占空间。",
        "A single-line control is 28 high on the desktop and 44 for touch. Labels and notes take extra room.",
    ),
    (
        "桌面轨道 28 × 16，触控轨道 32 × 18。触控行高至少 44。",
        "The track is 28 × 16 on the desktop and 32 × 18 for touch. A touch row is at least 44 high.",
    ),
    (
        "方框默认 16，可选 12、14、18、20。标记占满方框内部，勾选时用 120 毫秒淡入并放大。触控时整行至少高 44。",
        "The box is 16 by default, or 12, 14, 18 or 20. The mark fills the inside, and fades in and grows in 120 ms. A touch row is at least 44 high.",
    ),
    (
        "触发器与选项高 28，触控时高 44。列表最高 248，超出后滚动。",
        "The trigger and options are 28 high, or 44 for touch. The list is at most 248 high and scrolls beyond that.",
    ),
    (
        "标签高 28，触控时高 44。指示线宽 2，切换时滑到新标签下方。",
        "Tabs are 28 high, or 44 for touch. The indicator is 2 thick and slides to the new tab.",
    ),
    (
        "字号 12，圆角 5，最宽 280。颜色与当前主题相反。",
        "Text 12, radius 5, at most 280 wide. The colors are the reverse of the theme.",
    ),
    (
        "默认宽 280，内边距 16，圆角 8，与按钮间隔 4。窗口边缘至少留 8。",
        "280 wide by default, padding 16, radius 8, 4 from the button. At least 8 from the edge of the window.",
    ),
    (
        "每行高 28，触控时高 44。最小宽 176，圆角 8，图标 16。",
        "Rows are 28 high, or 44 for touch. At least 176 wide, radius 8, icons 16.",
    ),
    (
        "宽 360、480、640 或 880，圆角 12。四周至少留 16，内容过长时正文滚动。",
        "360, 480, 640 or 880 wide, radius 12. At least 16 is left on each side, and long content scrolls.",
    ),
    (
        "外圈直径 16，圆点直径 10，中间留白 2。触控时每项至少高 44。",
        "The ring is 16 across and the dot 10, with 2 between them. A touch option is at least 44 high.",
    ),
    (
        "默认按最长标签等宽排列。桌面高 24，触控可见高 36，点击范围高 44。",
        "All segments take the width of the longest label by default. 24 high on the desktop. For touch, 36 is visible and 44 can be clicked.",
    ),
    (
        "图标按钮默认 28 × 28。触控时用 .size(px(44.)) 扩大点击范围。",
        "Icon buttons are 28 × 28 by default. Use .size(px(44.)) to enlarge the click area for touch.",
    ),
    (
        "绘制网格 24，线宽 2。常用边长 12、16、20、24，线宽随尺寸缩放。",
        "Drawn on a grid of 24 with lines of 2. Common sides are 12, 16, 20 and 24, and the lines scale along.",
    ),
    (
        "默认 32 × 40，列表中使用 20 × 25，比例固定。",
        "32 × 40 by default and 20 × 25 in lists, always in proportion.",
    ),
    (
        "直径 16、20、24，每 0.9 秒匀速转一圈。",
        "16, 20 or 24 across, turning once every 0.9 seconds.",
    ),
    (
        "最小 16。蓝底图标的圆角约为边长的六分之一。",
        "At least 16. The corners of the icon on blue are about a sixth of its side.",
    ),
    (
        "每个工具按钮的点击范围在桌面为 28 × 28，触控布局为 44 × 44。",
        "Each tool button can be clicked within 28 × 28 on the desktop and 44 × 44 for touch.",
    ),
    (
        "// 工具按钮和菜单项直接接收名称。",
        "// Tool buttons and menu items take the name directly.",
    ),
];
