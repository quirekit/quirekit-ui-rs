//! The pointer over every part of every component, as the frame resolves it.
use super::{kit::visit, *};
use crate::testing::pointer::*;
use gpui_kit::{TestAppContext, point};

#[rustfmt::skip]
const PARTS: &[Parts] = &[
    ("Slider", "", &[("透明度", GRAB), ("未开放", NO)]),
    ("Rating", "", &[("行程评分", HAND), ("平均分", ARROW)]),
    ("NumberInput", "", &[("打印份数", TEXT), ("增加", HAND), ("份数", TEXT), ("缩放比例", NO)]),
    ("TagsInput", "", &[("关键词", TEXT), ("移除游记", HAND), ("已归档关键词", NO)]),
    ("Editable", "", &[("编辑标题", HAND), ("text", TEXT), ("editable-off", NO), ("文档标题，苏州两日行程，点击编辑", TEXT)]),
    ("Editable", "编辑标题", &[("标题", TEXT)]),
    ("Editable", "文档标题，苏州两日行程，点击编辑", &[("文档标题", TEXT)]),
    ("DropZone", "", &[("添加附件，最多 10 个", HAND), ("附件已满，最多 10 个", NO)]),
    ("ToggleGroup", "", &[("加粗", HAND), ("日", NO)]),
    ("Combobox", "", &[("城市，苏州", HAND)]),
    ("Combobox", "城市，苏州", &[("城市", TEXT), ("苏州", HAND)]),
    ("Combobox", "成员，选择成员", &[("成员", TEXT), ("林知夏，设计", HAND)]),
    ("Combobox", "字号，12", &[("字号", TEXT), ("9", HAND)]),
    ("Combobox", "字体，宋体", &[("字体", TEXT), ("仿宋，STFangsong", HAND)]),
    ("DatePicker", "", &[("截止日期", HAND), ("清除截止日期", HAND), ("出行日期", HAND), ("开始时间", HAND), ("签约日期", ARROW), ("归档日期", NO)]),
    ("DatePicker", "截止日期", &[("向前", HAND), ("日历", HAND)]),
    ("DatePicker", "出行日期", &[("向前", HAND)]),
    ("DatePicker", "开始时间", &[("时", HAND), ("06时", HAND), ("现在", HAND)]),
    ("DatePicker", "发布时间", &[("向前", HAND), ("日历", HAND), ("时", HAND), ("06时", HAND)]),
    ("DatePicker", "工作日", &[("向前", HAND), ("日历", HAND), ("9月5日", NO), ("9月6日", NO)]),
    ("ColorPicker", "", &[("标题颜色", HAND)]),
    ("ColorPicker", "标题颜色", &[("#FFFFFF", HAND)]),
    ("ColorPicker", "标题颜色>more", &[("饱和度与亮度", CROSS), ("色相", GRAB)]),
    ("ColorField", "", &[("文字颜色，自动", HAND), ("线条颜色，自动", NO)]),
    ("ColorField", "文字颜色，自动", &[("#FFFFFF", HAND)]),
    ("Cascader", "", &[("地区，江苏 / 苏州 / 姑苏区", HAND), ("地区，浙江 / 杭州 / 西湖区", NO)]),
    ("Cascader", "地区，江苏 / 苏州 / 姑苏区", &[("地区", TEXT), ("江苏", HAND), ("福建", NO)]),
    ("TreeSelect", "", &[("位置，雨后的石桥", HAND)]),
    ("TreeSelect", "位置，雨后的石桥", &[("位置", TEXT), ("旅行", HAND)]),
    ("EmojiPicker", "", &[("插入表情", HAND)]),
    ("EmojiPicker", "插入表情", &[("表情符号", ARROW), ("搜索表情", TEXT), ("灵感", HAND)]),
    ("Form", "", &[("保存成功", HAND), ("文档标题", TEXT), ("简介", TEXT), ("保存文档", HAND), ("模拟断网", HAND)]),
    ("Fieldset", "", &[("文档信息", TEXT), ("标题", TEXT), ("协作者可以", ARROW), ("编辑", HAND)]),
    ("ChoicePicker", "", &[("显示密度：舒适", HAND), ("模拟失败", HAND)]),
    ("ChoicePicker", "显示密度：舒适", &[("关闭", HAND), ("紧凑，在同一屏幕中展示更多内容", HAND), ("显示密度", ARROW), ("自定义，当前空间暂未开放", NO)]),
    ("ChoicePicker", "选择标签：设计", &[("关闭", HAND), ("搜索选项", TEXT), ("设计，视觉、交互与体验", HAND), ("选择标签", HAND), ("归档，当前不可添加", NO)]),
    ("Drawer", "", &[("查看信息", HAND)]),
    ("Drawer", "左侧", &[("关闭", HAND)]),
    ("Confirm", "", &[("移除附件", HAND)]),
    ("Confirm", "移除附件", &[("取消", HAND)]),
    ("CommandPalette", "", &[("打开命令面板", HAND)]),
    ("CommandPalette", "打开命令面板", &[("搜索命令", TEXT), ("新建文档，从空白页开始", HAND)]),
    ("SplitButton", "", &[("导出 PDF", HAND), ("导出 PDF的更多选项", HAND), ("export-off", NO)]),
    ("SplitButton", "导出 PDF的更多选项", &[("导出 DOCX", HAND)]),
    ("ToolSplit", "", &[("字体颜色", HAND), ("选择下划线样式", HAND)]),
    ("ToolSplit", "选择字体颜色", &[("红色", HAND)]),
    ("ToolSplit", "选择下划线样式", &[("单线", HAND)]),
    ("ToolSplit", "段落对齐", &[("左对齐", HAND)]),
    ("GridPicker", "", &[("插入表格", HAND)]),
    ("GridPicker", "插入表格", &[("表格尺寸，2 行 2 列", HAND)]),
    ("FloatingPanel", "", &[("关闭", HAND), ("查找内容", TEXT), ("header", GRAB)]),
    ("ImagePreview", "", &[("河道与石桥", HAND)]),
    ("ImagePreview", "河道与石桥", &[("关闭预览", HAND), ("上一张", NO)]),
    ("SymbolPicker", "", &[("插入符号", HAND)]),
    ("SymbolPicker", "插入符号", &[("插入符号", ARROW), ("✓", HAND)]),
    ("PresetGallery", "", &[("一栏", HAND), ("分栏", HAND), ("小写字母", HAND)]),
    ("ActionSheet", "", &[("打开分组操作", HAND)]),
    ("ActionSheet", "打开分组操作", &[("取消", HAND), ("移动到团队目录", NO), ("sheet-grip", GRAB)]),
    ("Tag", "", &[("移除苏州", HAND)]),
    ("Card", "", &[("更多", HAND)]),
    ("Statistic", "", &[("正在加载", HAND)]),
    ("Carousel", "", &[("上一页", NO), ("下一页", HAND)]),
    ("Image", "", &[("预览图片：平江路 · 清晨", HAND), ("图片加载失败", ARROW)]),
    ("Image", "预览图片：平江路 · 清晨", &[("关闭预览", HAND)]),
    ("Attachments", "", &[("列表", HAND), ("移除 项目资料.zip", HAND), ("上传中 项目资料.zip", ARROW)]),
    ("ScrollArea", "", &[("回到开头", HAND)]),
    ("Alert", "", &[("暂时无法连接，修改已保存在本机，联网后自动同步。", ARROW), ("关闭提示", HAND)]),
    ("Toast", "", &[("保存", HAND)]),
    ("Progress", "", &[("苏州两日行程.docx", ARROW), ("上传进度", GRAB)]),
    ("Skeleton", "", &[("正在加载", HAND)]),
    ("Empty", "", &[("新建文档", HAND)]),
    ("Table", "", &[("名称，未排序", HAND)]),
    ("Tree", "", &[("旅行", HAND), ("已归档", NO)]),
    ("ListBox", "", &[("仅自己，其他人无法打开", HAND), ("显示的列", ARROW), ("名称", NO)]),
    ("ResultList", "", &[("下一个", HAND), ("查找结果", HAND)]),
    ("Collapsible", "", &[("页面设置", HAND)]),
    ("Steps", "", &[("选择文件，已完成", HAND), ("核对内容，进行中", ARROW)]),
    ("Pagination", "", &[("上一页", HAND)]),
    ("Pagination", "5", &[("7", HAND)]),
    ("Breadcrumb", "", &[("空间", HAND)]),
    ("DiffViewer", "", &[("行程.md", ARROW), ("复制差异", HAND), ("差异", HAND)]),
    ("Comment", "", &[("陈思 的评论", ARROW), ("解决", HAND), ("回复", TEXT), ("找到", HAND)]),
    ("Comment", "更多操作", &[("编辑", HAND)]),
    ("Toolbar", "", &[("加粗", HAND), ("向前滚动", NO)]),
    ("Toolbar", "更多", &[("链接", HAND)]),
    ("Inspector", "", &[("正常", HAND), ("文字设置", ARROW), ("字体", ARROW), ("字号", TEXT), ("增加", HAND), ("demo-inspector-line", HAND)]),
    ("Inspector", "demo-inspector-line", &[("无", HAND)]),
    ("EditBar", "", &[("收起键盘", HAND)]),
    ("EditBar", "文字", &[("文字", HAND), ("加粗", HAND)]),
    ("EditBar", "插入", &[("插入", HAND), ("空白页", HAND)]),
    ("EditBar", "更多", &[("取消", HAND)]),
    ("PresetPicker", "", &[("简洁", HAND), ("模拟失败", HAND)]),
    ("PresetPicker", "简洁", &[("关闭", HAND), ("简洁", HAND)]),
    ("BlockHandle", "", &[("正文，拖动移动或点击打开菜单", GRAB)]),
    ("SelectionHandles", "", &[("调整选区起点", GRAB)]),
    ("PinInput", "", &[("boxes", TEXT)]),
];

#[gpui_kit::test]
fn every_part_has_its_cursor(cx: &mut TestAppContext) {
    has_cursors(cx, PARTS);
}

/// Basic controls, whose cursors are checked by element in `cursors`.
const ELSEWHERE: &[&str] = &[
    "Button",
    "ToolButton",
    "ToggleButton",
    "Input",
    "Field",
    "Checkbox",
    "Switch",
    "RadioGroup",
    "Segmented",
    "Select",
    "Tabs",
    "Tooltip",
    "Popover",
    "Menu",
    "Dialog",
    "Stepper",
    "IconChoices",
    "Swatches",
    "Icon",
    "FileIcon",
    "Spinner",
    "Logo",
];

#[gpui_kit::test]
fn a_page_to_press_declares_its_cursors(cx: &mut TestAppContext) {
    declares_cursors(cx, PARTS, |page| !ELSEWHERE.contains(&page));
}

/// What is held keeps its cursor after the pointer leaves it.
#[gpui_kit::test]
fn a_drag_keeps_its_cursor_everywhere(cx: &mut TestAppContext) {
    for (page, opener, name, over, dragging) in [
        ("ImagePreview", "河道与石桥>放大", "stage", GRAB, HELD),
        ("Slider", "", "透明度", GRAB, HELD),
        ("FloatingPanel", "", "header", GRAB, HELD),
        ("SelectionHandles", "", "调整选区起点", GRAB, HELD),
        (
            "BlockHandle",
            "",
            "正文，拖动移动或点击打开菜单",
            GRAB,
            HELD,
        ),
        ("ActionSheet", "打开分组操作", "sheet-grip", GRAB, HELD),
        ("ColorPicker", "标题颜色>more", "饱和度与亮度", CROSS, CROSS),
        ("ColorPicker", "标题颜色>more", "色相", GRAB, HELD),
    ] {
        let (window, under) = open(cx, page, opener);
        let at = part(&elements(cx, window), &under, name).expect(name);
        assert_eq!(moved(cx, window, at, false), over, "{page} before");
        press(cx, window, at);
        for far in [
            point(px(12.), px(12.)),
            point(px(60.), px(300.)),
            point(px(80.), px(700.)),
        ] {
            moved(cx, window, at + (far - at) * 0.2, true);
            moved(cx, window, far, true);
            assert_eq!(moved(cx, window, far, true), dragging, "{page} at {far:?}");
        }
        release(cx, window, point(px(80.), px(700.)));
        elements(cx, window);
        assert_ne!(
            moved(cx, window, point(px(500.), px(20.)), false),
            HELD,
            "{page} after"
        );
    }
}

/// A layer hides the cursors of what it covers.
#[gpui_kit::test]
fn a_layer_hides_the_cursors_below(cx: &mut TestAppContext) {
    let window = visit(cx, "Dialog", &[]);
    let under = elements(cx, window);
    let below = part(&under, &[], "重置示例").expect("reset");
    assert_eq!(moved(cx, window, below, false), HAND);
    let at = part(&under, &[], "demo-dialog-open").expect("opener");
    press(cx, window, at);
    release(cx, window, at);
    elements(cx, window);
    assert_eq!(moved(cx, window, below, false), ARROW);

    let window = visit(cx, "ColorField", &[]);
    let under = elements(cx, window);
    let below = part(&under, &[], "线条颜色，自动").expect("the disabled one");
    assert_eq!(moved(cx, window, below, false), NO);
    let at = part(&under, &[], "文字颜色，自动").expect("opener");
    press(cx, window, at);
    release(cx, window, at);
    elements(cx, window);
    assert_ne!(moved(cx, window, below, false), NO);
}

/// The buttons of an example lead somewhere, rather than only looking right.
#[gpui_kit::test]
fn examples_answer_their_buttons(cx: &mut TestAppContext) {
    for (page, button) in [
        ("Alert", "alert-retry"),
        ("Empty", "empty-new"),
        ("Empty", "empty-view"),
    ] {
        let (window, _) = open(cx, page, button);
        let left = part(&elements(cx, window), &[], button);
        assert!(left.is_none(), "{page}: {button} stays");
    }
    let window = visit(cx, "BlockHandle", &[]);
    let names = |cx: &mut TestAppContext| {
        let all = elements(cx, window);
        let names = all.iter().filter_map(|it| it.label());
        let names = names.filter(|name| name.ends_with("拖动移动或点击打开菜单"));
        names.map(str::to_owned).collect::<Vec<_>>()
    };
    let before = names(cx);
    let all = elements(cx, window);
    let [from, to] = [0, 2].map(|at| part(&all, &[], &before[at]).expect("a handle"));
    press(cx, window, from);
    moved(cx, window, from + (to - from) * 0.5, true);
    moved(cx, window, to, true);
    release(cx, window, to);
    let after = names(cx);
    assert_eq!(after[2], before[0]);
    assert_eq!(after[0], before[1]);
}
