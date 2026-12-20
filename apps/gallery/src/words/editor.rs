//! The editor pages.
use super::Words;

pub(super) const WORDS: Words = &[
    ("工具栏", "Toolbar"),
    (
        "一组编辑工具，可以滚动、换行或收进“更多”。",
        "A set of editing tools that can scroll, wrap or move into “More”.",
    ),
    ("设置面板", "Inspector"),
    (
        "文档一侧的设置，顶部统一说明状态。",
        "Settings beside a document, with one message at the top about their state.",
    ),
    ("编辑栏", "Edit bar"),
    (
        "键盘上方的一行入口，面板占用键盘的位置。",
        "A row of entries above the keyboard. Its panels take the place of the keyboard.",
    ),
    ("预设选择器", "Preset picker"),
    (
        "在单独的面板里比较几种样式，确认后生效。",
        "Compares several styles in a panel of their own, applied once confirmed.",
    ),
    ("块手柄", "Block handle"),
    (
        "标明段落类型，用来拖动和打开菜单。",
        "Marks the type of a paragraph, for dragging it and opening its menu.",
    ),
    ("选区手柄", "Selection handles"),
    (
        "用手指调整光标和选区两端。",
        "Adjust the cursor and both ends of a selection with a finger.",
    ),
    ("长按选择", "Selection gesture"),
    (
        "长按正文开始选择，拖动扩大。",
        "Press and hold the text to start selecting, and drag to extend.",
    ),
    ("空白页", "Blank page"),
    ("分页符", "Page break"),
    ("书签", "Bookmark"),
    ("图表", "Chart"),
    ("文字", "Text"),
    ("对齐", "Align"),
    ("还没有插入内容", "Nothing inserted yet"),
    ("已插入：{}", "Inserted: {}"),
    ("、", ", "),
    ("平江路的清晨 Suzhou", "Morning on Pingjiang Road, Suzhou"),
    (
        "用于编辑器的工具。常驻的放在顶部，跟随对象出现的用 `ui.beside` 浮在对象旁。",
        "For the tools of an editor. Put permanent ones at the top, and float those of an object beside it with `ui.beside`.",
    ),
    (
        "放不下时点两端的按钮滚动，也可以换行或收进“更多”。",
        "When the tools do not fit, scroll with the buttons at both ends, or let them wrap or move into “More”.",
    ),
    (
        "整行只停留一次，再按离开。",
        "The whole row is a single stop. Press again to leave.",
    ),
    (
        "在工具间移动，到头后回到另一端。竖排时用上下键。",
        "Moves between the tools and wraps around at the ends. Use the up and down keys for a vertical bar.",
    ),
    (
        "跳到第一个或最后一个工具。",
        "Jumps to the first or last tool.",
    ),
    (
        "各部分间距 6，组内和行间 4，分隔线 1 × 20。有底色时四周留 6，圆角 8。",
        "Sections are 6 apart, 4 within a group and between rows, with dividers of 1 × 20. With a background, 6 is left around and the radius is 8.",
    ),
    (
        "与其中工具相同的尺寸和颜色。",
        "The same size and colors as the tools inside.",
    ),
    (
        "加入一组有名称的工具。",
        "Adds a group of tools with a name.",
    ),
    (
        "在下一组前画线；位于行首时省略。",
        "Draws a line before the next group, left out at the start of a row.",
    ),
    ("一行", "One row"),
    ("另起一行。", "Starts another row."),
    (
        "Outlined 有边线，Elevated 浮在内容上方。",
        "Outlined has a border, Elevated floats above the content.",
    ),
    ("滚动", "Scrolls"),
    (
        "放不下时换行，或收进“更多”。",
        "Wraps when the tools do not fit, or moves them into “More”.",
    ),
    ("横排", "Horizontal bar"),
    ("从上到下排列。", "Arranges the tools from top to bottom."),
    ("靠左", "On the left"),
    ("在较宽的位置里居中。", "Centers the bar in a wider place."),
    (
        "用方向键在工具间移动。",
        "Move between the tools with the arrow keys.",
    ),
    ("浮在内容上方", "Floating above the content"),
    (
        "用阴影和内容分开。",
        "A shadow separates it from the content.",
    ),
    (
        "两端的按钮每次滚动约一屏。",
        "The buttons at both ends scroll by about one screen.",
    ),
    ("收进更多", "Moving into More"),
    (
        "放不下的整组移到末尾的按钮里。",
        "Whole groups that do not fit move into the button at the end.",
    ),
    ("竖排", "Vertical bar"),
    ("用上下键移动。", "Move with the up and down keys."),
    ("图形", "Shape"),
    ("单线", "Single line"),
    ("双线", "Double line"),
    (
        "用于所选对象的设置。改动立即生效；正在更新、失败或不能修改时，在顶部说明一次。",
        "For the settings of the selected object. Changes apply at once. The top says once when an update is running, has failed, or is not allowed.",
    ),
    (
        "标题和按钮固定，中间的设置可以滚动。",
        "The title and the buttons stay, and the settings between them scroll.",
    ),
    (
        "跳过标题，依次访问其中的控件。",
        "Skips the titles and visits the controls in order.",
    ),
    (
        "宽 288，四周留 16；控件为 Sm 或更小时留 12。组内间距 12，组间有一条线。",
        "288 wide with 16 around, or 12 when the controls are Sm or smaller. 12 within a group, and a line between groups.",
    ),
    (
        "面板标题，也供辅助功能读取。",
        "Title of the panel, also read by assistive technology.",
    ),
    ("标题下的说明。", "Description below the title."),
    ("标题右侧的按钮。", "Buttons to the right of the title."),
    (
        "用标签页等内容代替标题。",
        "Replaces the title with other content, such as tabs.",
    ),
    (
        "说明上次改动没有生效，优先于其他状态。",
        "Says that the last change did not apply. Comes before any other state.",
    ),
    ("说明正在进行的事。", "Says what is in progress."),
    ("说明为什么不能修改。", "Says why nothing can be changed."),
    (
        "说明所选的几个对象不一致。",
        "Says that the selected objects differ.",
    ),
    ("固定在底部的按钮。", "Buttons fixed at the bottom."),
    ("面板宽度。", "Width of the panel."),
    ("在右侧", "On the right"),
    (
        "位于文档左侧，边线画在右边。",
        "Goes to the left of the document, with its border on the right.",
    ),
    ("单独的面板", "A panel of its own"),
    (
        "作为其他面板的一部分，不画底色、边线和标题。",
        "Becomes part of another panel, without a background, border or title.",
    ),
    (
        "分组标题旁的当前值。",
        "Current value beside the title of a group.",
    ),
    (
        "分组标题下的说明。",
        "Description below the title of a group.",
    ),
    (
        "分组标题右侧的按钮。",
        "Buttons to the right of the title of a group.",
    ),
    ("有分隔线", "With a divider"),
    (
        "第一组不画上方的线。",
        "Leaves out the line above the first group.",
    ),
    ("文字设置", "Text settings"),
    ("应用于所选文字", "Applies to the selected text"),
    ("磅", "pt"),
    ("恢复默认", "Restore defaults"),
    ("正在更新…", "Updating…"),
    (
        "文档为只读，不能修改。",
        "The document is read-only and cannot be changed.",
    ),
    (
        "未应用，请检查编辑权限。",
        "Not applied. Check your permission to edit.",
    ),
    ("正常", "Normal"),
    ("不一致", "Mixed"),
    ("更新中", "Updating"),
    (
        "切换状态，查看顶部的说明。",
        "Change the state to see the message at the top.",
    ),
    (
        "用于手机和平板。放最常用的入口，其余放进“更多”。键盘由宿主打开和收起。",
        "For phones and tablets. Show the entries used most and put the rest into “More”. The host shows and hides the keyboard.",
    ),
    (
        "点入口打开面板并收起键盘，再点一次回到键盘。点另一个入口直接换面板。",
        "Tap an entry to open its panel and hide the keyboard, and again to return to it. Another entry changes the panel directly.",
    ),
    ("在入口间移动。", "Moves between the entries."),
    ("激活入口。", "Activates an entry."),
    (
        "栏高 48，按钮 36，可以点的范围 44。面板固定四行，每行 40；窗口高度不足 560 时三行。",
        "The bar is 48 high with buttons of 36 that can be tapped within 44. Panels have four rows of 40, or three in windows less than 560 high.",
    ),
    (
        "入口：用 .panel 打开面板，或用 .on_select 执行命令。",
        "Entries: open a panel with .panel, or run a command with .on_select.",
    ),
    (
        "请求打开哪个面板，以及显示或收起键盘。",
        "Asks to open a panel, or to show or hide the keyboard.",
    ),
    ("面板打开的入口。", "The entry whose panel is open."),
    (
        "键盘是否显示。弹出时关闭面板。",
        "Whether the keyboard shows. The panel closes when it appears.",
    ),
    (
        "加到“更多”面板里的命令。",
        "Commands added to the “More” panel.",
    ),
    ("在栏上", "On the bar"),
    (
        "把入口放进“更多”面板。",
        "Puts an entry into the “More” panel.",
    ),
    ("查找", "Find"),
    ("键盘与面板", "Keyboard and panels"),
    (
        "面板打开时占用键盘的位置，栏不会上下跳动。",
        "An open panel takes the place of the keyboard, so the bar does not jump.",
    ),
    ("键盘已显示", "Keyboard shown"),
    ("键盘已收起", "Keyboard hidden"),
    (
        "用于需要比较的整套样式，如封面和表格样式。面板里直接选用 PresetGallery。",
        "For whole styles that need comparing, such as covers and table styles. Use PresetGallery directly inside a panel.",
    ),
    (
        "点开后选一种，再点“完成”。点击外部或“取消”不改变原来的样式。",
        "Open it, choose a style and click “Done”. A click outside or “Cancel” keeps the earlier style.",
    ),
    (
        "打开面板，或激活按钮。",
        "Opens the panel, or activates a button.",
    ),
    ("方向键", "Arrow keys"),
    ("在预设间选择。", "Moves between the presets."),
    (
        "关闭面板，保留原来的样式。",
        "Closes the panel and keeps the earlier style.",
    ),
    (
        "桌面面板最宽 640，每行最多四项，每项不窄于 144。手指操作时从底部滑出。",
        "At most 640 wide on the desktop, with up to four in a row, each at least 144 wide. With touch it slides up from the bottom.",
    ),
    (
        "面板标题；没有选中项时也是按钮的文字。",
        "Title of the panel, and the text of the button when nothing is selected.",
    ),
    (
        "每个选项和代表它的图示。",
        "Each option and the picture that stands for it.",
    ),
    ("正在使用的值。", "The value in use."),
    ("接收确认的值。", "Receives the confirmed value."),
    ("需要确认", "Needs confirming"),
    ("点一下就生效。", "One click applies it."),
    (
        "正在应用：面板保持打开，完成后关闭。",
        "Being applied: the panel stays open and closes when it is done.",
    ),
    (
        "没有生效的原因，按钮变为“重试”。",
        "Why it did not apply. The button becomes “Retry”.",
    ),
    ("每行最多的项数。", "The most presets in a row."),
    ("简洁", "Simple"),
    ("标题靠左", "Title on the left"),
    ("标题居中", "Title centered"),
    ("行距较大", "Wider line spacing"),
    ("居中且宽松", "Centered and loose"),
    ("文档样式", "Document style"),
    (
        "只改变外观，不改变内容。",
        "Changes only the look, not the content.",
    ),
    (
        "没有编辑权限，样式未改变",
        "You cannot edit this document. The style did not change",
    ),
    ("确认后生效", "Applied once confirmed"),
    (
        "打开“模拟失败”，查看提示和重试。",
        "Turn on “Simulate a failure” to see the message and retry.",
    ),
    ("模拟失败", "Simulate a failure"),
    ("点一下生效", "Applied with one click"),
    ("适合容易撤销的样式。", "For styles that are easy to undo."),
    ("标题 1", "Heading 1"),
    ("标题 2", "Heading 2"),
    ("列表", "List"),
    (
        "放在指针所在段落的左侧。拖动移动整块，点击打开与它有关的命令。",
        "Goes to the left of the paragraph under the pointer. Drag to move the block, or click to open its commands.",
    ),
    (
        "悬停时显示底色，指针变为张开的手，拖动时握住。放到哪里由宿主用 on_drop 处理。",
        "Gets a background on hover. The pointer is an open hand, closed while dragging. The host decides where it can go with on_drop.",
    ),
    (
        "固定 42 × 24，圆角 6，不随控件档位变化，便于和文字行对齐。",
        "Always 42 × 24 with a radius of 6, whatever the size of the controls, so it lines up with the text.",
    ),
    (
        "用一两个字符标明类型，如 H2。",
        "Marks the type with one or two characters, such as H2.",
    ),
    ("用图标标明类型。", "Marks the type with an icon."),
    (
        "类型的颜色：Blue、Indigo、Green、Orange、Teal、Purple 或 Neutral。",
        "Color of the type: Blue, Indigo, Green, Orange, Teal, Purple or Neutral.",
    ),
    ("菜单是否打开。", "Whether the menu is open."),
    ("打开菜单。", "Opens the menu."),
    (
        "拖动的内容和跟随指针的预览。",
        "What is dragged, and the preview that follows the pointer.",
    ),
    (
        "{}，拖动移动或点击打开菜单",
        "{}, drag to move or click to open the menu",
    ),
    ("段落类型", "Paragraph types"),
    (
        "点击后保持打开的样子，拖到另一个上面交换位置。",
        "Click one and it stays open. Drag it onto another to swap them.",
    ),
    (
        "拖动手柄调整选区",
        "Drag the handles to adjust the selection",
    ),
    (
        "按住文字开始选择",
        "Press and hold the text to start selecting",
    ),
    (
        "按住了光标，拖动即可选择",
        "Holding the cursor. Drag to select",
    ),
    (
        "长按了光标，可以在这里显示菜单",
        "The cursor was held. A menu can be shown here",
    ),
    ("已取消，保留当前选区", "Canceled. The selection is kept"),
    (
        "按住了文字，拖动即可扩大",
        "Holding the text. Drag to extend",
    ),
    (
        "长按了文字，可以在这里显示菜单",
        "The text was held. A menu can be shown here",
    ),
    ("光标在第 {} 个字后", "Cursor after character {}"),
    ("已选择“{}”", "Selected “{}”"),
    (
        "用于手指操作的正文。选区由宿主保存，手柄只报告拖到了哪里。",
        "For text used with fingers. The host keeps the selection, and the handles only report where they were dragged.",
    ),
    (
        "拖动圆点调整一端，两端可以互相越过。按住光标下的圆点再拖动，从光标处开始选择。",
        "Drag a dot to move one end. The ends can pass each other. Hold the dot below the cursor and drag to select from there.",
    ),
    ("聚焦各个手柄。", "Focuses each handle."),
    (
        "移动这一端；按住 Shift 移动得更远。",
        "Moves this end, and further with Shift.",
    ),
    (
        "取消拖动，保留已有选区。",
        "Cancels the drag and keeps the earlier selection.",
    ),
    (
        "圆点 16，可以按的范围 44。竖线宽 2，高度由宿主给出。",
        "Dots are 16 and can be pressed within 44. Lines are 2 wide, as high as the host says.",
    ),
    (
        "光标或选区两端的竖线，以所在元素的左上角为原点。看不见的一端传 None。",
        "Lines at the cursor or both ends of the selection, measured from the top left of the element. Pass None for an end that is out of sight.",
    ),
    (
        "开始、移动、结束、长按光标和方向键。坐标以窗口为准。",
        "Start, move, end, cursor held and arrow keys. Positions are relative to the window.",
    ),
    (
        "正在长按正文选择：两端显示括号，只留正在移动的手柄。",
        "While selecting by holding the text: both ends show brackets, and only the moving handle stays.",
    ),
    ("调整选区", "Adjusting a selection"),
    (
        "拖动圆点，或用方向键移动。",
        "Drag a dot, or move it with the arrow keys.",
    ),
    (
        "用于手指长按正文后开始选择。点击和滚动照常，不必另外处理。",
        "For selecting text after holding it with a finger. Taps and scrolling work as usual.",
    ),
    (
        "按住约半秒后拖动即可选择；不拖动就松开时，可以显示操作菜单。",
        "Hold for about half a second, then drag to select. A menu can be shown when the finger lifts without dragging.",
    ),
    (
        "取消选择，保留已有选区。",
        "Cancels the selection and keeps the earlier one.",
    ),
    (
        "铺满所在元素，不画任何内容。按住期间允许移动 8。",
        "Covers the element and draws nothing. The finger may move by 8 while holding.",
    ),
    (
        "按住、开始、移动、完成、长按和取消。坐标以窗口为准。",
        "Press, start, move, finish, hold and cancel. Positions are relative to the window.",
    ),
    ("只用手指", "Fingers only"),
    (
        "也接受按住鼠标左键，用于桌面预览。",
        "Accepts holding the left mouse button too, for trying it on the desktop.",
    ),
    ("450 毫秒", "450 ms"),
    (
        "鼠标需要按住多久。手指由系统判断。",
        "How long the mouse has to be held. The system decides for fingers.",
    ),
    (
        "鼠标按住期间允许移动的距离。",
        "How far the mouse may move while it is held.",
    ),
    (
        "这里也可以按住鼠标左键试用。",
        "You can hold the left mouse button here too.",
    ),
    (
        "标题 2，拖动移动或点击打开菜单",
        "Heading 2, drag to move or click to open the menu",
    ),
];
