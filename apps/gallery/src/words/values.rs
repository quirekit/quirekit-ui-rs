//! The values pages.
use super::Words;

pub(super) const WORDS: Words = &[
    ("仅桌面程序可用", "Only in desktop applications"),
    ("游记", "Travel notes"),
    ("输入后按回车", "Add a word"),
    ("输入标题", "Enter a title"),
    ("搜索文档", "Search documents"),
    ("搜索成员", "Search people"),
    ("输入命令", "Type a command"),
    ("份数", "Copies"),
    ("补充说明", "More details"),
    ("滑块", "Slider"),
    (
        "在范围内拖动选择一个数值或一段区间。",
        "Drag within a range to choose a value or an interval.",
    ),
    ("评分", "Rating"),
    (
        "用几个图形表示分数，支持半分。",
        "Shows a score with a few symbols, with halves if needed.",
    ),
    ("数字输入框", "Number input"),
    (
        "输入数字，或用按钮逐步增减。",
        "Type a number, or change it step by step with the buttons.",
    ),
    ("验证码输入框", "Code input"),
    (
        "逐格输入短验证码。",
        "Takes a short verification code, one character per box.",
    ),
    ("标签输入框", "Tag input"),
    (
        "在一个输入框中添加多个关键词。",
        "Adds several keywords in one field.",
    ),
    ("就地编辑", "Inline edit"),
    (
        "在原处修改一小段文字，不打开表单。",
        "Changes a short text in place, without a form.",
    ),
    ("文件上传", "File upload"),
    (
        "拖入文件，或点击后选择文件。",
        "Drop files, or click to choose them.",
    ),
    ("切换按钮组", "Toggle group"),
    (
        "一组可以同时打开的选项。",
        "A group of options that can be on together.",
    ),
    (
        "用于不要求精确的数值，例如透明度。需要精确输入时搭配数字输入框。",
        "For values that need not be exact, such as opacity. Add a number input when they do.",
    ),
    (
        "拖动圆钮，或点击轨道任意位置。区间滑块移动离指针最近的圆钮。",
        "Drag the knob, or click anywhere on the track. A range moves the knob closest to the pointer.",
    ),
    ("依次聚焦每个圆钮。", "Focuses the knobs one by one."),
    (
        "按步长改变数值，上下键相同。",
        "Changes the value by one step. The up and down keys do the same.",
    ),
    (
        "每次改变范围的十分之一。",
        "Changes it by a tenth of the range.",
    ),
    (
        "跳到最小值或最大值。",
        "Jumps to the smallest or largest value.",
    ),
    (
        "轨道高 4，圆钮 16，大尺寸为 6 和 20，触控圆钮 24。",
        "The track is 4 high and the knob 16, or 6 and 20 when large. The touch knob is 24.",
    ),
    ("最小值和最大值。", "The smallest and largest value."),
    (
        "接收按步长取整后的新值。区间滑块接收起点和终点。",
        "Receives the new value, rounded to the step. A range receives its start and end.",
    ),
    ("最小变化量。", "The smallest change."),
    ("在末端显示当前值。", "Shows the current value at the end."),
    ("跟在数值后的单位。", "Unit after the value."),
    (
        "在轨道下方显示等距刻度。",
        "Shows evenly spaced marks below the track.",
    ),
    (
        "改为纵向，高度由父容器决定。",
        "Makes it vertical. The parent decides the height.",
    ),
    ("透明度", "Opacity"),
    (
        "拖动圆钮或点击轨道。聚焦后可用方向键微调。",
        "Drag the knob or click the track. Once focused, the arrow keys make small changes.",
    ),
    ("时间区间", "A range of time"),
    (
        "两个圆钮不会互相越过，刻度每三小时一个。",
        "The knobs cannot pass each other. There is a mark every three hours.",
    ),
    ("工作时间", "Working hours"),
    (" 时", " h"),
    ("负数与小数", "Negative values and decimals"),
    (
        "数值按范围内最长的文字预留宽度，拖动时轨道长度不变。",
        "Room is kept for the longest value in the range, so the track keeps its length while dragging.",
    ),
    ("位置偏移", "Offset"),
    (" 磅", " pt"),
    ("纵向与禁用", "Vertical and disabled"),
    (
        "纵向滑块适合音量，最小值在下方。",
        "A vertical slider suits a volume, with the smallest value at the bottom.",
    ),
    ("音量", "Volume"),
    ("未开放", "Not available"),
    (
        "用于评价和优先级。只展示分数时不要绑定回调。",
        "For reviews and priorities. Leave out the callback to only show a score.",
    ),
    (
        "悬停时预览分数，点击确认。再次点击当前分数会清零。",
        "Hover to preview a score and click to set it. Clicking the current score again clears it.",
    ),
    ("整组只有一个停靠点。", "The whole group is a single stop."),
    ("减少或增加一级。", "Lowers or raises it by one step."),
    (
        "清零或选择最高分。",
        "Clears it, or chooses the highest score.",
    ),
    (
        "图形 18，小尺寸 14，大尺寸 24。触控时每格 44。",
        "Symbols are 18, 14 when small and 24 when large. Each takes 44 for touch.",
    ),
    (
        "当前分数。只读时可以是任意小数。",
        "The current score. Any decimal when read-only.",
    ),
    (
        "绑定后可以修改分数。",
        "With a callback, the score can be changed.",
    ),
    (
        "最高分，也就是图形的数量。",
        "The highest score, which is also the number of symbols.",
    ),
    ("整分", "Whole scores"),
    ("允许半分。", "Allows halves."),
    (
        "更换图形，例如爱心。",
        "Uses another symbol, such as a heart.",
    ),
    ("半分评分", "Half scores"),
    (
        "点击图形的左半边为半分，右半边为整分。",
        "The left half of a symbol is a half, the right half a whole.",
    ),
    ("行程评分", "Trip rating"),
    ("{} 分", "{} points"),
    ("其他图形与只读", "Other symbols and read-only"),
    (
        "只读分数按小数精确填充，例如 4.3 分。",
        "A read-only score is filled exactly, such as 4.3.",
    ),
    ("喜欢程度", "How much you like it"),
    ("平均分", "Average score"),
    (
        "用于份数、价格和尺寸。不需要精确值时滑块更快。",
        "For copies, prices and sizes. A slider is faster when the value need not be exact.",
    ),
    (
        "加减按钮显示手形，按住时持续变化。数字区可以选中文字。",
        "The plus and minus buttons show a hand, and keep changing the value while held. The number can be selected.",
    ),
    ("按步长增减。", "Adds or subtracts one step."),
    (
        "离开输入框，保留当前内容。",
        "Leaves the field and keeps its content.",
    ),
    (
        "与输入框同高，桌面 28，触控 44。",
        "As high as a text field: 28 on the desktop, 44 for touch.",
    ),
    (
        "保存文本、步长和上下限。",
        "Keeps the text, the step and the limits.",
    ),
    (
        "数字前的符号，例如货币。",
        "Symbol before the number, such as a currency.",
    ),
    ("数字后的单位。", "Unit after the number."),
    ("有按钮", "Buttons shown"),
    (
        "隐藏加减按钮，方向键仍可用。",
        "Hides the plus and minus buttons. The arrow keys still work.",
    ),
    (
        "点击加减按钮，或聚焦后按上下方向键。",
        "Click plus and minus, or press the up and down keys once focused.",
    ),
    ("打印份数", "Copies to print"),
    ("货币、无按钮与禁用", "Currency, no buttons and disabled"),
    (
        "前缀和后缀不属于输入内容，复制时不会带上。",
        "Prefix and suffix are not part of the content, so they are not copied.",
    ),
    ("单价", "Price"),
    ("缩放比例", "Scale"),
    ("倍", "times"),
    (
        "用于短信验证码和访问密码。长度超过八位时使用普通输入框。",
        "For codes sent by text message and for access codes. Use an ordinary field for more than eight characters.",
    ),
    ("点击任意一格开始输入。", "Click any box to start typing."),
    (
        "填入当前格并移到下一格。",
        "Fills the current box and moves to the next.",
    ),
    (
        "清除当前格并回到上一格。",
        "Clears the current box and returns to the one before.",
    ),
    ("粘贴整段验证码。", "Pastes the whole code."),
    (
        "每格比同尺寸控件高 8，默认 36。触控为 44。",
        "Each box is 8 higher than a control of the same size, 36 by default and 44 for touch.",
    ),
    (
        "保存长度、内容和是否遮盖。",
        "Keeps the length, the content and whether it is hidden.",
    ),
    (
        "分成几组显示，方便核对。",
        "Shows it in groups, easier to check.",
    ),
    ("六位验证码", "Six digits"),
    (
        "分成两组，每组三位，方便与短信核对。",
        "Two groups of three make it easier to compare with the message.",
    ),
    ("隐藏内容", "Hidden content"),
    (
        "访问密码用圆点代替数字。",
        "An access code shows dots instead of digits.",
    ),
    (
        "用于关键词和收件人。选项固定时使用可多选的组合框。",
        "For keywords and recipients. Use a combobox with several choices when the options are fixed.",
    ),
    (
        "点击空白处聚焦输入框，点击叉号移除一项。",
        "Click an empty area to focus the field, and a cross to remove an item.",
    ),
    (
        "把输入的文字添加为标签，由宿主决定是否接受。",
        "Adds the typed text as a tag. The host decides whether to accept it.",
    ),
    (
        "输入框为空时移除最后一项。",
        "Removes the last item when the field is empty.",
    ),
    (
        "单行时与输入框接近，标签过多时换行并增高。",
        "A single row is close to a text field. It wraps and grows with more tags.",
    ),
    (
        "当前标签，由宿主保存。",
        "The current tags, kept by the host.",
    ),
    (
        "正在输入的文字。宿主监听回车事件。",
        "The text being typed. The host listens for Enter.",
    ),
    ("接收要移除的位置。", "Receives the position to remove."),
    (
        "用红色边框提示内容有误。",
        "Marks a problem with a red border.",
    ),
    ("文档关键词", "Document keywords"),
    (
        "输入文字后按回车添加。重复的词不会再次添加。",
        "Type something and press Enter to add it. A word is not added twice.",
    ),
    ("关键词", "Keywords"),
    (
        "禁用时仍能阅读已有标签，不显示移除按钮。",
        "While disabled, the tags can still be read and show no remove buttons.",
    ),
    ("已归档关键词", "Archived keywords"),
    (
        "用于标题和表格中的短文字。一次修改多项时使用表单。",
        "For short texts in titles and tables. Use a form to change several things at once.",
    ),
    (
        "默认是普通文字，可以选中复制，点击右侧的铅笔图标编辑。整块形式悬停时出现浅底色，点击任意位置编辑。点击别处保存。",
        "Ordinary text by default, which can be selected and copied. Click the pencil on the right to edit. A block gets a light background on hover and can be clicked anywhere. Click elsewhere to save.",
    ),
    (
        "聚焦铅笔图标，或整块文字。",
        "Focuses the pencil, or the whole text.",
    ),
    (
        "开始编辑并选中全部文字。",
        "Starts editing with all the text selected.",
    ),
    ("编辑时保存。", "Saves while editing."),
    ("还原为编辑前的文字。", "Restores the text from before."),
    (
        "与输入框同高，切换时文字位置不变。图标按钮 24，触控 44。",
        "As high as a text field, and the text does not move. The icon button is 24, or 44 for touch.",
    ),
    (
        "保存文字，创建一次后持续使用。",
        "Keeps the text. Create it once and keep using it.",
    ),
    (
        "是否正在编辑，由宿主保存。",
        "Whether it is being edited, kept by the host.",
    ),
    (
        "请求开始或结束编辑。结束时 state 已是最终文字。",
        "Asks to start or end editing. At the end, state already holds the final text.",
    ),
    (
        "Plain 点图标编辑，Block 点整块编辑。",
        "Plain is edited with its icon, Block by clicking anywhere.",
    ),
    ("未填写", "Not set"),
    ("内容为空时显示的文字。", "Shown when there is no text."),
    (
        "只显示文字，不显示图标。",
        "Shows only the text, without the icon.",
    ),
    ("普通文字", "Ordinary text"),
    (
        "点击铅笔图标修改，按回车或点击别处保存。",
        "Click the pencil to change it. Press Enter or click elsewhere to save.",
    ),
    ("整块点击", "Click anywhere"),
    (
        "适合文档标题，点击文字的任意位置开始编辑。",
        "Good for document titles. Click anywhere on the text to edit it.",
    ),
    ("只读与禁用", "Read-only and disabled"),
    (
        "只读时不显示图标，文字仍可复制。",
        "Read-only text has no icon and can still be copied.",
    ),
    (
        "用于导入文档和附件。点击和拖入使用同一套检查，不符合的文件会在下方说明原因。",
        "For importing documents and attachments. Clicking and dropping use the same checks, and files that do not pass are explained below.",
    ),
    (
        "点击打开系统的文件选择窗口。把文件拖到区域上方时底色变深，松开后接收。",
        "Click to open the file window of the system. The background darkens while files are over the area, and they are taken when dropped.",
    ),
    (
        "默认内边距 24，紧凑布局 12。图标底座 40 或 32。",
        "Padding 24 by default, 12 when compact. The icon sits on 40 or 32.",
    ),
    (
        "说明可以拖入或点击。",
        "Says that files can be dropped or chosen.",
    ),
    (
        "接收通过检查的文件。",
        "Receives the files that pass the checks.",
    ),
    ("单个任意文件", "One file of any type"),
    (
        "允许的扩展名、单个大小和数量。",
        "Allowed extensions, size per file and how many.",
    ),
    (
        "已有的文件数。达到上限后不再接收。",
        "Files there already. No more are taken at the limit.",
    ),
    ("由 rule 生成", "From the rule"),
    (
        "改为单行，适合高度有限的表单。",
        "Uses a single row, for forms with little height.",
    ),
    ("系统窗口", "System window"),
    (
        "点击时改用其他方式选择文件。",
        "Chooses files in another way on a click.",
    ),
    ("导入文档", "Import document"),
    (
        "一次选择一个文件，再次选择会替换。",
        "One file at a time. Choosing again replaces it.",
    ),
    (
        "拖入文件，或点击选择",
        "Drop a file here, or click to choose",
    ),
    (
        "可以一次添加多个文件，达到上限后不再接收。",
        "Several files can be added at once, up to the limit.",
    ),
    ("添加附件", "Add attachments"),
    ("附件已满", "No room for more attachments"),
    (
        "用于可以同时生效的格式。只能选一项时使用分段控件。",
        "For formats that can apply together. Use a segmented control when only one can be chosen.",
    ),
    (
        "每项单独切换，按下的项目浮起。",
        "Each item switches on its own, and the pressed ones are raised.",
    ),
    (
        "与分段控件同高。只显示图标时每项为正方形。",
        "As high as a segmented control. With icons only, each item is a square.",
    ),
    ("每项的标识、值和文字。", "Id, value and text of each item."),
    ("当前打开的值。", "The values that are on."),
    ("接收要切换的值。", "Receives the value to toggle."),
    ("显示文字", "Text shown"),
    (
        "只显示图标，文字改为悬停提示。",
        "Shows only icons. The text becomes a tooltip.",
    ),
    ("一", "Mo"),
    ("二", "Tu"),
    ("三", "We"),
    ("四", "Th"),
    ("五", "Fr"),
    ("六", "Sa"),
    ("日", "Su"),
    ("文字格式", "Text formats"),
    (
        "三项可以同时打开。图标的名称在悬停时显示。",
        "All three can be on together. The names of the icons show on hover.",
    ),
    ("重复日期", "Repeat on"),
    (
        "选择多天，禁用项不会响应点击。",
        "Choose several days. Disabled items do not respond.",
    ),
];
