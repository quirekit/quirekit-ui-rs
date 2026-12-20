//! Icons and brand marks.
use super::*;
use std::iter;

pub(super) const ENTRIES: &[Entry] = &[
    page(
        &ICON,
        "图标",
        "与网页组件共用同一套图标，包含段落、表格、批注等编辑器专用图形。",
    )
    .bare(),
    page(
        &FILE_ICON,
        "文件图标",
        "用颜色和缩写区分文件类型，可以直接按文件名识别。",
    )
    .bare(),
    page(
        &SPINNER,
        "加载",
        "表示操作正在进行，适合没有明确进度的短暂等待。",
    )
    .bare(),
    page(
        &LOGO,
        "标志",
        "QuireKit 标志，分为单独的图形和蓝底应用图标。",
    )
    .bare(),
];

const KEYS_ICON: &[(&str, &str)] = &[("Tab", "不接收焦点，直接跳到下一项控件。")];

static ICON: Sheet = Sheet {
    name: "Icon",
    signature: "Icon::new(IconName::Bold)",
    usage: "同一个图标只表示一种含义。单独使用图标时，用图标按钮提供名称。",
    pointer: "图形本身不响应点击，指针保持不变。需要操作时放进按钮。",
    keyboard: KEYS_ICON,
    sizes: "绘制网格 24，线宽 2。常用边长 12、16、20、24，线宽随尺寸缩放。",
    parameters: &[
        (
            "name",
            "IconName",
            "必填",
            "名称与 @quirekit/ui 对应，例如 lineSpacing 写作 LineSpacing。",
        ),
        (
            ".with_size",
            "Into<Size>",
            "随字号",
            "设置边长。工具栏与菜单使用 16。",
        ),
        (
            ".text_color",
            "Into<Hsla>",
            "继承",
            "图标只有一种颜色，默认沿用所在位置的文字颜色。",
        ),
        (
            "AccentIcon::new",
            "IconName, Rgba",
            "可选",
            "绘制带颜色层的图标。没有颜色层的图标按普通图标显示。",
        ),
        (
            "IconName::groups",
            "IconGroup",
            "可选",
            "按分组列出全部图标，label() 返回中文名称。",
        ),
        (
            "Assets",
            "AssetSource",
            "必填",
            "启动时用 .with_assets(quirekit_ui::Assets) 注册一次。",
        ),
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "浏览图标",
            "按分组浏览，或搜索中英文名称。点击图标复制对应的 Rust 名称。",
            r#"Icon::new(IconName::LineSpacing)
    .with_size(px(16.))

// 工具按钮和菜单项直接接收名称。
tool_button("spacing", "行距", IconName::LineSpacing)"#,
            g.icon_catalog(l, cx),
            |g, w, cx| g.samples.marks.reset_icons(w, cx),
        ))
        .chain(g.icon_layers(l, cx))
        .collect()
    },
};

static FILE_ICON: Sheet = Sheet {
    name: "FileIcon",
    signature: "FileIcon::named(name)",
    usage: "放在文件名旁边帮助辨认。颜色不能代替文件名。",
    pointer: "图形本身不响应点击，指针保持不变。需要操作时放进按钮。",
    keyboard: KEYS_ICON,
    sizes: "默认 32 × 40，列表中使用 20 × 25，比例固定。",
    parameters: &[
        (
            "name",
            "&str",
            "必填",
            "按扩展名识别，不区分大小写。仅用于显示，不检查文件内容。",
        ),
        (
            "FileIcon::new",
            "FileKind",
            "可选",
            "已知类型时直接指定，不再解析文件名。",
        ),
        (".width", "Pixels", "32", "高度始终为宽度的 1.25 倍。"),
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "按文件名识别",
            "把扩展名改成 pdf、xlsx 或 ofd 试试，图标会立即变化。",
            r#"FileIcon::named("苏州两日行程.docx")
    .width(px(32.))"#,
            g.file_icon(l, cx),
            |g, w, cx| g.samples.marks.reset_file(w, cx),
        ))
        .chain(g.file_variants(l))
        .collect()
    },
};

static SPINNER: Sheet = Sheet {
    name: "Spinner",
    signature: "Spinner::new(label, colors)",
    usage: "用于较短的等待。能够得知进度时，应直接显示百分比或步骤。",
    pointer: "不响应点击。等待期间应禁用会重复触发的按钮。",
    keyboard: KEYS_ICON,
    sizes: "直径 16、20、24，每 0.9 秒匀速转一圈。",
    parameters: &[
        (
            "label",
            "Into<SharedString>",
            "必填",
            "说明正在进行的操作，供辅助功能读取。",
        ),
        ("colors", "Colors", "必填", "当前主题颜色。"),
        (
            ".size",
            "SpinnerSize",
            "Medium",
            "Small 16，Medium 20，Large 24。",
        ),
        (
            ".show_label",
            "无参数",
            "不显示",
            "在圆环右侧显示说明文字。",
        ),
        (".color", "Rgba", "品牌蓝", "替换转动弧线的颜色。"),
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "刷新预览",
            "点击按钮切换状态。系统要求减少动态效果时，圆环保持静止。",
            r#"Spinner::new("正在刷新预览", Colors::current(cx))
    .show_label()"#,
            g.refresh_preview(l, cx),
            |g, _, _| g.samples.marks.reset_spinner(),
        ))
        .chain(g.spinner_variants(l, cx))
        .collect()
    },
};

static LOGO: Sheet = Sheet {
    name: "Logo",
    signature: "Logo::mark()",
    usage: "用于标题栏、启动画面和关于页面。周围留出不少于图形四分之一的空白。",
    pointer: "图形本身不响应点击，指针保持不变。需要操作时放进按钮。",
    keyboard: KEYS_ICON,
    sizes: "最小 16。蓝底图标的圆角约为边长的六分之一。",
    parameters: &[
        (
            "Logo::tile",
            "无参数",
            "可选",
            "蓝底白标，用于应用图标和启动画面。",
        ),
        (
            ".size",
            "Pixels",
            "24 / 32",
            "图形默认 24，蓝底图标默认 32。",
        ),
    ],
    stories: |g, l, cx| {
        iter::once(story(
            "标志尺寸",
            "切换尺寸和明暗主题，查看线条在不同大小下的清晰度。",
            r#"Logo::mark().size(px(40.))

// 蓝底白标，用于应用图标。
Logo::tile().size(px(40.))"#,
            g.logo(l, cx),
            |g, _, _| g.samples.marks.reset_logo(),
        ))
        .chain(g.logo_variants(l))
        .collect()
    },
};
