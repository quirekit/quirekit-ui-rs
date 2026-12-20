//! The feedback pages.
use super::Words;

pub(super) const WORDS: Words = &[
    ("实底", "Solid"),
    ("外观与颜色", "Looks and colors"),
    (
        "外观决定轻重，颜色决定含义，两者可以任意组合。",
        "The look sets the weight and the color the meaning. They can be combined freely.",
    ),
    (
        "用 ui.sized 设置一次，后面创建的所有控件都会使用这个尺寸。",
        "Set it once with ui.sized. Every control created afterwards uses that size.",
    ),
    ("按钮组与尾部图标", "Button groups and trailing icons"),
    (
        "相关操作连在一起，中间的按钮不显示圆角。",
        "Related actions are joined, and the buttons in the middle have no rounded corners.",
    ),
    ("编辑历史", "Editing history"),
    ("在浏览器中打开", "Open in browser"),
    ("外观、前缀与后缀", "Look, prefix and suffix"),
    (
        "描边用于表单，浅底用于工具栏，无边框用于面板内的搜索。",
        "Outlined for forms, soft for toolbars, and plain for a search field in a panel.",
    ),
    ("多行输入", "Several lines"),
    (
        "按回车换行，内容超出行数后滚动。",
        "Press Enter for a new line. The text scrolls once it has more lines than fit.",
    ),
    ("备注", "Note"),
    (
        "清晨的河道很安静，适合慢慢走。",
        "The river is quiet in the early morning, a good time for a slow walk.",
    ),
    (
        "说明、大尺寸与只读",
        "Description, large size and read-only",
    ),
    (
        "说明文字属于开关，点击也会切换。只读开关保留颜色，但不响应点击。",
        "The description belongs to the switch, so clicking it works too. A read-only switch keeps its color but does not respond.",
    ),
    ("每日备份", "Daily backup"),
    ("在夜间自动运行", "Runs automatically at night"),
    ("大尺寸", "Large size"),
    ("由管理员开启", "Turned on by an administrator"),
    ("网格", "Grid"),
    ("看板", "Board"),
    ("图标与圆角", "Icons and corners"),
    (
        "三组共用同一个值。只显示图标时，文字改为悬停提示。",
        "All three groups share one value. With icons only, the text becomes a tooltip.",
    ),
    ("纵向排列", "Vertical"),
    ("适合放在窄侧栏中。", "Good for a narrow sidebar."),
    ("适合日常文档", "Good for everyday documents"),
    ("高清", "High quality"),
    ("图片保留原始分辨率", "Pictures keep their full resolution"),
    ("带说明的选项", "Options with descriptions"),
    (
        "说明文字属于选项，点击也会选中。",
        "The description belongs to the option, so clicking it selects the option.",
    ),
    ("导出质量", "Export quality"),
    ("提示", "Alert"),
    (
        "留在页面中的消息，直到问题解决。",
        "A message that stays on the page until the problem is solved.",
    ),
    ("轻提示", "Toast"),
    (
        "告知一次操作的结果，随后自动消失。",
        "Reports the result of an action and goes away by itself.",
    ),
    ("进度", "Progress"),
    (
        "用进度条或圆环显示任务完成了多少。",
        "Shows how much of a task is done, as a bar or a ring.",
    ),
    ("骨架屏", "Skeleton"),
    (
        "在内容到达前显示它的大致形状。",
        "Shows the rough shape of content before it arrives.",
    ),
    ("空状态与结果", "Empty states and results"),
    (
        "没有内容或任务结束时，说明下一步。",
        "Says what to do next when there is no content or a task has ended.",
    ),
    (
        "用于需要留在页面上的状态。操作成功这类短消息使用轻提示。",
        "For states that should stay on the page. Use a toast for short messages such as a success.",
    ),
    (
        "提示本身不响应点击，按钮和关闭图标显示手形。",
        "The alert itself takes no clicks. Its buttons and close icon show a hand.",
    ),
    (
        "图标 16，内边距 10 × 12，圆角 8。",
        "Icon 16, padding 10 × 12, radius 8.",
    ),
    (
        "一句话说明发生了什么。",
        "Says what happened in one sentence.",
    ),
    ("原因或解决办法。", "The reason, or how to solve it."),
    (
        "Outline 显示为浮起的白色面板，Solid 用于最紧急的消息。",
        "Outline is a raised white panel. Solid is for the most urgent messages.",
    ),
    (
        "添加解决问题的按钮。",
        "Adds a button that solves the problem.",
    ),
    (
        "显示关闭按钮，由宿主隐藏提示。",
        "Shows a close button. The host hides the alert.",
    ),
    ("新版本已准备好", "A new version is ready"),
    ("文档已通过审阅", "The document has been approved"),
    ("存储空间即将用完", "Storage is almost full"),
    ("两处引用找不到来源", "Two citations have no source"),
    ("说明、操作与关闭", "Description, action and close"),
    (
        "关闭后由宿主记住状态，重置后再次显示。",
        "The host remembers that it was closed. Reset to show it again.",
    ),
    ("已恢复连接", "Connection restored"),
    (
        "本机的修改已经同步。",
        "Your local changes have been synced.",
    ),
    ("暂时无法连接", "Cannot connect right now"),
    (
        "修改已保存在本机，联网后自动同步。",
        "Your changes are saved on this computer and will sync once you are online.",
    ),
    ("重新连接", "Reconnect"),
    ("四种状态", "Four states"),
    (
        "图标和颜色同时表示状态，黑白显示时也能分辨。",
        "Icon and color both show the state, so it can be told apart in black and white.",
    ),
    ("描边与实底", "Outlined and solid"),
    (
        "浮起的面板适合放在内容之上，实底只留给必须立即处理的消息。",
        "The raised panel goes above content. Keep solid for messages that must be handled at once.",
    ),
    ("重启应用后生效。", "Applies after restarting the app."),
    (
        "保存失败，请先导出副本",
        "Saving failed. Export a copy first",
    ),
    (
        "用于不需要处理的结果。需要用户决定时使用对话框。",
        "For results that need no action. Use a dialog when people have to decide.",
    ),
    (
        "指针停在提示上时不会消失。点击右上角关闭。",
        "It stays while the pointer rests on it. Click the top right to close.",
    ),
    (
        "提示不抢走焦点，当前输入不受影响。",
        "A toast does not take the focus, so typing is not interrupted.",
    ),
    (
        "图标 18，字号 13。多条提示依次堆叠。",
        "Icon 18, text 13. Several toasts stack up.",
    ),
    ("操作的结果。", "Result of the action."),
    ("自动消失", "Goes away by itself"),
    ("一直显示到用户关闭。", "Stays until it is closed."),
    ("操作结果", "Results of actions"),
    (
        "点击按钮显示提示，数秒后自动消失。",
        "Click a button to show a toast. It goes away after a few seconds.",
    ),
    ("已保存", "Saved"),
    ("复制链接", "Copy link"),
    ("链接已复制", "Link copied"),
    ("导出失败", "Export failed"),
    (
        "磁盘空间不足，请清理后重试。",
        "Not enough disk space. Free some up and try again.",
    ),
    ("等待关闭", "Waiting to be closed"),
    (
        "固定的提示会一直保留，适合需要稍后查看的内容。",
        "A pinned toast stays. Good for something to look at later.",
    ),
    ("导出文档", "Export document"),
    ("导出完成", "Export finished"),
    ("已存到“下载”文件夹。", "Saved to the Downloads folder."),
    (
        "用于上传和导出。无法得知进度时传入 None，很短的等待使用加载图标。",
        "For uploads and exports. Pass None when the progress is not known, and use a spinner for very short waits.",
    ),
    (
        "进度不响应点击，指针保持不变。",
        "Progress takes no clicks and does not change the pointer.",
    ),
    (
        "进度条高 6，小尺寸 4，大尺寸 10。圆环直径 32、56 或 88。",
        "The bar is 6 high, 4 when small and 10 when large. Rings are 32, 56 or 88 across.",
    ),
    (
        "0 到 1。None 表示进度未知，图形持续移动。",
        "0 to 1. None means not known, and the graphic keeps moving.",
    ),
    (
        "在上方显示名称和右侧说明。",
        "Shows a name above, with a note on the right.",
    ),
    ("显示百分比。", "Shows the percentage."),
    ("线形", "Bar"),
    ("改为圆环。", "Makes it a ring."),
    ("上传进度", "Upload progress"),
    (
        "拖动下方滑块改变进度，进度条平滑跟随。",
        "Drag the slider below to change the progress. The bar follows smoothly.",
    ),
    ("圆环", "Rings"),
    (
        "圆环适合空间有限的位置。三种尺寸都能显示百分比。",
        "Rings suit places with little room. All three sizes can show the percentage.",
    ),
    ("同步", "Sync"),
    ("空间用量", "Storage used"),
    ("完成率", "Done"),
    ("进度未知", "Unknown progress"),
    (
        "系统要求减少动态效果时，图形保持静止。",
        "The graphic stays still when the system asks for reduced motion.",
    ),
    ("正在检查文档", "Checking the document"),
    (
        "用于首次加载的列表和卡片。形状应与真实内容接近，避免加载后跳动。",
        "For lists and cards that load for the first time. Match the shape of the real content, so nothing jumps.",
    ),
    (
        "占位图形不响应点击，指针保持不变。",
        "Placeholders take no clicks and do not change the pointer.",
    ),
    (
        "默认高 14，占满可用宽度，圆角 4。",
        "14 high by default, as wide as the space allows, with a radius of 4.",
    ),
    ("占满", "Full width"),
    ("占位宽度。", "Width of the placeholder."),
    (
        "占位高度，圆形时也是直径。",
        "Height of the placeholder, also the diameter of a circle.",
    ),
    ("矩形", "Rectangle"),
    ("改为圆形，用于头像。", "Makes it a circle, for avatars."),
    ("替换真实内容", "Replacing real content"),
    (
        "关闭开关查看加载后的内容，两种状态高度相同。",
        "Turn off the switch to see the loaded content. Both states have the same height.",
    ),
    (
        "刚刚编辑了“苏州两日行程”",
        "Edited “Two days in Suzhou” just now",
    ),
    ("段落", "Paragraph"),
    (
        "最后一行较短，更接近真实段落。",
        "The last line is shorter, like a real paragraph.",
    ),
    (
        "说明为什么没有内容，并给出一个主要操作。用 .tone 显示任务结果。",
        "Says why there is no content and offers one main action. Use .tone for the result of a task.",
    ),
    (
        "图形不响应点击，按钮显示手形。",
        "The graphic takes no clicks. Buttons show a hand.",
    ),
    (
        "图标底座 48，大尺寸 64。说明文字最宽 360。",
        "The icon sits on 48, or 64 when large. Text is at most 360 wide.",
    ),
    ("当前状态。", "The current state."),
    ("原因或下一步。", "The reason or the next step."),
    (
        "说明内容类型。设置 tone 后默认使用状态图标。",
        "Shows the kind of content. With a tone, the icon of the state is used by default.",
    ),
    ("添加按钮，最多两个。", "Adds buttons, two at most."),
    ("还没有内容", "No content yet"),
    (
        "只给出一个主要操作，次要操作用较轻的按钮。",
        "Offer a single main action, and lighter buttons for the rest.",
    ),
    (
        "重置后回到还没有文档的样子。",
        "Reset to go back to having no documents.",
    ),
    ("还没有文档", "No documents yet"),
    (
        "新建一篇，或导入已有文件。",
        "Create one, or import a file you have.",
    ),
    ("新建文档", "New document"),
    ("未命名文档", "Untitled document"),
    ("导入文件", "Import file"),
    ("导入", "Import"),
    ("任务结果", "Result of a task"),
    (
        "大尺寸用于整页结果。失败时写明怎么解决。",
        "Use the large size for a whole page. After a failure, say how to solve it.",
    ),
    (
        "清晨沿平江路步行，下午去苏州博物馆。",
        "Walk along Pingjiang Road in the early morning, and visit Suzhou Museum in the afternoon.",
    ),
    ("发布成功", "Published"),
    (
        "有链接的人现在可以阅读这篇文档。",
        "Anyone with the link can now read this document.",
    ),
    ("查看文档", "View document"),
    ("历史", "History"),
    ("网址", "URL"),
];
