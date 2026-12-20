//! The forms pages.
use super::Words;

pub(super) const WORDS: Words = &[
    ("表单", "Form"),
    (
        "检查填写的内容，提交并指出哪里需要修改。",
        "Checks what was entered, submits it and points out what to change.",
    ),
    ("字段组", "Field group"),
    (
        "把相关的字段放在同一个标题下。",
        "Puts related fields below one title.",
    ),
    ("选项选择器", "Choice picker"),
    (
        "在单独的面板里挑选，确认后生效。",
        "Choose in a panel of its own, applied once confirmed.",
    ),
    ("动作面板", "Action sheet"),
    (
        "从屏幕底部列出几项操作，适合手指点按。",
        "Lists a few actions at the bottom of the screen, easy to tap with a finger.",
    ),
    ("季度设计回顾", "Quarterly design review"),
    (
        "记录本季度的设计决策与下一步计划。",
        "The design decisions of this quarter and the plan for the next step.",
    ),
    (
        "标题至少需要 4 个字符",
        "The title needs at least 4 characters",
    ),
    ("简介", "Summary"),
    (
        "网络连接中断，内容已保留，请重试",
        "Connection lost. Your content is kept. Please try again",
    ),
    ("这个标题已经被使用", "This title is already in use"),
    (
        "无法连接服务器，请稍后重试",
        "Cannot reach the server. Please try again later",
    ),
    ("这个名称已经被使用", "This name is already in use"),
    ("项目名称", "Project name"),
    (
        "用于需要一起检查和保存的几个字段。改动立即生效的设置不需要表单。",
        "For several fields that are checked and saved together. Settings that apply at once need no form.",
    ),
    (
        "提交时检查全部字段，光标回到第一个需要修改的字段。保存期间不会重复提交。",
        "Submitting checks every field and returns to the first one that needs a change. It cannot be submitted twice while saving.",
    ),
    (
        "依次访问字段和按钮。离开字段时检查它的内容。",
        "Visits the fields and buttons in order. Leaving a field checks it.",
    ),
    (
        "在单行输入框中提交，在多行文本中换行。",
        "Submits from a single-line field, and starts a new line in a longer text.",
    ),
    (
        "字段之间和字段到按钮间距 12，按钮之间 6。宽度占满，由外层限制。",
        "12 between fields and before the buttons, 6 between buttons. Fills the width, limited from outside.",
    ),
    (
        "字段、规则和提交方法。填写的内容仍由宿主保存。",
        "Fields, rules and how to submit. The host still keeps the values.",
    ),
    ("在字段下方加入按钮。", "Adds buttons below the fields."),
    ("选填", "Optional"),
    (
        "必填，并标上星号。回调说明内容是否为空。",
        "Required, with an asterisk. The callback says whether it is empty.",
    ),
    (
        "返回需要修改的原因。可以加多条，先出现的优先。",
        "Returns what needs to change. Add several and the first one found comes first.",
    ),
    (
        "需要等待的规则，例如查重名。前面的规则都通过后才执行，内容改动后丢弃旧结果。Err 表示没能检查。",
        "A rule that takes time, such as checking for a name in use. Runs after the rules before it pass. Old results are dropped when the value changes. Err means it could not be checked.",
    ),
    (
        "离开字段 Blur、每次改动 Change，或只在提交时 Submit。有错误的字段随改动重新检查。",
        "Blur when leaving the field, Change on every change, or Submit only when submitting. A field with an error is checked again as it changes.",
    ),
    (
        "这些字段改动后重新检查。",
        "Checks this field again when those fields change.",
    ),
    (
        "没有保存的原因：整体的显示在按钮上方，单个字段的显示在字段下方。",
        "Why it was not saved. Shown above the buttons for the whole form, and below the field for a single one.",
    ),
    ("最近保存：{}", "Last saved: {}"),
    ("尚未保存", "Not saved yet"),
    ("至少 4 个字符。", "At least 4 characters."),
    (
        "可选，简要说明文档内容。",
        "Optional. A short description of the document.",
    ),
    ("保存文档", "Save document"),
    ("恢复初始值", "Restore initial values"),
    ("保存成功", "Saves"),
    ("网络中断", "Connection lost"),
    ("标题重复", "Title in use"),
    ("同一空间内不能重名。", "Must be unique within the space."),
    ("创建项目", "Create project"),
    ("模拟断网", "Simulate being offline"),
    ("检查与保存", "Checking and saving"),
    (
        "清空标题后离开，或提交，查看提示。也可以模拟保存失败。",
        "Clear the title and leave the field, or submit, to see the message. You can also simulate a failure.",
    ),
    ("等待检查结果", "Waiting for a check"),
    (
        "离开字段或提交时查重名。等待期间继续输入，会按新的内容重新检查。",
        "Checks for a name in use when you leave the field or submit. Keep typing while it waits and the new text is checked.",
    ),
    (
        "用于同属一件事的几个字段，如收货地址。只有一个字段时不需要分组。",
        "For several fields about one thing, such as an address. A single field needs no group.",
    ),
    (
        "标题和说明不响应点击。停用时组内的控件也要停用。",
        "The title and description take no clicks. Disable the controls inside as well when the group is disabled.",
    ),
    (
        "依次访问组内的控件，分组本身不接收焦点。",
        "Visits the controls of the group in order. The group itself takes no focus.",
    ),
    (
        "标题 14 半粗，说明 12。内容间距 12，描边款内边距 16、圆角 6。",
        "Title 14 semibold, description 12. 12 between contents. With a border, padding 16 and radius 6.",
    ),
    (
        "分组的标题，也供辅助功能读取。",
        "Title of the group, also read by assistive technology.",
    ),
    (
        "整组的问题，替换说明。",
        "A problem with the whole group. Replaces the description.",
    ),
    ("无边框", "No border"),
    ("四周加边框。", "Adds a border around it."),
    ("上下排列", "Stacked"),
    (
        "内容横向排列，放不下时换行。",
        "Arranges the content side by side, wrapping when it does not fit.",
    ),
    ("显示标题", "Title shown"),
    (
        "只让辅助功能读取标题。",
        "Only assistive technology reads the title.",
    ),
    (
        "标题右侧的内容，如状态。",
        "Content to the right of the title, such as a status.",
    ),
    ("内容之间的距离。", "Distance between the contents."),
    (
        "标题变灰。控件由宿主停用。",
        "Grays out the title. The host disables the controls.",
    ),
    ("至少选择一项权限", "Choose at least one permission"),
    ("相关的字段", "Related fields"),
    (
        "说明写在标题下面，不用在每个字段重复。",
        "The description goes below the title, so fields need not repeat it.",
    ),
    (
        "这些信息会显示在文档列表和分享页面。",
        "These details show in the list of documents and on the sharing page.",
    ),
    ("负责人", "Owner"),
    (
        "横向与整组的错误",
        "Side by side, with an error for the group",
    ),
    (
        "取消所有选项，查看整组的提示。",
        "Clear every option to see the message for the group.",
    ),
    ("协作者可以", "Collaborators can"),
    ("查看权限始终保留。", "Permission to view is always kept."),
    ("在同一屏幕中展示更多内容", "Shows more on the same screen"),
    ("舒适", "Comfortable"),
    (
        "为文字与操作保留适当间距",
        "Leaves suitable room around text and actions",
    ),
    (
        "适合触摸操作与长时间阅读",
        "Good for touch and for reading longer",
    ),
    ("当前空间暂未开放", "Not open in this space yet"),
    ("视觉、交互与体验", "Visuals, interaction and experience"),
    ("研究", "Research"),
    ("访谈与调研结论", "Interviews and findings"),
    ("研发", "Engineering"),
    ("技术实现与协作", "Technical work and collaboration"),
    ("市场", "Marketing"),
    ("内容推广与活动", "Promotion and events"),
    ("归档", "Archive"),
    ("当前不可添加", "Cannot be added right now"),
    (
        "用于选项带说明、需要比较，或要一次选好几项的情况。只有几个短选项时用下拉选择。",
        "For options with descriptions that need comparing, or for choosing several at once. Use a select for a few short options.",
    ),
    (
        "单选点一下就生效。多选先勾选，再点“完成”。点击外部或“取消”不改变原来的值。",
        "For one choice, a click applies it. For several, check them and click “Done”. A click outside or “Cancel” keeps the earlier value.",
    ),
    (
        "打开面板，或选择高亮的选项。",
        "Opens the panel, or selects the highlighted option.",
    ),
    (
        "在选项间移动，搜索框保持焦点。",
        "Moves between the options while the search field keeps the focus.",
    ),
    ("跳到第一项或最后一项。", "Jumps to the first or last item."),
    (
        "关闭面板，保留原来的值。",
        "Closes the panel and keeps the earlier value.",
    ),
    (
        "桌面面板宽 320，列表过长时滚动。手指操作时从底部滑出。",
        "320 wide on the desktop, scrolling when the list is long. With touch it slides up from the bottom.",
    ),
    (
        "面板标题，也是没有选择时按钮的文字。",
        "Title of the panel, and the text of the button when nothing is selected.",
    ),
    (
        "标签、说明、图标和停用状态。",
        "Label, description, icon and whether it is disabled.",
    ),
    (
        "当前的值。不在选项里的值会保留。",
        "The current value. Values that are not among the options are kept.",
    ),
    (
        "接收确认后的全部值。",
        "Receives all values once confirmed.",
    ),
    ("单选", "One choice"),
    (
        "可以选多项，确认后生效。",
        "Allows several choices, applied once confirmed.",
    ),
    ("单选也需要确认。", "A single choice needs confirming too."),
    ("按标签和说明搜索。", "Searches labels and descriptions."),
    ("本地搜索", "Local search"),
    (
        "由宿主搜索，配合 .loading 和 .search_error。",
        "The host searches, together with .loading and .search_error.",
    ),
    (
        "加入一组有标题的选项。",
        "Adds a group of options with a title.",
    ),
    ("正在保存：面板保持打开。", "Saving: the panel stays open."),
    (
        "没有保存的原因，按钮变为“重试”。",
        "Why it was not saved. The button becomes “Retry”.",
    ),
    ("显示密度", "Density"),
    (
        "选择适合当前屏幕的内容间距。",
        "Choose the spacing that suits your screen.",
    ),
    ("选择标签", "Choose tags"),
    (
        "可选择多个标签，完成后统一保存。",
        "Choose several tags and save them together.",
    ),
    (
        "没有编辑权限，标签未改变",
        "You cannot edit this document. The tags did not change",
    ),
    ("选择一项", "Choose one"),
    (
        "点一下就生效，并关闭面板。",
        "One click applies it and closes the panel.",
    ),
    ("选择多项", "Choose several"),
    (
        "可以搜索。打开“模拟失败”，查看提示和重试。",
        "Can be searched. Turn on “Simulate a failure” to see the message and retry.",
    ),
    (
        "用于手机和平板上的几项操作。桌面上用菜单；需要填写内容时用对话框。",
        "For a few actions on phones and tablets. Use a menu on the desktop, and a dialog when something must be entered.",
    ),
    (
        "从底部滑出，点一项执行并由宿主关闭。点击外部或“取消”关闭，不执行操作。",
        "Slides up from the bottom. Tap an action to run it, and the host closes it. A tap outside or “Cancel” closes it without doing anything.",
    ),
    ("焦点只在面板内循环。", "The focus stays within the panel."),
    ("执行当前操作。", "Runs the current action."),
    (
        "关闭面板，焦点回到打开前的位置。",
        "Closes the panel and returns the focus to where it was.",
    ),
    (
        "内容最宽 640，居中。每项高不低于 44，取消按钮高 44。过长时列表滚动。",
        "At most 640 wide and centered. Rows and the cancel button are at least 44 high. A long list scrolls.",
    ),
    ("面板的标题。", "Title of the panel."),
    (
        "是否打开。每次渲染都要放入元素树，由它播放动画和恢复焦点。",
        "Whether it is open. Render it every time, so it can animate and restore the focus.",
    ),
    ("请求关闭。", "Asks to close it."),
    (
        "加入一组操作，组间有分隔线。",
        "Adds a group of actions, with a divider between groups.",
    ),
    (
        "加入一组操作，可以用 label 加标题。",
        "Adds a group of actions, with a title through label.",
    ),
    (
        "说明、图标、危险操作的颜色和停用。",
        "Description, icon, color of a risky action and whether it is disabled.",
    ),
    (
        "正在执行：面板不能关闭。",
        "In progress: the panel cannot be closed.",
    ),
    ("没有完成的原因。", "Why it was not finished."),
    ("项目文件操作", "Project file actions"),
    (
        "查看协作记录或管理当前文档。",
        "View the collaboration history or manage this document.",
    ),
    ("标记待审", "Mark for review"),
    ("查看版本记录", "View version history"),
    ("协作", "Collaboration"),
    ("移动到团队目录", "Move to a team folder"),
    ("需要团队编辑权限", "Needs permission to edit in the team"),
    ("可在回收站恢复", "Can be restored from the recycle bin"),
    ("文档管理", "Document management"),
    ("尚未选择", "Nothing chosen yet"),
    ("分组的操作", "Grouped actions"),
    (
        "不能使用的操作说明原因，危险操作放在最后。",
        "Actions that are not available say why. Risky ones come last.",
    ),
    ("打开分组操作", "Open grouped actions"),
    ("最近动作：{}", "Last action: {}"),
    (
        "同级唯一且稳定。重新渲染时沿用同一个标识。",
        "Unique among siblings and stable. Use the same id on every render.",
    ),
    ("按组件", "From the component"),
    (
        "Neutral、Primary、Info、Success、Warning 或 Danger。",
        "Neutral, Primary, Info, Success, Warning or Danger.",
    ),
    (
        "浅底 Soft，描边 Outline，或实底 Solid。",
        "Soft, Outline or Solid.",
    ),
    (
        "保持当前值，阻止点击和键盘操作。",
        "Keeps the current value and blocks clicks and keys.",
    ),
    (
        "从 Xs 到 Xl 共五档，作用于之后创建的控件。",
        "Five sizes from Xs to Xl, for the controls created afterwards.",
    ),
    (
        "// 返回 Task<Result<(), FormFailure>>",
        "// returns Task<Result<(), FormFailure>>",
    ),
    (
        "// 返回 Task<Result<Option<SharedString>, SharedString>>",
        "// returns Task<Result<Option<SharedString>, SharedString>>",
    ),
];
