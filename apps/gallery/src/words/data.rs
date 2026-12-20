//! The data pages.
use super::Words;

pub(super) const WORDS: Words = &[
    ("评论", "Comment"),
    (
        "围绕一段原文讨论，可以回复、修改和解决。",
        "A discussion about a piece of text, with replies, edits and a way to resolve it.",
    ),
    ("林舟", "Lin Zhou"),
    ("陈思", "Chen Si"),
    (
        "这里的发布时间和公告不一致，需要确认。",
        "The release date here does not match the announcement. Please check.",
    ),
    (
        "已与 [@周宁](<https://example.com/people/运营>) 核对，以公告为准。",
        "Checked with [@Zhou Ning](<https://example.com/people/Operations>). Go with the announcement.",
    ),
    ("回复…", "Reply…"),
    ("添加评论…", "Add a comment…"),
    ("输入 @ 查找成员…", "Type @ to find people…"),
    ("设计", "Design"),
    ("产品", "Product"),
    ("周宁", "Zhou Ning"),
    ("运营", "Operations"),
    (
        "用于文档批注和审阅。与正文无关的对话使用聊天组件。",
        "For comments and reviews in a document. Use the chat components for conversations that are not about the text.",
    ),
    (
        "点卡片展开讨论并定位原文。悬停时，时间的位置换成可用的操作。",
        "Click a card to open the discussion and find its text. On hover, actions take the place of the time.",
    ),
    ("发送正在写的内容。", "Sends what you are writing."),
    (
        "提到成员。用上下键选择，Enter 或 Tab 填入。",
        "Mentions someone. Choose with the up and down keys, and insert with Enter or Tab.",
    ),
    (
        "先收起成员列表，再按取消输入。",
        "Closes the list of people first, then cancels the input.",
    ),
    (
        "焦点在作者上时展开讨论。",
        "Opens the discussion when the author has the focus.",
    ),
    (
        "卡片圆角 6，内边距 8 × 12，头像 20。输入框随内容增高，回复最多 4 行，评论最多 6 行。",
        "Radius 6, padding 8 × 12, avatars 20. Fields grow with the text, up to 4 lines for a reply and 6 for a comment.",
    ),
    ("讨论的稳定标识。", "A stable id for the discussion."),
    (
        "第一条是评论本身，其余是回复。",
        "The first is the comment itself, the rest are replies.",
    ),
    (
        "展开、解决、回复、修改、删除或打开成员链接的请求。",
        "A request to open, resolve, reply, edit, delete or follow the link of a person.",
    ),
    ("评论的原文或位置。", "The text or position it is about."),
    (
        "展开全部回复和回复框。",
        "Shows all replies and the reply field.",
    ),
    ("可以解决和重新打开。", "Can be resolved and reopened."),
    ("已经解决。", "Already resolved."),
    ("不能回复", "No replies"),
    (
        "正在写的回复，由宿主保存。",
        "The reply being written, kept by the host.",
    ),
    (
        "正在修改的一条和它的内容。",
        "The message being edited and its text.",
    ),
    (
        "可以提到的成员。可以直接给出，也可以用 CommentPeople::find 在输入后查找。",
        "People who can be mentioned. Pass them directly, or look them up while typing with CommentPeople::find.",
    ),
    (
        "第几条，共几条。展开时显示前后切换。",
        "Which one of how many. Shows previous and next when open.",
    ),
    ("卡片", "Card"),
    ("不带边框，用于列表。", "No border, for use in a list."),
    (
        "不能在这里评论的原因。",
        "Why a comment cannot be added here.",
    ),
    (
        "带标题和提示的浮起卡片，用在文档旁。",
        "A raised card with a title and a hint, for use beside a document.",
    ),
    ("主色", "Primary color"),
    (
        "审阅人的颜色，与正文中的标记一致。",
        "The color of the reviewer, the same as the marks in the text.",
    ),
    (
        "选中后显示前后切换、接受和拒绝。",
        "Shows previous, next, accept and reject when selected.",
    ),
    (
        "只能查看，不能接受或拒绝。",
        "View only, without accept or reject.",
    ),
    (
        "按原文的位置放一张卡片，重叠时下移。",
        "Puts a card at the position of its text, and moves it down when cards overlap.",
    ),
    (
        "新版本将于 10 月 20 日发布",
        "The new version will be released on October 20",
    ),
    ("找到", "Found"),
    ("没有匹配", "No match"),
    ("失败", "Fails"),
    ("一直查找", "Keeps looking"),
    ("模拟结果", "Simulated result"),
    ("打开 {}", "Open {}"),
    ("请补充数据来源。", "Please add the source of the data."),
    (
        "第三季度的增长主要来自海外市场",
        "Growth in the third quarter came mainly from overseas markets",
    ),
    ("目标用户", "Target users"),
    (
        "是否包含企业管理员？",
        "Does this include company administrators?",
    ),
    ("核心场景", "Core scenarios"),
    (
        "建议补一个离线场景。",
        "Consider adding an offline scenario.",
    ),
    ("风险", "Risks"),
    (
        "依赖的接口还没有排期。",
        "The API it depends on has not been scheduled yet.",
    ),
    (
        "项目分三期交付：第一期完成文档编辑，第二期接入审阅与协作，第三期支持离线使用，并在每期结束后留出两周用于试用和修正。",
        "The project is delivered in three phases: document editing first, then review and collaboration, then offline use. Two weeks are set aside after each phase for trials and fixes.",
    ),
    (
        "第二阶段于 11 月上线",
        "Phase two goes live in early November",
    ),
    ("格式", "Format"),
    ("字体：加粗", "Font: bold"),
    ("回复与解决", "Reply and resolve"),
    (
        "输入 @ 可以提到成员。悬停回复，修改或删除自己写的内容。",
        "Type @ to mention someone. Hover a reply to edit or delete what you wrote.",
    ),
    ("写一条评论", "Write a comment"),
    (
        "卡片跟随原文；不带边框的放在列表下方，有内容后显示按钮。",
        "A card follows its text. Without a border it goes below a list, and its buttons appear once it has text.",
    ),
    ("查找成员", "Find people"),
    (
        "成员由服务端提供时，在输入后查找。失败后点击输入框重试。",
        "Looks people up while typing when a server provides them. After a failure, click the field to retry.",
    ),
    (
        "ui.comment_draft(&self.draft, submit, cancel)\n    .mentions(CommentPeople::find(|name, cx| {\n        find_members(name, cx) // 返回 Task<Option<Vec<CommentMention>>>\n    }))",
        "ui.comment_draft(&self.draft, submit, cancel)\n    .mentions(CommentPeople::find(|name, cx| {\n        find_members(name, cx) // returns Task<Option<Vec<CommentMention>>>\n    }))",
    ),
    (
        "已解决、原文已删除，以及不带边框的样子。",
        "Resolved, with its text deleted, and without a border.",
    ),
    ("排在正文旁", "Beside the text"),
    (
        "相邻的两条离得太近，第二张会往下移。点开任意一条。",
        "Two neighbors are too close together, so the second card moves down. Click any of them.",
    ),
    ("修订", "Revision"),
    (
        "谁改了什么。左侧的颜色与正文中的标记一致，选中后可以接受或拒绝，较长的文字可以展开。",
        "Who changed what. The color on the left matches the marks in the text. Select one to accept or reject it, and expand longer text.",
    ),
    (
        "按列对比多条记录，支持排序和选择行。",
        "Compares records by column, with sorting and row selection.",
    ),
    ("树形列表", "Tree"),
    (
        "浏览有层级的内容，例如文件夹。",
        "Browses content with levels, such as folders.",
    ),
    ("列表框", "List box"),
    (
        "直接列出选项，支持单选和多选。",
        "Lists the options directly, for one or several choices.",
    ),
    ("结果列表", "Result list"),
    (
        "查找时列出每处匹配，上万条也不卡。",
        "Lists every match while searching, and stays fast with tens of thousands.",
    ),
    ("折叠面板", "Collapsible"),
    (
        "收起暂时不需要的内容。",
        "Hides content that is not needed right now.",
    ),
    ("步骤条", "Steps"),
    (
        "显示任务分几步，以及现在在哪一步。",
        "Shows how many steps a task has and where you are.",
    ),
    ("分页", "Pagination"),
    (
        "把较长的列表分成多页。",
        "Divides a longer list into pages.",
    ),
    ("面包屑", "Breadcrumb"),
    (
        "显示当前位置，并返回上级。",
        "Shows where you are, and leads back up.",
    ),
    (
        "拖动分隔线调整两侧的宽度。",
        "Drag the divider to change the width of both sides.",
    ),
    ("差异对比", "Diff viewer"),
    (
        "逐行显示两个版本之间的增减。",
        "Shows what was added and removed between two versions, line by line.",
    ),
    ("林知夏", "Lin Zhixia"),
    ("园林预约清单.xlsx", "Garden bookings.xlsx"),
    ("周远", "Zhou Yu"),
    ("旅行照片.pptx", "Travel photos.pptx"),
    ("住宿合同.pdf", "Hotel contract.pdf"),
    ("陈默", "Chen Mo"),
    ("手绘地图.png", "Hand-drawn map.png"),
    ("苏禾", "Su He"),
    (
        "用于需要逐列比较的内容。只有一条记录时使用描述列表。",
        "For content that is compared column by column. Use a description list for a single record.",
    ),
    (
        "点击可排序的列标题切换顺序，点击行选择记录。",
        "Click a sortable title to change the order, and click a row to select it.",
    ),
    (
        "依次聚焦可排序的列标题和整个内容区。",
        "Focuses the sortable titles one by one, then the content as a whole.",
    ),
    (
        "在内容区移动到上一行或下一行。",
        "Moves to the previous or next row of the content.",
    ),
    ("移动一屏。", "Moves by one screen."),
    ("跳到第一行或最后一行。", "Jumps to the first or last row."),
    (
        "切换排序，或选择当前行。",
        "Changes the order, or selects the current row.",
    ),
    (
        "行高 38，触控 52。设置高度后标题固定，内容滚动，各行等高。",
        "Rows are 38 high, or 52 for touch. With a height set, the titles stay, the content scrolls and all rows have the same height.",
    ),
    (
        "标题、宽度、对齐方式和是否可排序。",
        "Title, width, alignment and whether it can be sorted.",
    ),
    ("行数。", "Number of rows."),
    (
        "按位置给出一行的单元格，顺序由宿主决定。",
        "Returns the cells of a row by position. The host decides the order.",
    ),
    (
        "当前排序的列，true 为升序。",
        "The column that is sorted. true is ascending.",
    ),
    (
        "点击可排序的列标题时调用。",
        "Called when a sortable title is clicked.",
    ),
    ("空", "Empty"),
    ("选中的行。", "The selected rows."),
    ("点击行时调用。", "Called when a row is clicked."),
    ("分隔线", "Dividers"),
    (
        "用交替底色代替分隔线。",
        "Uses alternating backgrounds instead of dividers.",
    ),
    (
        "内容区的最大高度。只创建看得见的行，超过一百行时应设置。",
        "Greatest height of the content. Only visible rows are created. Set it for more than a hundred rows.",
    ),
    ("暂无数据", "No data"),
    ("没有记录时显示的文字。", "Shown when there are no records."),
    ("名称", "Name"),
    ("大小", "Size"),
    ("排序与选择", "Sorting and selection"),
    (
        "点击“名称”或“大小”排序，再次点击反转顺序。点击行可以多选。",
        "Click “Name” or “Size” to sort, and again to reverse. Click rows to select several.",
    ),
    ("一万行", "Ten thousand rows"),
    (
        "列标题保持可见。只创建看得见的行，滚动与行数无关。",
        "The titles stay in view. Only visible rows are created, so scrolling does not depend on their number.",
    ),
    ("没有记录", "No records"),
    (
        "说明为什么为空，列标题仍然保留。",
        "Says why it is empty. The titles stay.",
    ),
    ("没有符合条件的文件", "No matching files"),
    ("第 {} 卷", "Volume {}"),
    ("第 {} 篇", "Chapter {}"),
    ("旅行", "Travel"),
    ("苏州两日行程", "Two days in Suzhou"),
    ("环湖路线", "Around the lake"),
    ("茶园预约", "Tea garden booking"),
    ("工作", "Work"),
    ("年度计划", "Plan for the year"),
    ("已归档", "Archived"),
    (
        "用于文件夹和目录。只有一层时使用列表框。",
        "For folders and outlines. Use a list box for a single level.",
    ),
    (
        "点击箭头展开或收起，点击文字选择。两个操作互不影响。",
        "Click the arrow to expand or collapse, and the text to select. The two do not affect each other.",
    ),
    (
        "选择上一行或下一行，跳过禁用项。",
        "Selects the previous or next row, skipping disabled ones.",
    ),
    (
        "展开当前项，已展开时进入第一个子项。",
        "Expands the current item, or enters its first child when already expanded.",
    ),
    (
        "收起当前项，已收起时回到上级。",
        "Collapses the current item, or returns to its parent when already collapsed.",
    ),
    (
        "行高 32，触控 44。每级缩进 16。",
        "Rows are 32 high, or 44 for touch. Each level is indented by 16.",
    ),
    (
        "每项有不随名称变化的 key，可嵌套子项。内容多时保存 Rc，避免每次重建。",
        "Each has a key that does not change with its name, and can have children. Keep an Rc for large trees, to avoid building them every time.",
    ),
    ("已展开的 key。", "Keys of the expanded items."),
    (
        "请求展开或收起一项。",
        "Asks to expand or collapse an item.",
    ),
    ("请求选择一项。", "Asks to select an item."),
    ("当前选中的 key。", "Key of the selected item."),
    (
        "不显示层级参考线。",
        "Hides the guide lines between levels.",
    ),
    ("底色", "Background"),
    (
        "选中的行只用强调色文字标出，用于大纲。",
        "Marks the selected row only with the accent color of its text, for outlines.",
    ),
    (
        "最大高度。只创建看得见的行。",
        "Greatest height. Only visible rows are created.",
    ),
    (
        "外层滚动区的句柄。选中的行改变时滚入视野。设置 height 后不需要。",
        "Handle of the scroll area around it. A newly selected row scrolls into view. Not needed with height.",
    ),
    ("文件夹", "Folders"),
    (
        "点击箭头展开，点击名称选择。聚焦后可以只用方向键浏览。",
        "Click an arrow to expand and a name to select. Once focused, the arrow keys are enough.",
    ),
    (
        "当前行只用强调色文字标出。",
        "Marks the current row only with the accent color of its text.",
    ),
    ("一万项", "Ten thousand items"),
    (
        "只创建看得见的行。方向键移动时，选中的行会滚入视野。",
        "Only visible rows are created. The selected row scrolls into view as you move with the arrow keys.",
    ),
    (
        "空间充足、希望选项始终可见时使用。空间有限时使用下拉选择。",
        "Use it with enough room, when the options should always be visible. Use a select when room is limited.",
    ),
    (
        "点击一行选择，禁用项显示禁止符号。",
        "Click a row to select it. Disabled items show a no sign.",
    ),
    (
        "整个列表只有一个停靠点。",
        "The whole list is a single stop.",
    ),
    (
        "移动高亮，跳过禁用项。",
        "Moves the highlight and skips disabled items.",
    ),
    ("选择高亮的一行。", "Selects the highlighted row."),
    (
        "单行高 28，带说明时约 46。面板圆角 10。",
        "Rows are 28 high, or about 46 with a description. The panel has a radius of 10.",
    ),
    ("可带图标和说明。", "Can have an icon and a description."),
    (
        "选中的值，单选时最多一项。",
        "The selected values, at most one for a single choice.",
    ),
    (
        "接收点击的值。替换即单选，切换即多选。",
        "Receives the clicked value. Replace the value for one choice, or toggle it for several.",
    ),
    (
        "最大高度，超出后滚动。",
        "Greatest height, scrolling beyond that.",
    ),
    ("仅自己", "Only me"),
    ("其他人无法打开", "Nobody else can open it"),
    ("团队成员", "Team members"),
    ("同一团队的人可以编辑", "People in the same team can edit"),
    ("任何人", "Anyone"),
    ("有链接就能阅读", "Anyone with the link can read"),
    ("修改时间", "Modified"),
    ("标签", "Tags"),
    ("访问权限", "Who has access"),
    (
        "说明文字帮助比较各个选项。",
        "Descriptions help to compare the options.",
    ),
    ("选择多列", "Choose several columns"),
    (
        "宿主在回调中切换每一项，就成为多选列表。",
        "It becomes a list with several choices when the host toggles each item in the callback.",
    ),
    ("显示的列", "Visible columns"),
    (
        "放在查找框下方，列出每处匹配。让用户挑选选项时使用列表框。",
        "Goes below a search field and lists every match. Use a list box to let people pick options.",
    ),
    (
        "点击一行跳到那一处，焦点留在查找框里。",
        "Click a row to go to that match. The focus stays in the search field.",
    ),
    (
        "行高 28，字号 12，最高 320，超出后滚动。没有结果时不占位置。",
        "Rows 28 high, text 12, at most 320 high and scrolling beyond that. Takes no room without results.",
    ),
    ("共有多少行。", "Total number of rows."),
    (
        "当前的一行，用底色标出，改变时滚到可见处。",
        "The current row, marked with a background and scrolled into view when it changes.",
    ),
    (
        "一行的内容，只为看得见的行调用。",
        "Content of a row. Called only for visible rows.",
    ),
    (
        "接收点击的是第几行。",
        "Receives the index of the clicked row.",
    ),
    ("一万处匹配", "Ten thousand matches"),
    (
        "用按钮前后切换，当前的一行会滚入视野。",
        "Move back and forth with the buttons. The current row scrolls into view.",
    ),
    ("上一个", "Previous"),
    ("下一个", "Next"),
    ("查找结果", "Search results"),
    ("第 {} 段，正文里的", "Paragraph {}, the "),
    ("文档", "document"),
    (
        "{}文档可以导出为其他格式，也可以多人编辑",
        "{}document can be exported to other formats and edited by several people",
    ),
    (
        "用于高级设置和常见问题。常用内容应始终显示。",
        "For advanced settings and frequent questions. Content that is needed often should always be visible.",
    ),
    (
        "整行标题都可以点击，箭头随状态转动。",
        "The whole title can be clicked, and the arrow turns with the state.",
    ),
    (
        "标题行高 32，触控 48。内容与标题文字对齐。",
        "The title is 32 high, or 48 for touch. The content lines up with the text of the title.",
    ),
    ("说明收起的内容。", "Says what is hidden."),
    (
        "是否展开，由宿主保存。",
        "Whether it is expanded, kept by the host.",
    ),
    (
        "接收下一状态。只允许展开一项时，由宿主收起其他项。",
        "Receives the next state. To allow only one at a time, the host collapses the others.",
    ),
    ("标题右侧的摘要。", "Summary to the right of the title."),
    ("标题前的图标。", "Icon before the title."),
    ("透明", "Transparent"),
    ("每项使用浮起的底面。", "Gives each item a raised surface."),
    ("A4，纵向", "A4, portrait"),
    (
        "页边距上下 2.54 厘米，左右 3.18 厘米。",
        "Margins of 2.54 cm above and below, and 3.18 cm on the sides.",
    ),
    ("页眉与页脚", "Headers and footers"),
    ("已启用", "On"),
    (
        "奇偶页使用相同的页眉，页脚显示页码。",
        "Odd and even pages share a header. The footer shows the page number.",
    ),
    ("打印选项", "Print options"),
    ("双面", "Two-sided"),
    (
        "按长边翻页，草稿模式关闭。",
        "Flipped on the long edge, with draft mode off.",
    ),
    ("离线时能编辑吗？", "Can I edit offline?"),
    (
        "可以。修改保存在本机，联网后自动同步。",
        "Yes. Changes are kept on this computer and synced once you are online.",
    ),
    ("可以恢复旧版本吗？", "Can I restore an older version?"),
    (
        "可以。打开版本记录，选择时间点后恢复。",
        "Yes. Open the version history, choose a time and restore it.",
    ),
    ("设置分组", "Groups of settings"),
    (
        "各组可以同时展开，右侧摘要让收起的内容仍有信息。",
        "Groups can be open together. The summary on the right keeps collapsed ones informative.",
    ),
    ("一次展开一项", "One at a time"),
    (
        "展开新的一项时，宿主收起原来的内容。",
        "When another one opens, the host collapses the current one.",
    ),
    (
        "用于三到五步的任务。步骤更多时分成几个阶段。",
        "For tasks of three to five steps. Divide longer ones into stages.",
    ),
    (
        "绑定回调后，可以点击已完成的步骤返回。后面的步骤不能点击。",
        "With a callback, finished steps can be clicked to go back. Later steps cannot.",
    ),
    (
        "序号圆 24，连线宽 2。窄窗口适合纵向排列。",
        "Circles of 24 and lines of 2. Use the vertical layout in narrow windows.",
    ),
    (
        "标题、说明和是否失败。",
        "Title, description and whether it failed.",
    ),
    (
        "当前步骤，从 0 开始。等于总数时表示全部完成。",
        "The current step, starting at 0. When it equals the total, everything is done.",
    ),
    (
        "改为纵向，说明文字有更多空间。",
        "Stacks the steps, with more room for descriptions.",
    ),
    (
        "点击已完成的步骤时调用。",
        "Called when a finished step is clicked.",
    ),
    ("重新开始", "Start again"),
    ("下一步", "Next step"),
    ("选择文件", "Choose a file"),
    ("核对内容", "Check the content"),
    ("完成导入", "Finish the import"),
    ("导入向导", "Import guide"),
    (
        "点击下一步前进，点击已完成的步骤返回。",
        "Click Next step to go on, or a finished step to go back.",
    ),
    ("纵向与失败", "Vertical, with a failure"),
    (
        "失败的步骤用图标和颜色标出，说明写明原因。",
        "A failed step is marked with an icon and a color, and its description says why.",
    ),
    ("检查拼写", "Check spelling"),
    ("没有发现问题", "No problems found"),
    ("检查链接", "Check links"),
    ("2 个链接无法打开", "2 links cannot be opened"),
    ("处理完问题后继续", "Continue after fixing the problems"),
    (
        "用于需要记住位置的列表。浏览动态等内容时连续滚动更自然。",
        "For lists where people need to remember the place. Continuous scrolling feels more natural for feeds.",
    ),
    (
        "点击页码或箭头。到达两端时箭头显示禁止符号。",
        "Click a page number or an arrow. At either end the arrow shows a no sign.",
    ),
    (
        "每个页码与按钮同高，间隔 2。宽度不够时换行。",
        "Page numbers are as high as buttons, 2 apart. They wrap when the width is not enough.",
    ),
    ("当前页，从 1 开始。", "The current page, starting at 1."),
    ("总页数。", "Total number of pages."),
    ("接收要打开的页码。", "Receives the page to open."),
    (
        "最多显示几个页码，其余用省略号代替。",
        "The most page numbers to show. An ellipsis stands for the rest.",
    ),
    ("页码", "Page numbers"),
    (
        "只显示当前页和总页数。",
        "Shows only the current page and the total.",
    ),
    (
        "省略号随当前页移动，首页和末页始终可见。",
        "The ellipsis moves with the current page. The first and last pages are always visible.",
    ),
    ("紧凑布局", "Compact layout"),
    (
        "空间有限时只显示当前页和总页数。",
        "Shows only the current page and the total when room is limited.",
    ),
    (
        "用于层级较深的页面。只有一层时不需要。",
        "For pages that are several levels deep. Not needed for a single level.",
    ),
    (
        "上级页面悬停时显示浅底色，当前页面不能点击。",
        "Parent pages get a light background on hover. The current page cannot be clicked.",
    ),
    ("依次聚焦上级页面。", "Focuses the parent pages one by one."),
    ("打开聚焦的页面。", "Opens the focused page."),
    (
        "字号跟随控件尺寸，箭头 14。空间不足时换行。",
        "Text follows the size of the controls, arrows are 14. Wraps when room is short.",
    ),
    (
        "从最上级到当前页面的名称。",
        "Names from the top level to the current page.",
    ),
    (
        "接收点击的位置，从 0 开始。",
        "Receives the clicked position, starting at 0.",
    ),
    ("不限", "No limit"),
    (
        "最多显示几项，中间部分用省略号代替。",
        "The most items to show. An ellipsis stands for those in the middle.",
    ),
    ("空间", "Space"),
    ("江南", "Jiangnan"),
    ("两日行程", "Two-day trip"),
    ("返回上级", "Go back up"),
    (
        "点击任意上级，路径随之缩短。重置后恢复。",
        "Click any level and the path gets shorter. Reset to restore it.",
    ),
    ("折叠中间层级", "Fold the middle levels"),
    (
        "保留最上级和离当前页面最近的几级。",
        "Keeps the top level and those closest to the current page.",
    ),
    (
        "用于侧栏加正文、源码加预览。两侧同样重要时才允许调整。",
        "For a sidebar beside text, or source beside a preview. Allow resizing only when both sides matter equally.",
    ),
    (
        "移到分隔线上时指针变为调整形状，拖动改变宽度。",
        "The pointer changes to a resize shape over the divider. Drag to change the width.",
    ),
    (
        "分隔线宽 1，可拖动的范围更宽。每栏可以设置最小和最大宽度。",
        "The divider is 1 wide, and the area to drag is wider. Each pane can have a least and greatest width.",
    ),
    (
        "Horizontal 左右分栏，Vertical 上下分栏。",
        "Horizontal for left and right, Vertical for above and below.",
    ),
    (
        "用 resizable_panel() 创建，可设置 size 和 size_range。",
        "Create with resizable_panel(), with size and size_range.",
    ),
    ("侧栏与正文", "Sidebar and text"),
    (
        "拖动中间的分隔线。侧栏最窄 100，最宽 220。",
        "Drag the divider in the middle. The sidebar is 100 to 220 wide.",
    ),
    ("上下分栏", "Above and below"),
    (
        "适合编辑区加结果区。",
        "Suits an editor with results below it.",
    ),
    ("预览", "Preview"),
];
