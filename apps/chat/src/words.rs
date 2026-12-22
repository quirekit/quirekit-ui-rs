//! Chinese text of these pages with its English.
use quirekit_gallery::Words;

pub const WORDS: Words = &[
    ("对话", "Conversation"),
    ("消息列表", "Message list"),
    (
        "显示一段对话，新内容到达时停在末尾。",
        "Shows a conversation and stays at the end as new content arrives.",
    ),
    ("消息与步骤", "Messages and steps"),
    (
        "消息由文字、思考、工具、确认和提问等片段组成。",
        "A message is made of text, thinking, tools, confirmations and questions.",
    ),
    ("消息输入框", "Message composer"),
    (
        "写消息，带附件、提及和指令。",
        "Writes messages with attachments, mentions and commands.",
    ),
    (
        "用于任何长度的对话。只排可见的消息，离开较远的会释放。消息、发送和历史都由宿主提供。",
        "For conversations of any length. Only visible messages are laid out, and distant ones are released. The host provides messages, sending and history.",
    ),
    (
        "向上滚动后不再跟随，点击“回到最新”恢复。历史消息的操作在悬停时出现。",
        "Stops following when you scroll up. Click “Back to latest” to resume. Actions of earlier messages appear on hover.",
    ),
    (
        "内容宽 768，消息间距 24，用户气泡最宽 640，圆角 12。",
        "Content is 768 wide with 24 between messages. Bubbles of the user are at most 640 wide with a radius of 12.",
    ),
    (
        "由宿主创建。用 set、push、prepend、update 和 append 修改消息，用 cx.subscribe 接收 ChatEvent。",
        "Created by the host. Change messages with set, push, prepend, update and append, and receive ChatEvent with cx.subscribe.",
    ),
    (
        "More 时在顶部显示“加载更早消息”，Loading 时显示进度。",
        "More shows “Load earlier messages” at the top, Loading shows progress.",
    ),
    (
        "把指定标识的消息滚到顶部。scroll_to_latest 回到末尾。",
        "Scrolls the message with that id to the top. scroll_to_latest returns to the end.",
    ),
    ("完整对话", "A whole conversation"),
    (
        "发送一句话，看思考、工具、确认和回答依次到达。内容是预先写好的，没有连接模型。",
        "Send something and watch thinking, tools, a confirmation and the answer arrive. The content is prepared, with no model connected.",
    ),
    (
        "单独放进面板或卡片时使用。对话使用消息列表。",
        "For a single message in a panel or card. Use the message list for conversations.",
    ),
    (
        "点击步骤展开详情，文字可以选中。",
        "Click a step to see its details. The text can be selected.",
    ),
    (
        "片段间距 12，步骤之间 4。步骤字号 12，确认和提问的内边距 14 × 16。",
        "12 between parts and 4 between steps. Steps have text of 12, and confirmations and questions a padding of 14 × 16.",
    ),
    (
        "Message::user 或 Message::assistant，用 .part 按顺序加入片段。",
        "Message::user or Message::assistant, with parts added in order through .part.",
    ),
    (
        "操作是否一直显示。否则在悬停时出现。",
        "Whether the actions always show. Otherwise they appear on hover.",
    ),
    (
        "点击操作、允许、提交回答、打开来源等都从这里报告。",
        "Reports actions, permissions, answers, opened sources and so on.",
    ),
    ("步骤的状态", "States of a step"),
    (
        "失败和等待会改变颜色与图标，错误在收起时也能看到。",
        "A failure or a wait changes the color and icon, and the error shows even when collapsed.",
    ),
    ("确认与提问", "Confirming and asking"),
    (
        "点击后只报告结果，宿主更新数据后才变成已允许或已回答。",
        "A click only reports the result. It shows as allowed or answered once the host updates the data.",
    ),
    ("单个片段", "A single part"),
    (
        "不需要消息时直接放置。",
        "Use it directly when no message is needed.",
    ),
    (
        "先核对数据，再改写结论。",
        "Check the figures first, then rewrite the conclusion.",
    ),
    ("监测数据.xlsx", "Monitoring data.xlsx"),
    (
        "江南水系年度调查报告（终稿）.docx",
        "Annual survey of Jiangnan rivers (final).docx",
    ),
    ("河道治理方案.pdf", "River restoration plan.pdf"),
    ("现场录像.mov", "Site recording.mov"),
    ("超过 20 MB", "Larger than 20 MB"),
    (
        "写消息并发送。草稿由组件保留，发送成功后由宿主清空。",
        "Writes and sends messages. The component keeps the draft, and the host clears it after sending.",
    ),
    (
        "点击空白处开始输入。可以拖入文件。",
        "Click an empty area to start typing. Files can be dropped in.",
    ),
    (
        "发送。输入法组字时只确认候选字，生成中只换行。",
        "Sends. While an input method is composing it only confirms, and while an answer is running it starts a new line.",
    ),
    ("换行。", "Starts a new line."),
    ("@ 或 /", "@ or /"),
    (
        "打开候选，上下键选择，Enter 插入。",
        "Opens suggestions. Choose with the up and down keys and insert with Enter.",
    ),
    (
        "关闭候选，或停止生成。",
        "Closes the suggestions, or stops the answer.",
    ),
    (
        "最大宽 768，默认 2 行，最多 8 行。发送按钮高 28，紧凑时 26。",
        "At most 768 wide, 2 lines by default and 8 at most. The send button is 28 high, or 26 when compact.",
    ),
    (
        "由宿主创建，用 cx.subscribe 接收 ComposerEvent。",
        "Created by the host. Receive ComposerEvent with cx.subscribe.",
    ),
    (
        "触发符后的候选，由宿主查找。",
        "Suggestions after a trigger character, looked up by the host.",
    ),
    (
        "描边 Outline，浮起 Raised，或浅底 Soft。",
        "Outline, Raised or Soft.",
    ),
    ("多行", "Several rows"),
    (
        "文字与按钮放在同一行。",
        "Puts the text and the buttons in one row.",
    ),
    ("减少上下留白。", "Less room above and below."),
    (
        "左侧的工具，以及发送按钮前的操作。",
        "Tools on the left, and actions before the send button.",
    ),
    (
        "没有内容时不能发送，发送后清空。",
        "Cannot be sent while empty, and is cleared after sending.",
    ),
    (
        "内容由 AI 生成，请核对后使用",
        "Generated by AI. Check it before use",
    ),
    (
        "文件排成一行，放不下时横向滚动。失败的可以重试，图片可以点开查看。",
        "Files stay in one row and scroll sideways. Failed ones can be retried, and pictures can be opened.",
    ),
    (
        "放在已有边框的面板里。",
        "Inside a panel that already has a border.",
    ),
    ("单行", "Single row"),
    (
        "空间有限时使用，先用 set_rows 设为一行。",
        "For little room. Use set_rows to make it one line first.",
    ),
    ("富文本", "Rich text"),
    (
        "显示 Markdown 内容和带语法颜色的代码。",
        "Shows Markdown content and code with syntax colors.",
    ),
    (
        "用于帮助文档、更新说明、代码示例和模型的回答。需要编辑时使用编辑器。",
        "For help pages, release notes, code examples and answers of a model. Use the editor when it should be edited.",
    ),
    (
        "文字可以跨段落拖选，双击选词，三击选段。链接显示手形，点击后打开。代码和宽表格可以横向滚动。",
        "Text can be selected across paragraphs, with a double click for a word and a triple click for a paragraph. Links show a hand and open on a click. Code and wide tables scroll sideways.",
    ),
    ("复制选中的文字。", "Copies the selected text."),
    (
        "点击文字后选中全部。",
        "Selects everything after clicking the text.",
    ),
    (
        "正文字号 14，行高 22。标题 28、20、16。代码块标题栏 37，圆角 6。",
        "Text 14 with lines of 22. Headings 28, 20 and 16. Code headers 37 with a radius of 6.",
    ),
    (
        "Markdown 源文本，支持列表、任务、表格、提示、脚注、公式和代码。",
        "Markdown source, with lists, tasks, tables, callouts, footnotes, formulas and code.",
    ),
    ("长文必填", "Needed for long texts"),
    (
        "由宿主创建，用 append 追加文字，用 update 替换全文，用 set_streaming 说明是否还有后文。",
        "Created by the host. Add text with append, replace everything with update, and say with set_streaming whether more will come.",
    ),
    (
        "代码语言，例如 rust。未知语言按纯文本显示。",
        "Language of the code, such as rust. An unknown one is shown as plain text.",
    ),
    ("系统浏览器", "System browser"),
    (
        "点击 http、https 或 mailto 链接后调用。",
        "Called when an http, https or mailto link is clicked.",
    ),
    ("替代文字", "Alternative text"),
    (
        "按地址提供图片。不提供时只显示文中自带的图片。",
        "Provides pictures by address. Without it, only pictures inside the text are shown.",
    ),
    (
        "所在滚动区。拖选到边缘和点击脚注时会滚动。",
        "The scroll area around it. It scrolls when a selection reaches the edge or a footnote is clicked.",
    ),
    ("说明文字", "Explanatory text"),
    (
        "标题、列表、引用和行内代码使用同一套间距。",
        "Headings, lists, quotes and inline code share one set of distances.",
    ),
    (
        "### 更新说明\n\n这次更新改善了**长文档**的滚动，并增加了 `⌘K` 搜索。\n\n- 打开 200 页文档更快\n- 表格可以按列排序\n\n> 旧版文档会自动升级。",
        "### Release notes\n\nThis update improves scrolling in **long documents** and adds `⌘K` search.\n\n- Documents of 200 pages open faster\n- Tables can be sorted by column\n\n> Older documents are upgraded automatically.",
    ),
    ("代码块", "Code block"),
    (
        "颜色随明暗主题变化，长行在代码块内滚动。",
        "Colors follow the light or dark theme. Long lines scroll within the block.",
    ),
    (
        "fn title(pages: usize) -> String {\n    // 空文档也显示一页。\n    format!(\"共 {} 页\", pages.max(1))\n}",
        "fn title(pages: usize) -> String {\n    // An empty document has one page too.\n    format!(\"{} pages\", pages.max(1))\n}",
    ),
    ("陆续到达的回答", "An answer arriving bit by bit"),
    (
        "只重排变化的部分，没写完的粗体、代码、表格和公式不会跳动。",
        "Only the part that changed is laid out again. Unfinished bold text, code, tables and formulas do not jump.",
    ),
    ("直接显示全部", "Show everything"),
    ("重新回答", "Answer again"),
    ("全部样式", "All styles"),
    (
        "文档中会用到的各种内容。",
        "Everything that can appear in a document.",
    ),
    (
        "需要先弄清这份报告的结构，再决定改哪里。\n标题用了三种字号，二级标题有的加粗、有的没有；表格的边框也不一致。\n正文是宋体小四，行距 1.5 倍，可以保留。\n先读出全部标题和表格，列出不一致的地方，再请对方确认要不要统一。",
        "First understand the structure of this report, then decide what to change.\nHeadings use three sizes, some second-level ones are bold and some are not, and the table borders differ.\nThe body is Songti at 12 pt with a line spacing of 1.5, which can stay.\nRead all headings and tables, list what differs, then ask whether to unify it.",
    ),
    (
        "可以。建议把**结论**放到第一段，再补两组数据：\n\n| 指标 | 2025 年 | 2026 年 |\n| --- | ---: | ---: |\n| 水质达标率 | 91.2% | 94.6% |\n| 监测点 | 128 | 143 |\n\n数据来自附件第 4 页和第 12 页。",
        "Yes. Move the **conclusion** to the first paragraph and add two sets of figures:\n\n| Measure | 2025 | 2026 |\n| --- | ---: | ---: |\n| Water quality on target | 91.2% | 94.6% |\n| Monitoring sites | 128 | 143 |\n\nThe figures are from pages 4 and 12 of the attachment.",
    ),
    ("有帮助", "Helpful"),
    ("没有帮助", "Not helpful"),
    ("插入文档", "Insert into document"),
    ("江南水系年度监测公报", "Annual bulletin on Jiangnan rivers"),
    ("第 4 页", "Page 4"),
    ("河道治理技术导则", "Technical guide to river restoration"),
    ("旧版监测方案", "Earlier monitoring plan"),
    (
        "2026 年度江南水系调查报告终稿.docx",
        "2026 survey of Jiangnan rivers, final.docx",
    ),
    ("读取文档", "Read document"),
    ("共 38 页、14 个表格", "38 pages, 14 tables"),
    (
        "{\n  \"file\": \"调查报告终稿.docx\",\n  \"parts\": [\"headings\", \"tables\"]\n}",
        "{\n  \"file\": \"Survey, final.docx\",\n  \"parts\": [\"headings\", \"tables\"]\n}",
    ),
    (
        "{\n  \"headings\": 46,\n  \"tables\": 14,\n  \"fonts\": [\"宋体\", \"黑体\"]\n}",
        "{\n  \"headings\": 46,\n  \"tables\": 14,\n  \"fonts\": [\"Songti\", \"Heiti\"]\n}",
    ),
    ("检查表格", "Check tables"),
    (
        "第 9 个表格有合并单元格，没有检查。",
        "Table 9 has merged cells and was not checked.",
    ),
    ("要统一哪些内容？", "What should be unified?"),
    ("只统一标题", "Headings only"),
    ("标题和表格", "Headings and tables"),
    ("开始前确认一下范围", "Confirm the scope before starting"),
    (
        "帮我看看这份报告的格式有没有问题，标题和表格要统一。",
        "Is there anything wrong with the format of this report? Headings and tables should be consistent.",
    ),
    ("文档助手", "Document assistant"),
    ("已完成 3 个步骤", "3 steps done"),
    (
        "读取文档、检查表格",
        "Read the document, checked the tables",
    ),
    ("把结论放到最前面", "Move the conclusion to the front"),
    ("已经移动了", "It has been moved"),
    (
        "网络中断，回答没有写完。",
        "Connection lost. The answer is not complete.",
    ),
    (
        "允许修改文档中的 5 处格式？",
        "Allow 5 format changes in the document?",
    ),
    (
        "只改标题字号和表格边框，不改文字。可以随时撤销。",
        "Only heading sizes and table borders change, not the text. You can undo it at any time.",
    ),
    ("字号、加粗与段前距", "Size, bold and space before"),
    ("封面", "Cover"),
    ("哪些地方保持原样？", "What should stay as it is?"),
    ("可以多选", "Several choices"),
    ("其他", "Other"),
    ("写明章节", "Name the chapters"),
    ("还有什么要说明？", "Anything else to mention?"),
    (
        "例如：图表编号不要变",
        "For example: keep the figure numbers",
    ),
    ("改写段落", "Rewrite paragraph"),
    ("写入文档", "Write to document"),
    ("已切换到离线词典", "Switched to the offline dictionary"),
    (
        "网络恢复后会自动更新。",
        "Updates automatically once you are online.",
    ),
    (
        "第 {} 个问题：这一段应该怎么改？",
        "Question {}: how should this paragraph change?",
    ),
    ("检索资料", "Search sources"),
    (
        "这一段的意思已经清楚，只要把“进行了调查”改成“调查了”，句子会更短。\n\n- 保留数字\n- 去掉重复的“目前”",
        "The meaning is already clear. Change “carried out a survey” to “surveyed” and the sentence gets shorter.\n\n- Keep the numbers\n- Remove the repeated “currently”",
    ),
    ("润色", "Polish"),
    ("让句子更通顺", "Make sentences read better"),
    ("缩写", "Shorten"),
    ("保留要点", "Keep the main points"),
    ("翻译", "Translate"),
    ("译成英文", "Into English"),
    ("调查报告终稿", "Survey, final"),
    ("今天", "Today"),
    ("监测数据", "Monitoring data"),
    ("没有权限", "No permission"),
    ("治理方案", "Restoration plan"),
    ("上周", "Last week"),
    (
        "前一个版本：先写结论，再写数据。",
        "An earlier version: conclusion first, then the figures.",
    ),
    (
        "{ \"file\": \"调查报告终稿.docx\" }",
        "{ \"file\": \"Survey, final.docx\" }",
    ),
    ("找到 5 处不一致", "Found 5 differences"),
    (
        "好的，没有改动文档。需要时再告诉我。",
        "All right, the document was not changed. Let me know when you need it.",
    ),
    ("引用文档", "Cite a document"),
    ("粘贴的图片.png", "Pasted picture.png"),
    ("允许修改？", "Allow the change?"),
    ("范围？", "Scope?"),
    ("报告.docx", "Report.docx"),
    ("消息与片段", "Messages and parts"),
    (
        "消息由文字、思考、工具、附件和提示等片段组成。",
        "A message is made of text, thinking, tools, attachments, notices and other parts.",
    ),
    (
        "写消息，带附件、提及、指令和草稿。",
        "Writes messages with attachments, mentions, commands and drafts.",
    ),
    ("操作与分支", "Actions and branches"),
    (
        "复制、评价、重新回答，以及在几个版本之间切换。",
        "Copy, rate, answer again, and switch between versions.",
    ),
    (
        "执行前请读者允许，或先问清几个问题。",
        "Asks the reader to allow something first, or asks a few questions.",
    ),
    ("处理过程与来源", "Processes and sources"),
    (
        "把多个步骤收在一行里，并列出回答依据的来源。",
        "Folds many steps into one line and lists the sources an answer rests on.",
    ),
    ("对话控件", "Chat controls"),
    (
        "Controls 上画对话的方法，单独使用时也能组合。",
        "The methods of Controls that draw a conversation, which also combine on their own.",
    ),
    (
        "内容可以是 Text、Reasoning、Tool、Process、Notice、附件、来源、Confirmation、Question，或 Part::custom 自己画。",
        "The content is Text, Reasoning, Tool, Process, Notice, attachments, sources, Confirmation or Question, or drawn by Part::custom.",
    ),
    ("片段的种类", "Kinds of parts"),
    (
        "附件、格式文字、提示和宿主自己画的内容，按加入的顺序排列。",
        "Attachments, formatted text, notices and content the host draws itself, in the order they were added.",
    ),
    (
        "**结论**放在第一段。",
        "Put the **conclusion** in the first paragraph.",
    ),
    (
        "读出或放回文字与其中的提及，提及以字节范围和标识表示。",
        "Reads or puts back the text with its mentions, each given as a byte range and an id.",
    ),
    ("提及与指令", "Mentions and commands"),
    (
        "输入 @ 引用文档，输入 / 选择指令。候选由宿主查找，没有权限的不能选。",
        "Type @ to cite a document and / to pick a command. The host finds the candidates; those without access cannot be chosen.",
    ),
    (
        "draft 读出文字和其中的提及，set_draft 放回去，用于切换对话或重新编辑。",
        "draft reads the text and its mentions and set_draft puts them back, for switching conversations or editing again.",
    ),
    ("保存草稿", "Save draft"),
    ("清空", "Clear"),
    ("恢复草稿", "Restore draft"),
    (
        "消息里的操作由 Message 的 actions 和 branch 给出。在消息之外放置时单独使用这两个组件。",
        "In a message, actions and versions come from the actions and branch of Message. Outside a message, use these two components on their own.",
    ),
    (
        "点击按钮报告操作的标识。次要的操作收在“更多”菜单里，按下的评价再点一次取消。",
        "A button reports the id of its action. Minor actions are in the “More” menu, and a pressed rating is undone by pressing it again.",
    ),
    (
        "按钮 24 × 24，图标 14，按钮间距 4。版本号字号 12。",
        "Buttons are 24 × 24 with 14 icons and 4 between them. The version number is 12.",
    ),
    (
        "Action::new(id, label)，用 .icon、.minor、.pressed、.danger 与 .when 设置。",
        "Action::new(id, label), set with .icon, .minor, .pressed, .danger and .when.",
    ),
    (
        "收到被点击操作的标识，由宿主执行并更新数据。",
        "Receives the id of the action clicked. The host carries it out and updates the data.",
    ),
    (
        "在最前面放一个复制按钮。消息里由 Message::copy 控制。",
        "Puts a copy button first. In a message, Message::copy decides.",
    ),
    (
        "消息还在生成。只显示 When::Live 与 When::Always 的操作。",
        "The message is still arriving. Only actions with When::Live and When::Always are shown.",
    ),
    (
        "当前版本从零数起，以及版本总数。只有一个版本时不显示。",
        "The current version counted from zero, and how many there are. Hidden when there is one.",
    ),
    (
        "在消息里显示版本切换，点击时报告 ChatEvent::Branch。",
        "Shows the versions in a message and reports ChatEvent::Branch when one is picked.",
    ),
    ("消息里的操作与版本", "Actions and versions in a message"),
    (
        "点赞、切换版本都只报告事件，宿主改了消息之后才变化。",
        "Rating and switching versions only report events. Nothing changes until the host updates the message.",
    ),
    ("单独的操作栏", "Actions on their own"),
    (
        "复制在最前面，次要的操作收在“更多”里，危险的操作显示为红色。",
        "Copy comes first, minor actions are under “More”, and dangerous ones are red.",
    ),
    (
        "建议把结论放到第一段。",
        "Put the conclusion in the first paragraph.",
    ),
    ("单独的版本切换", "Versions on their own"),
    (
        "第一个版本没有“上一个”，最后一个没有“下一个”。",
        "The first version has no “previous” and the last no “next”.",
    ),
    ("先写结论。", "Conclusion first."),
    ("结论放在第一段。", "The conclusion in the first paragraph."),
    (
        "结论和数据都放在第一段。",
        "Conclusion and figures both in the first paragraph.",
    ),
    (
        "要修改文档、调用外部服务或花费额度之前请读者确认。需要先问清几件事时用提问卡片。",
        "Ask the reader before changing a document, calling an outside service or spending credits. Use a question card to find out a few things first.",
    ),
    (
        "点击允许或拒绝、提交回答都只报告事件，宿主改了 request 或 asking 之后才显示结果。",
        "Allowing, denying and sending answers only report events. The result shows once the host changes request or asking.",
    ),
    (
        "在选项、输入框和按钮之间移动。",
        "Moves between options, fields and buttons.",
    ),
    (
        "选中选项或按下按钮。",
        "Chooses an option or presses a button.",
    ),
    (
        "卡片内边距 14 × 16，圆角 12。按钮高 28，选项行高 36。",
        "Cards have 14 × 16 padding and a radius of 12. Buttons are 28 high and option rows 36.",
    ),
    (
        "review 用于先读一份方案再批准，按钮显示为“批准”。",
        "review is for reading a plan before approving it. The button says “Approve”.",
    ),
    (
        "Open、Sending、Allowed、Denied、Expired，或 Failed(原因) 时可以再决定一次。",
        "Open, Sending, Allowed, Denied, Expired, or Failed(reason), which can be decided again.",
    ),
    ("允许、拒绝", "Allow, Deny"),
    (
        "按钮的文字，以及放在说明和按钮之间、供判断的内容。",
        "The text of the buttons, and what to judge by, between the explanation and the buttons.",
    ),
    (
        "单选、多选或文字。.custom 加一个“其他”，.optional 允许不答。",
        "One choice, several, or text. .custom adds “Other” and .optional allows no answer.",
    ),
    (
        "Open、Sending、Answered(回答)、Expired，或 Failed(原因) 时保留已填内容。",
        "Open, Sending, Answered(answers), Expired, or Failed(reason), which keeps what was entered.",
    ),
    ("展开", "Expanded"),
    (
        "只显示一个按钮，点击报告 ChatEvent::OpenQuestion，由宿主在别处显示问题。",
        "Shows only a button that reports ChatEvent::OpenQuestion, so the host shows the questions elsewhere.",
    ),
    ("允许或拒绝", "Allow or deny"),
    (
        "点击后只报告结果，宿主改了 request 之后才变成已允许或已拒绝。",
        "A click only reports the decision. It shows as allowed or denied once the host changes request.",
    ),
    ("先读后批准", "Read, then approve"),
    (
        "方案放在说明和按钮之间，按钮按它做的事命名。",
        "The plan sits between the explanation and the buttons, which are named after what they do.",
    ),
    ("按这个提纲改写？", "Rewrite to this outline?"),
    ("开始改写", "Start rewriting"),
    ("再想想", "Not yet"),
    ("确认的状态", "States of a confirmation"),
    (
        "发送中不能再点，过期的不再询问，失败时可以重新决定。",
        "It cannot be pressed while sending, no longer asks once expired, and can be decided again after failing.",
    ),
    ("提问卡片", "Question cards"),
    (
        "选好后提交。收起成按钮的问题点击后在原处展开，已回答的显示选中的内容。",
        "Choose, then send. Questions folded into a button open in place, and answered ones show what was chosen.",
    ),
    ("用什么语气？", "Which tone?"),
    ("读者是谁？", "Who will read it?"),
    ("改写前想先确认", "Before rewriting"),
    ("同一条消息里的多个请求", "Several requests in one message"),
    (
        "确认和提问可以和步骤放在一起，各自报告各自的结果。",
        "Confirmations and questions can sit with steps, and each reports its own result.",
    ),
    (
        "步骤多时收进一个处理过程，只露出一行概要。回答依据的文件或网页放在来源里，读者可以逐个打开。",
        "Many steps fold into one process with a line that sums them up. The files and pages an answer rests on go into sources, which the reader can open one by one.",
    ),
    (
        "点击概要展开或收起步骤，点击步骤查看输入与输出。点击来源报告 ChatEvent::Source。",
        "Click the summary to show or hide the steps, and a step to see its input and output. A source reports ChatEvent::Source.",
    ),
    (
        "概要与步骤行高 28，步骤缩进 20。来源每行高 32，最多先显示 3 个。",
        "Summaries and steps are 28 high with steps indented by 20. Sources are 32 high, with at most 3 shown at first.",
    ),
    (
        "概要的标题，用 .steps 放入 Reasoning、Tool 或更深一层的 Process。",
        "The title of the summary. .steps takes Reasoning, Tool or a deeper Process.",
    ),
    (
        "Pending、Running、Waiting、Done、Stopped、Unknown 或 Failed(原因)。",
        "Pending, Running, Waiting, Done, Stopped, Unknown or Failed(reason).",
    ),
    (
        "标题旁的摘要，行尾的用时或计数，以及标题前的图标。",
        "The gist beside the title, the time or count at the end, and the icon before the title.",
    ),
    (
        "一开始展开。读者展开或收起后以读者为准。",
        "Starts open. Once the reader opens or closes it, the reader decides.",
    ),
    (
        "标识和标题，用 .origin 写出处，.note 写说明，.disabled 表示已不可打开。",
        "An id and a title, with .origin for where it is from, .note for a remark and .disabled when it can no longer be opened.",
    ),
    (
        "点击概要展开每一步，进行中的过程显示进度。来源排在回答后面。",
        "Click the summary to see each step. A running process shows its progress. Sources follow the answer.",
    ),
    (
        "检索资料、读取文档、核对数据",
        "Search sources, read document, check figures",
    ),
    ("单独的来源", "Sources on their own"),
    (
        "不在消息里时也能列出来源，已移除的来源不能打开。",
        "Sources can be listed outside a message. Removed ones cannot be opened.",
    ),
    (
        "水质达标率与监测点数量",
        "Water quality and the number of monitoring points",
    ),
    (
        "引入这个 trait 后，Controls 就能画对话。组件只显示宿主给的数据并报告事件，不连接模型，也不保存对话。",
        "With this trait in scope, Controls draws conversations. The components show the data of the host and report events. They neither talk to a model nor keep the conversation.",
    ),
    (
        "各方法的交互见对应的页面。",
        "See the page of each method for how it responds.",
    ),
    (
        "随 Controls 的密度变化：桌面按钮高 28，触屏高 36。",
        "Follows the density of Controls: buttons are 28 high on a desktop and 36 on touch.",
    ),
    (
        "Controls::desktop 或 Controls::touch，传入当前主题色。",
        "Controls::desktop or Controls::touch with the colors of the current theme.",
    ),
    (
        "Action、Branch、Decide、Answer、OpenQuestion、Attachment、Source、Link、LoadOlder 与 Following。",
        "Action, Branch, Decide, Answer, OpenQuestion, Attachment, Source, Link, LoadOlder and Following.",
    ),
    (
        "Change、Submit(Draft)、Stop、Files 与 Attachment。",
        "Change, Submit(Draft), Stop, Files and Attachment.",
    ),
    (
        "busy 为 true 时显示停止，用于生成中的回答。",
        "Shows stop while busy, for an answer that is arriving.",
    ),
    ("发送与停止", "Send and stop"),
    (
        "点击在发送和停止之间切换，宿主据此开始或停止生成。",
        "Click to switch between send and stop, as the host starts or stops an answer.",
    ),
    ("正在生成回答", "Writing the answer"),
    ("等待发送", "Ready to send"),
    ("组合到面板里", "Combined in a panel"),
    (
        "一个片段、一行操作和一个输入框，就能拼出侧栏里的小助手。",
        "A part, a row of actions and a composer make a small assistant for a side panel.",
    ),
    (
        "这一节可以删去两处重复的“目前”，句子会更短。",
        "This section can drop the two repeated “currently”, which makes the sentences shorter.",
    ),
    (
        "可以先写结论，再写数据。",
        "Write the conclusion first, then the figures.",
    ),
    (
        "建议把**结论**放到第一段，再用两组数据说明变化。",
        "Put the **conclusion** in the first paragraph, then show the change with two sets of figures.",
    ),
    (
        "结论放在第一段，数据集中到一张表里，正文只引用表号。",
        "The conclusion in the first paragraph and the figures in one table that the text refers to by number.",
    ),
    ("请按 ", "Rewrite this section in the format of "),
    ("@调查报告终稿", "@Survey, final"),
    (" 的格式改写这一节。", "."),
    ("2025 年", "2025"),
    ("2026 年", "2026"),
    (
        "两年的**水质达标率**都在九成以上，2026 年高出 3.4 个百分点：",
        "**Water quality** was above 90% in both years, and 3.4 points higher in 2026:",
    ),
    ("回答被截断", "The answer was cut short"),
    (
        "达到了长度上限，可以让它接着写。",
        "It reached the length limit. Ask it to go on.",
    ),
    (
        "批准后逐节改写，每节完成后会再给你看。",
        "Once approved, each section is rewritten and shown to you when done.",
    ),
    (
        "1. 结论：水质达标率提高",
        "1. Conclusion: water quality improved",
    ),
    (
        "2. 数据：两年的监测结果",
        "2. Figures: monitoring results of two years",
    ),
    (
        "3. 建议：继续扩大监测范围",
        "3. Advice: monitor more places",
    ),
    (
        "网络中断，决定没有送达。",
        "The network dropped, and the decision did not arrive.",
    ),
    ("正式", "Formal"),
    ("用于对外发布", "For publishing"),
    ("口语", "Casual"),
    ("例如：区里的居民", "For example: residents of the district"),
    ("回答后才会继续。", "It goes on once answered."),
    ("还有一个问题", "One more question"),
    (
        "先找到监测公报，再核对两年的数据。",
        "Find the monitoring bulletin first, then check the figures of both years.",
    ),
    ("核对数据", "Check figures"),
    ("正在处理", "Working"),
    (
        "监测点从 128 个增加到 143 个，水质达标率提高了 3.4 个百分点。",
        "Monitoring points grew from 128 to 143, and water quality rose by 3.4 points.",
    ),
];
