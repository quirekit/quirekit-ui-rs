//! The pickers pages.
use super::Words;

pub(super) const WORDS: Words = &[
    (
        "没有选择时显示的文字。",
        "Text shown when nothing is selected.",
    ),
    ("可清空", "Can be cleared"),
    ("去掉清除按钮。", "Leaves out the clear button."),
    (
        "字段的宽度。面板不窄于 288。",
        "Width of the field. The panel is at least 288 wide.",
    ),
    (
        "键、名称、图标和下级。停用一个分支会停用它的全部下级。",
        "Key, name, icon and children. Disabling a branch disables everything below it.",
    ),
    ("江苏", "Jiangsu"),
    ("姑苏区", "Gusu"),
    ("吴中区", "Wuzhong"),
    ("昆山市", "Kunshan"),
    ("南京", "Nanjing"),
    ("玄武区", "Xuanwu"),
    ("秦淮区", "Qinhuai"),
    ("浙江", "Zhejiang"),
    ("西湖区", "Xihu"),
    ("余杭区", "Yuhang"),
    ("绍兴", "Shaoxing"),
    ("越城区", "Yuecheng"),
    ("福建", "Fujian"),
    ("厦门", "Xiamen"),
    ("{} 月", "Month {}"),
    ("合同与补充协议", "Contracts and supplementary agreements"),
    ("销售合同", "Sales contracts"),
    (
        "采购合同、框架协议与补充条款",
        "Purchase contracts, framework agreements and supplementary terms",
    ),
    ("经营报告", "Business reports"),
    ("{} 年度档案", "Archive of {}"),
    ("园林预约", "Garden booking"),
    ("照片", "Photos"),
    ("会议记录", "Meeting notes"),
    ("年度预算", "Annual budget"),
    (
        "用于层级固定、只需要最后一级的选择，例如地区。层级不固定时使用树形选择。",
        "For choices with fixed levels where only the last one matters, such as regions. Use a tree select when the levels vary.",
    ),
    (
        "指针在上一级停留片刻或点击后，下一级在同一个面板的右侧展开。右侧放不下时整个面板向左移动。点击最后一级完成选择。",
        "Rest the pointer on a level, or click it, and the next one opens on the right within the same panel. The panel moves left when there is no room. Click the last level to finish.",
    ),
    (
        "从搜索框进入列表，或移动到下一项。",
        "Enters the list from the search field, or moves to the next item.",
    ),
    ("展开下一级。", "Opens the next level."),
    ("回到上一级。", "Returns to the level above."),
    ("选择最后一级。", "Selects the last level."),
    (
        "关闭，焦点回到字段。",
        "Closes it and returns the focus to the field.",
    ),
    (
        "行高 32，触控 44。每级宽 192、高 260，各自滚动。窗口宽度小于 768 时一次显示一级，顶部可以返回上一级；更宽但放不下时各级横向滚动。",
        "Rows are 32 high, or 44 for touch. Each level is 192 wide and 260 high, and scrolls on its own. In windows less than 768 wide one level shows at a time, with a way back at the top. In wider windows without enough room the levels scroll sideways.",
    ),
    (
        "从第一级到最后一级的键，没有选择时为空。",
        "Keys from the first level to the last, empty when nothing is selected.",
    ),
    (
        "接收完整的路径，清除时为空。",
        "Receives the whole path, empty when cleared.",
    ),
    ("选择地区", "Choosing a region"),
    (
        "打开后逐级选择，也可以直接搜索，例如“苏 昆”。",
        "Open it and choose level by level, or search directly, such as “Su Kun”.",
    ),
    ("地区", "Region"),
    ("靠近右边", "Near the right edge"),
    (
        "右侧放不下时，整个面板向左移动，各级仍从左到右排列。",
        "When there is no room on the right, the whole panel moves left. The levels still run from left to right.",
    ),
    ("长列表与深层级", "Long lists and deep levels"),
    (
        "再次打开时展开已选的路径，并把每一级滚动到对应的位置。",
        "When opened again, it expands the selected path and scrolls every level to its place.",
    ),
    ("档案", "Archives"),
    ("停用", "Disabled"),
    (
        "保留当前值，不能打开。",
        "Keeps its value and cannot be opened.",
    ),
    (
        "用于层级深浅不一的内容，例如文件夹和部门。始终需要看到整棵树时直接使用树形列表。",
        "For content whose depth varies, such as folders and departments. Use the tree directly when all of it should always be visible.",
    ),
    (
        "点击箭头展开分支，点击名称选择。多选时点击分支会勾选它的全部下级。",
        "Click an arrow to expand a branch and a name to select it. With several choices, clicking a branch checks everything below it.",
    ),
    (
        "从搜索框进入树，或移动到下一项。",
        "Enters the tree from the search field, or moves to the next item.",
    ),
    ("展开或收起分支。", "Expands or collapses a branch."),
    (
        "选择当前项，多选时切换勾选。",
        "Selects the current item, or toggles its check mark.",
    ),
    (
        "行高 32，触控 44。树最高 260，超出后滚动。",
        "Rows are 32 high, or 44 for touch. The tree is at most 260 high and scrolls beyond that.",
    ),
    ("选中的键。", "The selected keys."),
    (
        "接收全部选中的键，清除时为空。",
        "Receives all selected keys, empty when cleared.",
    ),
    (
        "显示复选框，结果只包含没有下级的项。",
        "Shows checkboxes. The result holds only items without children.",
    ),
    ("任意一级", "Any level"),
    (
        "只能选择没有下级的项，点击分支改为展开。",
        "Only items without children can be selected. Clicking a branch expands it.",
    ),
    ("选择位置", "Choosing a location"),
    (
        "分支和文档都可以选择。输入文字时按完整路径查找。",
        "Folders and documents can both be selected. Typing searches the whole path.",
    ),
    ("位置", "Location"),
    ("多选", "Several choices"),
    (
        "勾选分支会选中它的全部文档，停用的除外。部分选中时显示横线。",
        "Checking a branch selects all its documents, except disabled ones. A partial selection shows a dash.",
    ),
    (
        "放在 `.flush()` 的 Popover 中，用于在正文或评论里插入表情。需要标点和单位时使用符号选择。",
        "Goes into a Popover with `.flush()`, to insert emoji into text or comments. Use the symbol picker for punctuation and units.",
    ),
    (
        "点击表情完成选择，点击底部图标跳到对应分类。",
        "Click an emoji to choose it, and an icon at the bottom to jump to its group.",
    ),
    ("输入文字", "Type"),
    (
        "按中文或英文名称搜索。",
        "Searches by Chinese or English name.",
    ),
    (
        "移动高亮，输入框保持焦点。",
        "Moves the highlight while the field keeps the focus.",
    ),
    ("选择高亮的表情。", "Selects the highlighted emoji."),
    (
        "宽 384，列表高 288，每行 10 个。",
        "384 wide, with a list 288 high and 10 in a row.",
    ),
    (
        "接收表情本身，面板由宿主关闭。",
        "Receives the emoji itself. The host closes the panel.",
    ),
    (
        "最近使用的表情，由宿主保存，新的在前。",
        "Emoji used recently, kept by the host, newest first.",
    ),
    ("平江路的清晨 {}", "Morning on Pingjiang Road {}"),
    ("插入表情", "Insert emoji"),
    (
        "试试搜索“火箭”或“rocket”。选过的表情出现在“最近使用”。",
        "Try searching for “rocket” or “fire”. Emoji you chose appear under “Recently used”.",
    ),
    ("组合框", "Combobox"),
    (
        "先搜索，再从较长的列表中选择。",
        "Search first, then choose from a longer list.",
    ),
    ("日期与时间", "Date and time"),
    (
        "选择某一天、一段日期或时刻。",
        "Choose a day, a range of days or a time.",
    ),
    ("颜色选择器", "Color picker"),
    (
        "从常用色中选择，或调整出任意颜色。",
        "Choose a common color, or mix any other.",
    ),
    ("颜色字段", "Color field"),
    (
        "一行显示颜色名称，点击色块展开色板。",
        "Shows the name of a color in a row. Click the swatch to open the colors.",
    ),
    ("级联选择", "Cascader"),
    (
        "逐级展开，选择最后一级。",
        "Opens level by level to choose the last one.",
    ),
    ("树形选择", "Tree select"),
    (
        "在树中选择一项，或勾选多项。",
        "Choose one item in a tree, or check several.",
    ),
    ("表情选择", "Emoji picker"),
    (
        "按分类浏览或搜索表情。",
        "Browse emoji by group, or search.",
    ),
    ("嘉兴", "Jiaxing"),
    ("无锡", "Wuxi"),
    ("上海", "Shanghai"),
    ("宁波", "Ningbo"),
    ("湖州", "Huzhou"),
    (
        "选项多于十个时使用。选项较少时下拉选择更直接。",
        "Use it for more than ten options. A select is more direct for fewer.",
    ),
    (
        "点击展开后直接输入。点击选项完成选择，多选时列表保持打开。",
        "Click to open and type right away. Click an option to choose it. With several choices the list stays open.",
    ),
    (
        "展开列表，光标进入搜索框。",
        "Opens the list, with the cursor in the search field.",
    ),
    ("选择高亮的选项。", "Selects the highlighted option."),
    (
        "收起列表，焦点回到按钮。",
        "Closes the list and returns the focus to the button.",
    ),
    (
        "默认宽 240。列表最高 240，超出后滚动，几百项也只绘制看得见的行。",
        "240 wide by default. The list is at most 240 high and scrolls beyond that. Even with hundreds of options only visible rows are drawn.",
    ),
    (
        "搜索文字，每次展开时清空。",
        "The text to search for, cleared every time it opens.",
    ),
    (
        "按标签和说明匹配，不区分大小写。说明显示在名称同一行。用 `.font(字体族)` 指定名称的字体。",
        "Matched by label and description, ignoring case. The description is on the same line as the name. Use `.font(family)` to set the font of a name.",
    ),
    (
        "当前选中的值，没有选择时传入空列表。",
        "The selected values. Pass an empty list when there are none.",
    ),
    (
        "接收选择的值，多选时由宿主切换。",
        "Receives the chosen value. With several choices the host toggles it.",
    ),
    (
        "选择后保持列表打开。",
        "Keeps the list open after a choice.",
    ),
    (
        "(标题, IntoIterator<Choice<T>>)",
        "(title, IntoIterator<Choice<T>>)",
    ),
    ("不分组", "No groups"),
    (
        "在标题下追加一组选项。搜索时没有结果的组不显示标题。",
        "Adds a group of options below a title. While searching, a group without results hides its title.",
    ),
    (
        "按钮的宽度，列表默认与它相同。",
        "Width of the button. The list has the same width by default.",
    ),
    ("与按钮相同", "Same as the button"),
    (
        "列表的宽度，用于按钮放不下的长名称。",
        "Width of the list, for long names that do not fit the button.",
    ),
    ("不提供", "Not offered"),
    (
        "把输入的文字变成列表第一项，可以选择列表以外的值。",
        "Turns the typed text into the first item, for values that are not in the list.",
    ),
    ("内容", "Content"),
    ("搜索城市", "Search cities"),
    (
        "展开后输入“州”，列表只保留匹配的城市。",
        "Open it and type “zhou”. Only matching cities stay in the list.",
    ),
    ("城市", "City"),
    ("选择多位成员", "Choosing several people"),
    (
        "说明文字也参与搜索，试试输入“研发”。",
        "Descriptions are searched too. Try typing “Engineering”.",
    ),
    ("成员", "People"),
    ("选择成员", "Choose people"),
    ("输入列表以外的字号", "A font size outside the list"),
    (
        "输入 1 到 300 之间的任意整数，按回车选用。",
        "Type any whole number from 1 to 300 and press Enter to use it.",
    ),
    (
        "字体：分组、长列表与列表宽度",
        "Fonts: groups, a long list and a wider list",
    ),
    (
        "每个名称用自己的字体显示，说明仍用界面字体。按钮较窄，列表更宽。本机字体有 300 项，输入“宋”或“120”试试。",
        "Every name is shown in its own font, and descriptions keep the interface font. The button is narrow and the list is wider. There are 300 local fonts. Try typing “Song” or “120”.",
    ),
    ("最近使用", "Recently used"),
    ("常用字体", "Common fonts"),
    ("本机字体", "Local fonts"),
    ("本机字体 {}", "Local font {}"),
    (
        "用于截止日期、行程和会议时间。点击输入框任意位置打开面板选择。",
        "For due dates, trips and meeting times. Click anywhere in the field to open the panel.",
    ),
    (
        "点击输入框打开面板，再次点击、按 Esc 或点击别处关闭。日期段点哪一端就先选哪一端，选好后自动转到另一端，下划线标出正在选的一端。点两端以外的位置从开始选起，只缺结束时直接选结束。带时间的值需要按“确定”。",
        "Click the field to open the panel. Click again, press Esc or click elsewhere to close it. In a range, the end you click is chosen first, and then it moves to the other one. An underline marks the end being chosen. Clicking outside both ends begins with the start, or with the end when only that is missing. Values with a time need “Confirm”.",
    ),
    (
        "聚焦输入框时打开面板。",
        "Opens the panel when the field has the focus.",
    ),
    (
        "在日期段的开始和结束之间移动，从哪一端打开就先选哪一端。",
        "Moves between the start and the end of a range. The end it was opened from is chosen first.",
    ),
    (
        "在日历中移动一天或一周，在时间栏中切换栏或增减数值。",
        "Moves by a day or a week in the calendar. In the time columns, moves between columns or changes the value.",
    ),
    (
        "换一个月，按住 Shift 换一年。",
        "Changes the month, or the year with Shift.",
    ),
    (
        "移到一周的第一天或最后一天。",
        "Moves to the first or last day of the week.",
    ),
    ("选择聚焦的日期。", "Selects the focused date."),
    (
        "关闭面板，不保留还没确定的选择。",
        "Closes the panel and drops a choice that is not confirmed.",
    ),
    (
        "与输入框同高：24、26、28、32、36，触控 44。面板按内容确定宽度。",
        "As high as a text field: 24, 26, 28, 32 or 36, and 44 for touch. The panel is as wide as its content.",
    ),
    (
        "用 date、time 或 date_time 创建；range 选择一段，seconds 加上秒，dual 并排编辑日期时间段的两端，allow 排除一些日期。",
        "Create with date, time or date_time. range chooses a range, seconds adds seconds, dual edits both ends of a date and time range side by side, and allow excludes dates.",
    ),
    ("读屏使用的名称。", "Name for screen readers."),
    ("否", "No"),
    ("显示清除按钮。", "Shows a clear button."),
    ("不能打开面板。", "The panel cannot be opened."),
    (
        "可以聚焦、查看和复制，不能打开面板。",
        "Can be focused, viewed and copied, but not opened.",
    ),
    (
        "用红色边线标出不能使用的值。",
        "Marks a value that cannot be used with a red border.",
    ),
    ("单日与日期段", "A day and a range"),
    (
        "点击输入框选择日期。清除按钮只清空，不打开面板。",
        "Click a field to choose a date. The clear button only clears, without opening the panel.",
    ),
    ("截止日期", "Due date"),
    ("出行日期", "Travel dates"),
    ("时间与日期时间", "Time, and date with time"),
    (
        "选好后按“确定”才会写入。",
        "Applied only after clicking “Confirm”.",
    ),
    ("开始时间", "Start time"),
    ("发布时间", "Publish time"),
    ("日期时间段", "Range with times"),
    (
        "默认先选开始，选完整后面板转到结束，框内同步显示还没确定的选择。空间足够时可以并排编辑两端。",
        "The start comes first by default. Once it is complete, the panel turns to the end. The field shows the choice before it is confirmed. With enough room, both ends can be edited side by side.",
    ),
    ("维护窗口", "Maintenance window"),
    ("场地预订", "Venue booking"),
    ("限制与状态", "Limits and states"),
    (
        "第一栏不能选择周末，后两栏分别是只读和停用。",
        "Weekends cannot be chosen in the first field. The other two are read-only and disabled.",
    ),
    ("工作日", "Working day"),
    ("签约日期", "Signing date"),
    ("归档日期", "Archive date"),
    ("页内日历", "Calendar on the page"),
    (
        "需要经常查看日期时，直接把日历放在页面上。点标题可以换到月份和年份。",
        "Put the calendar directly on the page when dates are needed often. Click the title to choose a month or year.",
    ),
    (
        "色板，每项一行，面板随最宽的一行变宽。",
        "The colors, one entry per row. The panel grows to the widest row.",
    ),
    (
        "接收颜色。拖动时连续调用，同一次拖动的 gesture 相同，结束时 done 为真。",
        "Receives the color. Called continuously while dragging, with the same gesture for one drag and done set to true at the end.",
    ),
    ("无颜色", "No color"),
    (
        "清除颜色一项的文字，required 则不提供这一项。",
        "Text of the entry that clears the color. required leaves the entry out.",
    ),
    (
        "最近使用的颜色，由宿主保存。",
        "Recently used colors, kept by the host.",
    ),
    ("可选任意颜色", "Any color"),
    (
        "只提供色板中的颜色。",
        "Offers only the colors of the palette.",
    ),
    (
        "在精确编辑中调整透明度。",
        "Adjusts the opacity in the detailed editor.",
    ),
    (
        "从屏幕取色，只在 macOS 上显示。",
        "Picks a color from the screen. Shown only on macOS.",
    ),
    ("色块按钮", "Swatch button"),
    (
        "替换触发按钮，例如分体按钮的箭头。",
        "Replaces the trigger, such as with the arrow of a split button.",
    ),
    ("自动", "Automatic"),
    (
        "用于任意颜色的选择。菜单中用 color_panel，设置面板中用 color_field。",
        "For choosing any color. Use color_panel inside a menu and color_field in a settings panel.",
    ),
    (
        "点击展开色板，选中后收起。“更多颜色”在旁边打开精确编辑，拖动时颜色立即生效。",
        "Click to open the colors, which close after a choice. “More colors” opens a detailed editor beside them, and dragging there applies at once.",
    ),
    (
        "展开色板，或选择聚焦的颜色。",
        "Opens the colors, or selects the focused one.",
    ),
    (
        "在颜色、操作、滑块和输入框间移动。",
        "Moves between colors, actions, sliders and fields.",
    ),
    (
        "调整聚焦的区域或滑块，按住 Shift 步长为 10。",
        "Adjusts the focused area or slider, by 10 with Shift.",
    ),
    (
        "先关闭精确编辑，再收起色板。",
        "Closes the detailed editor first, then the colors.",
    ),
    (
        "按钮为正方形，边长与同密度的控件相同。十列色板宽 286，精确编辑宽 304。",
        "The button is a square as high as the other controls. The panel is 286 wide with ten columns, and the detailed editor 304.",
    ),
    (
        "当前颜色，None 显示红色斜线。",
        "The current color. None shows a red slash.",
    ),
    ("标题颜色", "Title color"),
    (
        "在“更多颜色”中拖动时，下方标题随之变化。",
        "Drag in “More colors” and the title below follows.",
    ),
    (
        "用于设置面板中的颜色，一行显示名称、数值和色块。",
        "For colors in a settings panel. One row shows the name, the value and a swatch.",
    ),
    (
        "点击色块展开色板，选中后收起。“更多颜色”在旁边打开精确编辑。",
        "Click the swatch to open the colors, which close after a choice. “More colors” opens a detailed editor beside them.",
    ),
    (
        "色块 28，宽度由父容器决定。",
        "The swatch is 28. The parent decides the width.",
    ),
    (
        "颜色的文字说明，颜色不一致时可写“混合”。",
        "Describes the color in words, such as “Mixed” when the colors differ.",
    ),
    (
        "清除颜色一项的文字。",
        "Text of the entry that clears the color.",
    ),
    (
        "选一种颜色，或在“更多颜色”中调整。选择“自动”恢复默认。",
        "Choose a color, or mix one in “More colors”. “Automatic” restores the default.",
    ),
    ("线条颜色", "Line color"),
    ("标记", "Markers"),
    ("箭头", "Arrows"),
    (
        "用于插入键盘上没有的符号。放在 Popover 中，插入后由宿主关闭。",
        "For symbols that are not on the keyboard. Put it in a Popover. The host closes it after inserting.",
    ),
    (
        "点击符号即插入。内容高于 384 时滚动。",
        "Click a symbol to insert it. Content higher than 384 scrolls.",
    ),
    (
        "在符号之间移动，上下键跨一行。",
        "Moves between symbols. The up and down keys move by a row.",
    ),
    (
        "到第一个或最后一个符号。",
        "Goes to the first or last symbol.",
    ),
    ("插入当前符号。", "Inserts the current symbol."),
    (
        "每行十个，行高 30，触控 32。适合宽 344 的面板。",
        "Ten in a row, 30 high, or 32 for touch. Suits a panel 344 wide.",
    ),
    (
        "分组名称和组内的符号。",
        "Name of each group and its symbols.",
    ),
    ("接收选中的符号。", "Receives the chosen symbol."),
    ("插入符号", "Insert a symbol"),
    (
        "打开面板，点击或用方向键选择。",
        "Open the panel, then click or choose with the arrow keys.",
    ),
    ("已插入 {}", "Inserted {}"),
    (
        "用于从几种效果中选一种，每种配一幅小图。没有图示时使用 RadioGroup 或 Segmented。",
        "For choosing one of several looks, each with a small picture. Without pictures, use RadioGroup or Segmented.",
    ),
    (
        "点击图示或名称选中。",
        "Click a picture or its name to select it.",
    ),
    ("聚焦整组。", "Focuses the whole group."),
    (
        "选择前一项或后一项，跳过停用项。",
        "Selects the previous or next item, skipping disabled ones.",
    ),
    (
        "每行三项，用 `.columns` 修改。图示的尺寸由内容决定。",
        "Three in a row. Change it with `.columns`. The content decides the size of the pictures.",
    ),
    ("当前选中的值。", "The selected value."),
    ("接收新值。", "Receives the new value."),
    ("每行的项数。", "Number of items in a row."),
    ("关闭", "Off"),
    (
        "图示放进统一的 4:3 底框。",
        "Puts every picture in a 4:3 frame.",
    ),
    (
        "只显示图示，每项为正方形。名称用于悬停提示和朗读，说明不显示。",
        "Shows only the pictures, each in a square. The name is used as the tooltip and by screen readers, and the description is hidden.",
    ),
    (
        "每项的图示由宿主绘制。",
        "The host draws the picture of each item.",
    ),
    ("只显示图示", "Pictures only"),
    (
        "图示本身足够分辨时使用，名称在悬停时出现。",
        "For pictures that are clear on their own. The name appears on hover.",
    ),
    ("编号", "Numbering"),
    ("数字加点", "Numbers with a period"),
    ("小写字母", "Lowercase letters"),
    ("中文数字", "Chinese numerals"),
    ("一、", "一、"),
    ("二、", "二、"),
    ("三、", "三、"),
    ("大写罗马", "Uppercase Roman"),
];
