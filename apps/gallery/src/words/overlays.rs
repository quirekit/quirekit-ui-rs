//! The overlays pages.
use super::Words;

pub(super) const WORDS: Words = &[
    ("抽屉", "Drawer"),
    (
        "从窗口边缘滑出的面板，放较多的设置或详情。",
        "A panel that slides in from the edge of the window, for more settings or details.",
    ),
    ("右键菜单", "Context menu"),
    (
        "在指针位置打开与当前对象有关的命令。",
        "Opens commands about the current object at the pointer.",
    ),
    ("气泡确认", "Confirm"),
    (
        "在按钮旁询问一次，再执行操作。",
        "Asks once beside the button, then runs the action.",
    ),
    ("悬停卡片", "Hover card"),
    (
        "指针停留时显示详细资料。",
        "Shows details while the pointer rests on something.",
    ),
    ("命令面板", "Command palette"),
    (
        "输入名称，快速找到命令或文档。",
        "Type a name to find a command or document quickly.",
    ),
    ("组合按钮", "Split button"),
    (
        "常用操作直接点击，其余操作收进菜单。",
        "Click for the usual action. The others are in a menu.",
    ),
    ("工具栏分裂按钮", "Split tool button"),
    (
        "左侧直接应用图标上的值，右侧箭头打开其他值。",
        "The left side applies the value on the icon. The arrow on the right opens other values.",
    ),
    ("表格尺寸选择", "Grid picker"),
    (
        "划过格子选择新表格的行数和列数。",
        "Move over the cells to choose the rows and columns of a new table.",
    ),
    ("浮动面板", "Floating panel"),
    (
        "停在内容上方，可以拖开，例如查找替换。",
        "Stays above the content and can be dragged away, such as find and replace.",
    ),
    ("图片预览", "Image preview"),
    (
        "放大查看图片，支持缩放、旋转和切换。",
        "Shows pictures larger, with zooming, rotating and switching.",
    ),
    ("符号选择", "Symbol picker"),
    (
        "分组列出符号，点击即插入。",
        "Lists symbols in groups. Click one to insert it.",
    ),
    ("图示选择", "Preset gallery"),
    (
        "每个选项配一幅小图，从中选一种。",
        "Every option has a small picture. Choose one of them.",
    ),
    (
        "用于查看详情或填写较长的表单，同时保留页面的位置。简单问题使用对话框。",
        "For details or longer forms while keeping the place on the page. Use a dialog for simple questions.",
    ),
    (
        "背景变暗，页面暂不响应。点击外部或右上角按钮关闭。",
        "The background darkens and the page stops responding. Click outside or on the button at the top right to close.",
    ),
    ("焦点只在抽屉内循环。", "The focus stays within the drawer."),
    (
        "关闭抽屉，焦点回到打开前的位置。",
        "Closes the drawer and returns the focus to where it was.",
    ),
    (
        "左右抽屉宽度与对话框尺寸相同，页面一侧至少留 40。上下抽屉最高为窗口的八成。",
        "Left and right drawers are as wide as dialogs, leaving at least 40 of the page. Top and bottom ones take at most 80% of the window.",
    ),
    ("显示在顶部的标题。", "Title shown at the top."),
    (
        "是否显示，由宿主保存。",
        "Whether it shows, kept by the host.",
    ),
    ("请求关闭时调用。", "Called when it asks to close."),
    (
        "Start 左侧，End 右侧，Top 顶部，Bottom 底部。",
        "Start is the left, End the right, Top the top and Bottom the bottom.",
    ),
    ("左右抽屉的宽度。", "Width of a left or right drawer."),
    ("添加到底部的按钮。", "Buttons added at the bottom."),
    ("创建时间", "Created"),
    ("2026 年 3 月 12 日", "March 12, 2026"),
    ("字数", "Words"),
    (
        "抽屉从右侧滑出，页面保持原来的位置。",
        "The drawer slides in from the right, and the page keeps its place.",
    ),
    ("查看信息", "View details"),
    ("其他方向", "Other directions"),
    (
        "左侧适合导航，底部适合触控设备。",
        "The left suits navigation, the bottom suits touch devices.",
    ),
    ("左侧", "Left"),
    ("顶部", "Top"),
    ("底部", "Bottom"),
    (
        "为熟悉的用户提供快捷方式。每个命令还应能从其他位置找到。",
        "A shortcut for people who know it. Every command should be available somewhere else too.",
    ),
    (
        "在区域内点击右键，菜单出现在指针旁。点击外部关闭。",
        "Right-click within the area and the menu appears beside the pointer. Click outside to close it.",
    ),
    ("执行高亮的命令。", "Runs the highlighted command."),
    ("关闭菜单。", "Closes the menu."),
    (
        "与菜单相同，最小宽 176，行高 28。",
        "The same as a menu: at least 176 wide, with rows 28 high.",
    ),
    (
        "与菜单使用相同的项目，可以包含子菜单。",
        "The same items as a menu, including submenus.",
    ),
    (
        "响应右键的内容。",
        "The content that responds to a right click.",
    ),
    ("文件操作", "File actions"),
    (
        "在下方区域点击右键。移到“移动到”上会打开子菜单。",
        "Right-click in the area below. Pointing at “Move to” opens its submenu.",
    ),
    ("打开", "Open"),
    ("已打开", "Opened"),
    ("复制", "Copy"),
    ("已复制", "Copied"),
    ("移动到", "Move to"),
    ("已移到废纸篓", "Moved to the trash"),
    ("在这里点击右键", "Right-click here"),
    (
        "用于影响较小的操作。无法恢复或影响其他人时使用对话框。",
        "For actions with a small effect. Use a dialog when they cannot be undone or affect others.",
    ),
    (
        "点击按钮打开气泡。点击外部相当于取消。",
        "Click the button to open it. A click outside is the same as Cancel.",
    ),
    (
        "打开气泡，或激活聚焦的按钮。",
        "Opens it, or activates the focused button.",
    ),
    (
        "取消，焦点回到按钮。",
        "Cancels and returns the focus to the button.",
    ),
    (
        "宽 248，内边距 14，圆角 8。",
        "248 wide, padding 14, radius 8.",
    ),
    ("打开气泡的按钮。", "The button that opens it."),
    ("要确认的问题。", "The question to confirm."),
    (
        "确认后执行，气泡会先关闭。",
        "Runs after confirming. It closes first.",
    ),
    ("说明后果。", "Says what will happen."),
    ("确定", "OK"),
    (
        "确认按钮的文字，写明动作。",
        "Text of the confirm button. Name the action.",
    ),
    ("与按钮对齐的一角。", "The corner aligned with the button."),
    ("移除附件", "Remove an attachment"),
    (
        "确认按钮写明动作。移除后按钮禁用，重置后恢复。",
        "The confirm button names the action. The button is disabled after removing, until you reset.",
    ),
    ("已移除", "Removed"),
    ("移除这个附件？", "Remove this attachment?"),
    ("文件仍保留在本机。", "The file stays on this computer."),
    ("移除", "Remove"),
    (
        "用于成员资料和链接预览。触控设备没有悬停，内容应能从其他位置查看。",
        "For details about people and link previews. Touch devices have no hover, so the content should be available elsewhere.",
    ),
    (
        "停留约三分之一秒后显示。可以把指针移到卡片上继续查看。",
        "Appears after about a third of a second. The pointer can move onto the card.",
    ),
    (
        "默认宽 260，内边距 14，圆角 8。",
        "260 wide by default, padding 14, radius 8.",
    ),
    ("悬停的对象。", "What the pointer rests on."),
    (
        "显示时才创建的内容。",
        "Content that is created only when it shows.",
    ),
    ("卡片宽度。", "Width of the card."),
    ("与对象对齐的一角。", "The corner aligned with the object."),
    ("成员资料", "About a person"),
    ("把指针停在头像上。", "Rest the pointer on the avatar."),
    (
        "设计组，负责旅行专题。今天编辑了 3 篇文档。",
        "Design team, in charge of travel features. Edited 3 documents today.",
    ),
    (
        "由对话框和搜索列表组成。命令较多时，让熟练用户不用离开键盘。",
        "A dialog with a list to search. With many commands, it keeps experienced people on the keyboard.",
    ),
    (
        "点击命令立即执行。点击外部关闭。",
        "Click a command to run it at once. Click outside to close.",
    ),
    ("关闭命令面板。", "Closes the palette."),
    (
        "列表默认最高 240。对话框使用 Small 或 Medium。",
        "The list is at most 240 high by default. Use a Small or Medium dialog.",
    ),
    (
        "搜索文字，打开前由宿主清空。",
        "The text to search for, cleared by the host before opening.",
    ),
    (
        "命令名称、说明和图标。",
        "Name, description and icon of each command.",
    ),
    (
        "当前选中的值，没有时传入空列表。",
        "The selected values. Pass an empty list for none.",
    ),
    (
        "执行命令，并由宿主关闭面板。",
        "Runs the command. The host closes the palette.",
    ),
    ("没有匹配的结果", "No matching results"),
    ("没有结果时显示的文字。", "Shown when there are no results."),
    ("结果列表的最大高度。", "Greatest height of the results."),
    ("从空白页开始", "Start from a blank page"),
    ("导出为 PDF", "Export as PDF"),
    ("保留当前版式", "Keeps the current layout"),
    ("邀请成员", "Invite people"),
    ("通过链接分享", "Share with a link"),
    ("切换深色外观", "Switch to dark"),
    ("跟随系统或手动设置", "Follow the system or set it yourself"),
    ("查看快捷键", "View shortcuts"),
    ("所有可用的按键", "All available keys"),
    ("搜索命令", "Search commands"),
    ("已执行：{}", "Ran: {}"),
    ("查找命令", "Finding a command"),
    (
        "打开后直接输入，例如“pdf”。用方向键选择，按回车执行。",
        "Type right after opening, such as “pdf”. Choose with the arrow keys and press Enter to run.",
    ),
    ("打开命令面板", "Open the command palette"),
    (
        "用于有一个默认方式和几个备选方式的操作，例如导出。",
        "For actions with a default and a few alternatives, such as exporting.",
    ),
    (
        "左侧立即执行，右侧箭头打开菜单。",
        "The left side runs at once. The arrow on the right opens the menu.",
    ),
    ("依次聚焦两个部分。", "Focuses the two parts in turn."),
    (
        "执行默认操作，或打开菜单。",
        "Runs the default action, or opens the menu.",
    ),
    (
        "与普通按钮同高，两部分连成一体。箭头一侧宽 20，随尺寸加宽。",
        "As high as an ordinary button, with both parts joined. The arrow is 20 wide and grows with the size.",
    ),
    ("默认操作的名称。", "Name of the default action."),
    ("两部分使用相同的样式。", "Both parts use the same look."),
    ("执行默认操作。", "Runs the default action."),
    ("备选操作。", "The alternatives."),
    ("由 kind 决定", "From kind"),
    (
        "实底、浮起、描边、浅底或透明。",
        "Solid, raised, outlined, soft or ghost.",
    ),
    ("含义对应的颜色。", "Color that goes with the meaning."),
    ("两部分都不能使用。", "Neither part can be used."),
    ("导出 PDF", "Export PDF"),
    ("导出 DOCX", "Export DOCX"),
    ("导出图片", "Export pictures"),
    ("导出 Markdown", "Export Markdown"),
    (
        "最常用的格式放在左侧，其他格式在菜单中。",
        "The most common format is on the left, the others are in the menu.",
    ),
    (
        "用于会反复应用同一个值的工具，例如字体颜色和边框。只打开菜单的工具用 `menu_button`，图标和箭头作为一组居中。",
        "For tools that apply the same value again and again, such as font color and borders. For a tool that only opens a menu use `menu_button`, with its icon and arrow centered together.",
    ),
    (
        "左侧应用当前值，右侧打开面板或菜单。两侧各有悬停和按下状态。",
        "The left side applies the current value, and the right side opens a panel or menu. Each has its own hover and pressed state.",
    ),
    (
        "应用当前值，或打开面板。",
        "Applies the current value, or opens the panel.",
    ),
    (
        "关闭面板，焦点回到箭头。",
        "Closes the panel and returns the focus to the arrow.",
    ),
    (
        "左侧与图标按钮同大，默认 28，右侧宽 16。`menu_button` 与它同宽。",
        "The left side is as large as an icon button, 28 by default, and the right side is 16 wide. A `menu_button` has the same width.",
    ),
    (
        "左侧的名称，也是它的提示。",
        "Name of the left side, also its tooltip.",
    ),
    (
        "右侧的名称，例如“选择字体颜色”。",
        "Name of the right side, such as “Choose a font color”.",
    ),
    (
        "普通图标，或用 ToolIcon::Accent 显示将要应用的颜色。",
        "A plain icon, or ToolIcon::Accent to show the color that will be applied.",
    ),
    (
        "接收右侧按钮，把它作为触发器传给 ui.menu 或 ui.popover。",
        "Receives the right button, to pass it to ui.menu or ui.popover as the trigger.",
    ),
    ("点击左侧时调用。", "Called when the left side is clicked."),
    (
        "选中底色覆盖整个按钮。",
        "The selected background covers the whole button.",
    ),
    ("同时停用两侧。", "Disables both sides."),
    ("只停用其中一侧。", "Disables only one side."),
    ("红色", "Red"),
    ("橙色", "Orange"),
    ("绿色", "Green"),
    ("蓝色", "Blue"),
    ("字体颜色", "Font color"),
    ("选择字体颜色", "Choose a font color"),
    ("选择下划线样式", "Choose an underline style"),
    (
        "先在右侧选一个颜色，之后点左侧就能重复应用。",
        "Choose a color on the right first. After that, the left side applies it again.",
    ),
    (
        "依次为普通、选中、停用左侧、停用右侧、全部停用，以及只打开菜单的按钮。",
        "In order: normal, selected, left disabled, right disabled, all disabled, and a button that only opens a menu.",
    ),
    ("段落对齐", "Paragraph alignment"),
    (
        "用于插入表格。需要更大的表格时，用 `.custom(limit)` 加上行数和列数输入框。",
        "For inserting tables. For larger ones, `.custom(limit)` adds fields for the rows and columns.",
    ),
    (
        "划过格子时显示行数和列数，点击确认。",
        "Shows the rows and columns as you move over the cells. Click to confirm.",
    ),
    ("增减行数和列数。", "Adds or removes rows and columns."),
    (
        "到第一列或最后一列，加 Ctrl 或 Command 时到最小或最大尺寸。",
        "Goes to the first or last column, or to the smallest or largest size with Ctrl or Command.",
    ),
    ("确认当前尺寸。", "Confirms the current size."),
    ("格子 20，触控 28。", "Cells are 20, or 28 for touch."),
    (
        "可选的最大行数和列数。",
        "The most rows and columns to choose from.",
    ),
    (
        "接收选择的行数和列数。",
        "Receives the chosen rows and columns.",
    ),
    (
        "提供自定义行列输入框，值为行数和列数的上限。",
        "Offers fields for another size. The value is the most rows and columns.",
    ),
    ("插入表格", "Insert table"),
    (
        "打开面板，划过格子后点击。",
        "Open the panel, move over the cells and click.",
    ),
    ("表格尺寸", "Table size"),
    (
        "已插入 {} 行 {} 列的表格",
        "Inserted a table of {} rows and {} columns",
    ),
];
