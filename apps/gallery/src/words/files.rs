//! The files pages.
use super::Words;

pub(super) const WORDS: Words = &[
    (
        "显示一张图片，说明加载和失败，可以点开查看。",
        "Shows a picture, with loading and failure, and can open it larger.",
    ),
    ("附件", "Attachments"),
    (
        "列出文件，显示上传进度和可用的操作。",
        "Lists files with their upload progress and available actions.",
    ),
    ("滚动区域", "Scroll area"),
    (
        "在固定大小内滚动，滚动条不占位置。",
        "Scrolls within a fixed size. The scrollbar takes no room.",
    ),
    (
        "用于内容里的图片。要一次查看多张时使用图片预览。",
        "For pictures within content. Use the image preview to view several at once.",
    ),
    (
        "可以查看大图时悬停显示提示，点击打开。加载失败后可以重新加载。",
        "When a larger picture is available, hover shows a hint and a click opens it. It can be reloaded after a failure.",
    ),
    (
        "可以查看大图时接收焦点。",
        "Takes the focus when a larger picture is available.",
    ),
    (
        "打开大图，或重新加载。",
        "Opens the larger picture, or reloads it.",
    ),
    (
        "按 width、height 或 aspect 确定大小，圆角 4。放不下时缩小，保持比例。",
        "Sized by width, height or aspect, with a radius of 4. Shrinks to fit, keeping its proportions.",
    ),
    ("图片的位置或内容。", "Where the picture is, or its data."),
    (
        "图片的内容。只作装饰时留空。",
        "What the picture shows. Leave it empty for decoration.",
    ),
    (
        "查看大图时显示的标题。",
        "Title shown while viewing it larger.",
    ),
    ("图片的大小。", "Size of the picture."),
    (
        "宽除以高，加载前就占好位置。",
        "Width divided by height. Keeps its place before it loads.",
    ),
    (
        "填满 Cover、完整显示 Contain 等。",
        "Cover fills the frame, Contain shows everything, and so on.",
    ),
    (
        "加载失败时改用的图片。",
        "Another picture to use when loading fails.",
    ),
    ("不可以", "Not available"),
    ("点击后查看大图。", "Opens the larger picture on a click."),
    ("同一张", "The same one"),
    ("查看时使用的大图。", "The larger picture to view."),
    ("灰底", "Gray"),
    ("加载时显示的内容。", "Shown while loading."),
    ("点击查看", "Click to view"),
    (
        "悬停或聚焦时说明可以打开。",
        "Says on hover or focus that it can be opened.",
    ),
    ("河道与石桥", "River and stone bridge"),
    ("平江路 · 清晨", "Pingjiang Road, early morning"),
    ("加载失败", "Loading failed"),
    (
        "左边可以重新加载，右边改用另一张图片。",
        "The left one can be reloaded. The right one uses another picture.",
    ),
    ("文档封面", "Document cover"),
    (
        "用于消息和文档里的文件。选择和上传文件使用文件上传。",
        "For files in messages and documents. Use file upload to choose and upload files.",
    ),
    (
        "点击文件执行第一项操作，图片打开预览。其他操作在右侧或悬停时显示。",
        "Clicking a file runs its first action, and a picture opens its preview. Other actions are on the right or appear on hover.",
    ),
    (
        "依次访问文件和它的操作。",
        "Visits the files and their actions in order.",
    ),
    ("打开文件或执行操作。", "Opens a file or runs an action."),
    (
        "列表每行高 62，图标 28 × 35。网格每格约 120。一行款固定高度，横向滚动。",
        "List rows are 62 high with icons of 28 × 35. Grid cells are about 120. The strip has a fixed height and scrolls sideways.",
    ),
    (
        "名称、大小、缩略图、状态和可用的操作。",
        "Name, size, thumbnail, state and available actions.",
    ),
    (
        "对哪个文件做什么：Open、Download、Retry 或 Remove。",
        "What to do with which file: Open, Download, Retry or Remove.",
    ),
    (
        "List、Inline、Grid 或 Strip。",
        "List, Inline, Grid or Strip.",
    ),
    ("供辅助功能读取的名称。", "The accessible name."),
    (
        "点击图片时在这里查看大图。",
        "Clicking a picture shows it larger here.",
    ),
    ("组件保存", "Kept by the component"),
    (
        "缩小后的图片。长列表里由宿主保存，滚出再滚回时不用重新缩小。",
        "The reduced pictures. In a long list the host keeps them, so they are not reduced again when they scroll back into view.",
    ),
    (
        "Ready、Uploading、Failed 或 Unavailable。",
        "Ready, Uploading, Failed or Unavailable.",
    ),
    ("未知", "Unknown"),
    (
        "已上传的部分，从 0 到 1。",
        "The part that has been uploaded, from 0 to 1.",
    ),
    ("按状态", "From the state"),
    ("替换状态的说明。", "Replaces the text of the state."),
    ("项目资料.zip", "Project files.zip"),
    ("需求说明.pdf", "Requirements.pdf"),
    ("连接中断，文件已保留", "Connection lost. The file is kept"),
    ("季度研究报告.pdf", "Quarterly research report.pdf"),
    ("平江路.png", "Pingjiang Road.png"),
    (
        "点击文件或它的操作。",
        "Click a file or one of its actions.",
    ),
    ("{}：{}", "{}: {}"),
    ("状态与布局", "States and layouts"),
    (
        "示例不会上传文件。重试、移除和打开都交给宿主处理。",
        "Nothing is uploaded here. The host handles retrying, removing and opening.",
    ),
    ("布局", "Layout"),
    ("季度设计方案", "Quarterly design plan"),
    ("陈宇", "Chen Yu"),
    ("评审中", "Under review"),
    ("最近修改", "Last modified"),
    ("今天 15:42", "Today 15:42"),
    ("语言", "Language"),
    ("简体中文", "Simplified Chinese"),
    ("页面大小", "Page size"),
    ("默认样式", "Default styles"),
    ("兼容模式", "Compatibility mode"),
    ("现代", "Modern"),
    ("共享范围", "Shared with"),
    ("产品设计组", "Product design team"),
    ("离线访问", "Offline access"),
    ("{} 日 评审", "Review on day {}"),
    ("{} 日", "Day {}"),
    (
        "用于面板和卡片里高度有限的内容。整页滚动不需要它。",
        "For content of limited height in panels and cards. Not needed when the whole page scrolls.",
    ),
    (
        "滚动时显示滚动条，可以拖动滑块，或点击空白处跳过去。",
        "The scrollbar shows while scrolling. Drag it, or click beside it to jump.",
    ),
    ("有名称时接收焦点。", "Takes the focus when it has a name."),
    (
        "方向键 / Page Up / Page Down",
        "Arrow keys / Page Up / Page Down",
    ),
    ("滚动内容。", "Scrolls the content."),
    ("滚到开头或结尾。", "Scrolls to the start or the end."),
    (
        "大小由宿主决定。滚动条浮在内容上，不改变内容的宽度。",
        "The host decides the size. The scrollbar floats above the content and does not change its width.",
    ),
    (
        "Vertical、Horizontal 或 Both。",
        "Vertical, Horizontal or Both.",
    ),
    ("滚动时显示", "While scrolling"),
    ("一直显示滚动条。", "Always shows the scrollbar."),
    ("细", "Thin"),
    (
        "较粗的滚动条，便于拖动。",
        "A thicker scrollbar that is easier to drag.",
    ),
    (
        "命名后可以用键盘聚焦和滚动。",
        "With a name, it can be focused and scrolled from the keyboard.",
    ),
    ("内部创建", "Created internally"),
    (
        "从外面读取或改变位置，如 scroll_to_edge。",
        "Reads or changes the position from outside, such as scroll_to_edge.",
    ),
    ("文档属性", "Document properties"),
    (
        "用 Tab 聚焦后，方向键也能滚动。",
        "Once focused with Tab, the arrow keys scroll too.",
    ),
    ("回到开头", "Back to the start"),
    ("跳到结尾", "Jump to the end"),
    ("横向与纵向", "Both directions"),
    (
        "内容比区域大时，两个方向都可以滚动。",
        "Scrolls both ways when the content is larger than the area.",
    ),
    ("排期", "Schedule"),
    (
        "--- a/行程.md\n+++ b/行程.md\n@@ -1,6 +1,7 @@ 第一天\n # 苏州两日行程\n \n-上午九点到达苏州站。\n+上午八点半到达苏州站，先寄存行李。\n+步行去平江路吃早饭。\n 下午参观拙政园。\n 晚上住在观前街附近。\n \n@@ -18,4 +19,3 @@ 第二天\n 上午去虎丘。\n-中午在山塘街吃饭。\n-如果下雨，改去博物馆。\n+下雨时改去博物馆。\n 傍晚返回。\n",
        "--- a/Itinerary.md\n+++ b/Itinerary.md\n@@ -1,6 +1,7 @@ Day one\n # Two days in Suzhou\n \n-Arrive at Suzhou station at 9:00.\n+Arrive at Suzhou station at 8:30 and store the luggage.\n+Walk to Pingjiang Road for breakfast.\n Visit the Humble Administrator's Garden in the afternoon.\n Stay near Guanqian Street.\n \n@@ -18,4 +19,3 @@ Day two\n Visit Tiger Hill in the morning.\n-Have lunch on Shantang Street.\n-If it rains, go to the museum instead.\n+Go to the museum when it rains.\n Return in the evening.\n",
    ),
    (
        " 第 {} 站，停留 {} 分钟。\n",
        " Stop {}, stay for {} minutes.\n",
    ),
    (
        "@@ -1,30 +1,31 @@ 全部站点\n{}-午饭在山塘街。\n+午饭改在平江路。\n+饭后休息半小时。\n{}",
        "@@ -1,30 +1,31 @@ All stops\n{}-Lunch on Shantang Street.\n+Lunch on Pingjiang Road instead.\n+Rest for half an hour afterwards.\n{}",
    ),
    (
        "用于查看一次修改。只显示差异，不会应用它。接受或拒绝修改由宿主提供。",
        "For looking at one change. It only shows the differences and does not apply them. The host offers accepting or rejecting.",
    ),
    (
        "点击 @@ 开头的行收起或展开一处修改。一处修改太长时先显示改动附近的行，点击首尾的提示展开其余的行。较宽的内容可以横向滚动。",
        "Click a line that starts with @@ to collapse or expand a change. A long one shows the lines around what changed first, and the hints at both ends open the rest. Wide content scrolls sideways.",
    ),
    (
        "依次聚焦显示方式、复制按钮和各处修改。",
        "Focuses the view switch, the copy button and each change in turn.",
    ),
    (
        "收起或展开当前的修改。",
        "Collapses or expands the current change.",
    ),
    (
        "行高 24，默认最高 480。只创建看得见的行。",
        "Lines are 24 high, at most 480 in all by default. Only visible lines are created.",
    ),
    (
        "统一差异格式的文本。内容不完整时按原文显示。",
        "Text in the unified diff format. Incomplete text is shown as it is.",
    ),
    ("列表的最大高度。", "Greatest height of the list."),
    (
        "一处修改最先显示的行数，第一处改动总在其中。",
        "Lines shown at first for each change, always including the first difference.",
    ),
    ("一次修改", "One change"),
    (
        "绿色为增加，红色为删除，两列数字是修改前后的行号。",
        "Green is added and red is removed. The two columns are the line numbers before and after.",
    ),
    ("行程.md", "Itinerary.md"),
    ("较长的修改", "A longer change"),
    (
        "先显示改动附近的行，其余的行按需展开。",
        "The lines around the difference show first, the rest on demand.",
    ),
    ("不完整的内容", "Incomplete content"),
    (
        "行数与标题不符时不做猜测，直接显示原文。",
        "When the lines do not match the header, nothing is guessed and the text is shown as it is.",
    ),
    (
        "@@ -1,3 +1,3 @@\n 上午去虎丘。\n-中午在山塘街吃饭。",
        "@@ -1,3 +1,3 @@\n Visit Tiger Hill in the morning.\n-Have lunch on Shantang Street.",
    ),
    (
        "平江路的清晨，桥下还没有船。",
        "Pingjiang Road in the early morning, before any boat reaches the bridge.",
    ),
    ("圆窗里的竹子", "Bamboo in a round window"),
    (
        "拙政园的一处圆窗。",
        "A round window in the Humble Administrator's Garden.",
    ),
    ("傍晚的远山", "Hills at dusk"),
    ("河道与石桥.svg", "River and stone bridge.svg"),
    ("已经移走的图片.png", "Picture that was moved.png"),
    (
        "点击正文中的图片后全屏查看。编辑图片的尺寸和裁切留在原处完成。",
        "Shows a picture from the text full screen. Resize and crop it in its place.",
    ),
    (
        "滚动或双指捏合缩放，放大后拖动查看，双击在适应窗口和放大之间切换。点击空白处关闭。",
        "Scroll or pinch to zoom, and drag once zoomed in. Double-click switches between fitting the window and zooming in. Click an empty area to close.",
    ),
    ("上一张或下一张。", "The previous or next picture."),
    ("放大或缩小。", "Zooms in or out."),
    (
        "适应窗口，或显示原始大小。",
        "Fits the window, or shows the original size.",
    ),
    ("向右旋转 90 度。", "Rotates right by 90 degrees."),
    (
        "焦点在缩略图上时，到第一张或最后一张。",
        "With the focus on the thumbnails, goes to the first or last one.",
    ),
    (
        "关闭，焦点回到打开它的按钮。",
        "Closes it and returns the focus to the button that opened it.",
    ),
    (
        "铺满窗口。按钮 28，触控 44，缩略图 64 × 48。",
        "Fills the window. Buttons 28, or 44 for touch. Thumbnails 64 × 48.",
    ),
    (
        "图片、名称，以及可选的说明、缩略图和底色。用 PreviewImage::read 时，图片进入视野才读取字节。",
        "Picture and name, with an optional description, thumbnail and background. With PreviewImage::read, the data is read only when the picture comes into view.",
    ),
    (
        "从哪一张开始，None 表示关闭。",
        "Which picture to start with. None means closed.",
    ),
    ("由宿主将 open 设为 None。", "The host sets open to None."),
    ("增加向左旋转。", "Adds rotating left."),
    (
        "增加下载，由宿主保存第几张图片的原文件。",
        "Adds downloading. The host saves the original file of that picture.",
    ),
    ("排在最后的其他操作。", "Other actions, placed last."),
    ("查看图片", "Viewing pictures"),
    (
        "从任意一张开始。只有一张图片时不显示切换按钮和缩略图。只解码当前图片和看得见的缩略图，关闭后全部释放。",
        "Start with any of them. A single picture has no arrows or thumbnails. Only the current picture and visible thumbnails are decoded, and everything is released when closed.",
    ),
    ("下载和加载失败", "Downloading, and a failure"),
    (
        "编辑器里的用法：可以向左旋转和下载。第二张图片读不出来，可以重新加载。",
        "As used in the editor, with rotating left and downloading. The second picture cannot be read and can be reloaded.",
    ),
    ("查看两张图片", "View two pictures"),
    (
        "用于需要边看内容边操作的工具，例如查找替换。必须先完成的任务使用对话框。",
        "For tools used while looking at the content, such as find and replace. Use a dialog for tasks that must be finished first.",
    ),
    (
        "拖动标题移动面板，它始终留在所在区域内。面板下方的内容仍可操作。",
        "Drag the title to move the panel. It always stays within its area, and the content below still works.",
    ),
    (
        "在面板内的控件之间移动，也可以离开面板。",
        "Moves between the controls of the panel, and can leave it.",
    ),
    (
        "焦点在面板内时关闭。",
        "Closes the panel when the focus is inside.",
    ),
    (
        "默认宽 340，与区域边缘保持 12。超出区域高度时内容滚动。",
        "340 wide by default, 12 from the edges of the area. The content scrolls when it is higher than the area.",
    ),
    (
        "标题，也是辅助功能读取的名称。",
        "The title, also the accessible name.",
    ),
    (
        "点击关闭或按 Esc 时由宿主隐藏面板。",
        "The host hides the panel after a click on close or Esc.",
    ),
    (
        "宽度。区域较窄时自动缩小。",
        "The width. It shrinks in a narrow area.",
    ),
    ("面板内容。", "Content of the panel."),
    (
        "清晨的河道很安静，适合慢慢走。石桥边的早点铺刚刚开门。",
        "The river is quiet in the early morning, a good time for a slow walk. The breakfast stall by the stone bridge has just opened.",
    ),
    (
        "拖动标题，把面板移到不挡内容的位置。",
        "Drag the title to move the panel out of the way.",
    ),
    ("查找内容", "Find in content"),
    ("在上方输入要查找的文字。", "Type what to find above."),
    (
        "// close 将 self.open 设为 None",
        "// close sets self.open to None",
    ),
];
