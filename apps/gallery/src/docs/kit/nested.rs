use super::state::names;
use super::*;
use crate::words::{fill, t};
use quirekit_ui::{ButtonKind, IconName, TreeNode};
use std::rc::Rc;

const PLACEHOLDER: Parameter = (
    ".placeholder",
    "Into<SharedString>",
    "请选择",
    "没有选择时显示的文字。",
);
const REQUIRED: Parameter = (".required", "—", "可清空", "去掉清除按钮。");
const WIDTH: Parameter = (".width", "f32", "240", "字段的宽度。面板不窄于 288。");
const NODES: Parameter = (
    "nodes",
    "Into<Rc<[TreeNode]>>",
    "必填",
    "键、名称、图标和下级。停用一个分支会停用它的全部下级。",
);

fn places() -> Rc<[TreeNode]> {
    let leaves = |names: &[(&'static str, &'static str)]| -> Vec<TreeNode> {
        names
            .iter()
            .map(|&(key, name)| TreeNode::new(key, name))
            .collect()
    };
    [
        TreeNode::new("jiangsu", t("江苏")).children([
            TreeNode::new("suzhou", t("苏州")).children(leaves(&[
                ("gusu", t("姑苏区")),
                ("wuzhong", t("吴中区")),
                ("kunshan", t("昆山市")),
            ])),
            TreeNode::new("nanjing", t("南京"))
                .children(leaves(&[("xuanwu", t("玄武区")), ("qinhuai", t("秦淮区"))])),
        ]),
        TreeNode::new("zhejiang", t("浙江")).children([
            TreeNode::new("hangzhou", t("杭州"))
                .children(leaves(&[("xihu", t("西湖区")), ("yuhang", t("余杭区"))])),
            TreeNode::new("shaoxing", t("绍兴")).children(leaves(&[("yuecheng", t("越城区"))])),
        ]),
        TreeNode::new("fujian", t("福建"))
            .disabled(true)
            .children(leaves(&[("xiamen", t("厦门"))])),
    ]
    .into()
}

const DEEP: [&str; 4] = ["2018", "2018-10-month", "2018-10-papers", "2018-10-buying"];

/// Many rows in four levels.
fn archives() -> Rc<[TreeNode]> {
    let year = |year: usize| {
        let month = |month: usize| {
            let key = |name: &str| format!("{year}-{month}-{name}");
            TreeNode::new(key("month"), fill(t("{} 月"), &[&month])).children([
                TreeNode::new(key("papers"), t("合同与补充协议")).children([
                    TreeNode::new(key("sales"), t("销售合同")),
                    TreeNode::new(key("buying"), t("采购合同、框架协议与补充条款")),
                ]),
                TreeNode::new(key("report"), t("经营报告")),
            ])
        };
        TreeNode::new(format!("{year}"), fill(t("{} 年度档案"), &[&year]))
            .children((1..=12).map(month))
    };
    (2010..=2030).rev().map(year).collect()
}

fn folders() -> Rc<[TreeNode]> {
    let file = |key: &'static str, name: &'static str| TreeNode::new(key, name);
    [
        TreeNode::new("travel", t("旅行")).children([
            file("plan", t("苏州两日行程")),
            file("gardens", t("园林预约")),
            TreeNode::new("photos", t("照片")).children([
                file("morning", t("平江路的清晨")),
                file("bridge", t("雨后的石桥")),
            ]),
        ]),
        TreeNode::new("work", t("工作")).children([
            file("notes", t("会议记录")),
            file("budget", t("年度预算")).disabled(true),
        ]),
    ]
    .into()
}

pub(super) static CASCADER: Sheet = Sheet {
    name: "Cascader",
    signature: "ui.cascader(id, label, nodes, &selected, change)",
    usage: "用于层级固定、只需要最后一级的选择，例如地区。层级不固定时使用树形选择。",
    pointer: "指针在上一级停留片刻或点击后，下一级在同一个面板的右侧展开。右侧放不下时整个面板向左移动。点击最后一级完成选择。",
    keyboard: &[
        ("↓", "从搜索框进入列表，或移动到下一项。"),
        ("→ / Enter", "展开下一级。"),
        ("←", "回到上一级。"),
        ("Enter", "选择最后一级。"),
        ("Esc", "关闭，焦点回到字段。"),
    ],
    sizes: "行高 32，触控 44。每级宽 192、高 260，各自滚动。窗口宽度小于 768 时一次显示一级，顶部可以返回上一级；更宽但放不下时各级横向滚动。",
    parameters: &[
        ID,
        LABEL,
        NODES,
        (
            "selected",
            "&[SharedString]",
            "必填",
            "从第一级到最后一级的键，没有选择时为空。",
        ),
        (
            "change",
            "&[SharedString]",
            "必填",
            "接收完整的路径，清除时为空。",
        ),
        PLACEHOLDER,
        REQUIRED,
        WIDTH,
        DISABLED,
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let chosen = g
            .samples
            .kit
            .names("cascader", &["jiangsu", "suzhou", "gusu"]);
        vec![
            story(
                "选择地区",
                "打开后逐级选择，也可以直接搜索，例如“苏 昆”。",
                "ui.cascader(\"place\", \"地区\", self.places.clone(), &self.place,\n    cx.listener(|this, path: &[SharedString], _, cx| {\n        this.place = path.to_vec();\n        cx.notify();\n    }))",
                row(12.).child(
                    ui.cascader(
                        "demo-cascader",
                        t("地区"),
                        places(),
                        &chosen,
                        names(cx, "cascader"),
                    )
                    .width(280.),
                ),
                |g, _, _| g.samples.kit.clear("cascader"),
            ),
            story(
                "靠近右边",
                "右侧放不下时，整个面板向左移动，各级仍从左到右排列。",
                "ui.cascader(id, label, places, &place, change)",
                row(12.).justify_end().child(
                    ui.cascader(
                        "cascader-right",
                        t("地区"),
                        places(),
                        &chosen,
                        names(cx, "cascader"),
                    )
                    .width(280.),
                ),
                |g, _, _| g.samples.kit.clear("cascader"),
            ),
            story(
                "长列表与深层级",
                "再次打开时展开已选的路径，并把每一级滚动到对应的位置。",
                "ui.cascader(id, label, archives, &chosen, change)",
                row(12.).child(
                    ui.cascader(
                        "cascader-long",
                        t("档案"),
                        archives(),
                        &g.samples.kit.names("cascader.long", &DEEP),
                        names(cx, "cascader.long"),
                    )
                    .width(280.),
                ),
                |g, _, _| g.samples.kit.clear("cascader.long"),
            ),
            story(
                "停用",
                "保留当前值，不能打开。",
                "ui.cascader(id, label, places, &place, change).disabled(true)",
                row(12.).child(
                    ui.cascader(
                        "cascader-off",
                        t("地区"),
                        places(),
                        &["zhejiang".into(), "hangzhou".into(), "xihu".into()],
                        |_, _, _| {},
                    )
                    .disabled(true),
                ),
                keep,
            ),
        ]
    },
};

pub(super) static TREE_SELECT: Sheet = Sheet {
    name: "TreeSelect",
    signature: "ui.tree_select(id, label, nodes, &selected, change)",
    usage: "用于层级深浅不一的内容，例如文件夹和部门。始终需要看到整棵树时直接使用树形列表。",
    pointer: "点击箭头展开分支，点击名称选择。多选时点击分支会勾选它的全部下级。",
    keyboard: &[
        ("↓", "从搜索框进入树，或移动到下一项。"),
        ("→ / ←", "展开或收起分支。"),
        ("Enter / Space", "选择当前项，多选时切换勾选。"),
        ("Esc", "关闭，焦点回到字段。"),
    ],
    sizes: "行高 32，触控 44。树最高 260，超出后滚动。",
    parameters: &[
        ID,
        LABEL,
        NODES,
        ("selected", "&[SharedString]", "必填", "选中的键。"),
        (
            "change",
            "&[SharedString]",
            "必填",
            "接收全部选中的键，清除时为空。",
        ),
        (
            ".multiple",
            "—",
            "单选",
            "显示复选框，结果只包含没有下级的项。",
        ),
        (
            ".leaves_only",
            "—",
            "任意一级",
            "只能选择没有下级的项，点击分支改为展开。",
        ),
        PLACEHOLDER,
        REQUIRED,
        WIDTH,
        DISABLED,
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        vec![
            story(
                "选择位置",
                "分支和文档都可以选择。输入文字时按完整路径查找。",
                "ui.tree_select(\"folder\", \"位置\", self.folders.clone(), &self.folder, choose)",
                row(12.).child(
                    ui.tree_select(
                        "demo-tree-select",
                        t("位置"),
                        folders(),
                        &kit.names("folder", &["bridge"]),
                        names(cx, "folder"),
                    )
                    .width(280.),
                ),
                |g, _, _| g.samples.kit.clear("folder"),
            ),
            story(
                "多选",
                "勾选分支会选中它的全部文档，停用的除外。部分选中时显示横线。",
                "ui.tree_select(\"files\", \"文档\", folders, &self.files, choose).multiple()",
                row(12.).child(
                    ui.tree_select(
                        "demo-tree-checks",
                        t("文档"),
                        folders(),
                        &kit.names("files", &["plan", "morning"]),
                        names(cx, "files"),
                    )
                    .multiple()
                    .width(280.),
                ),
                |g, _, _| g.samples.kit.clear("files"),
            ),
        ]
    },
};

pub(super) static EMOJI: Sheet = Sheet {
    name: "EmojiPicker",
    signature: "ui.emoji_picker(id, choose)",
    usage: "放在 `.flush()` 的 Popover 中，用于在正文或评论里插入表情。需要标点和单位时使用符号选择。",
    pointer: "点击表情完成选择，点击底部图标跳到对应分类。",
    keyboard: &[
        ("输入文字", "按中文或英文名称搜索。"),
        ("↑ ↓ ← →", "移动高亮，输入框保持焦点。"),
        ("Enter", "选择高亮的表情。"),
    ],
    sizes: "宽 384，列表高 288，每行 10 个。",
    parameters: &[
        ID,
        (
            "choose",
            "&SharedString",
            "必填",
            "接收表情本身，面板由宿主关闭。",
        ),
        (
            ".recent",
            "IntoIterator<SharedString>",
            "空",
            "最近使用的表情，由宿主保存，新的在前。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let used = kit.names("emoji.used", &[]);
        let shown: String = match used.first() {
            Some(sign) => fill(t("平江路的清晨 {}"), &[sign]),
            None => t("平江路的清晨").into(),
        };
        vec![story(
            "插入表情",
            "试试搜索“火箭”或“rocket”。选过的表情出现在“最近使用”。",
            "ui.popover(\"emoji\", trigger).flush().width(384.).child(\n    ui.emoji_picker(\"signs\", cx.listener(|this, sign: &SharedString, _, cx| {\n        this.insert(sign, cx);\n    })).recent(self.recent.clone()),\n)",
            column(12.)
                .items_center()
                .child(
                    ui.popover(
                        "demo-emoji",
                        ui.button("demo-emoji-open", t("插入表情"), ButtonKind::Neutral)
                            .icon(IconName::Smile),
                    )
                    .flush()
                    .width(384.)
                    .open(kit.is("emoji.open", false))
                    .on_open_change(super::state::flag(cx, "emoji.open"))
                    .child(
                        ui.emoji_picker(
                            "demo-signs",
                            cx.listener(|g, sign: &SharedString, _, cx| {
                                let mut used = g.samples.kit.names("emoji.used", &[]);
                                used.retain(|old| old != sign);
                                used.insert(0, sign.clone());
                                used.truncate(10);
                                g.samples.kit.put_names("emoji.used", &used);
                                g.samples.kit.put("emoji.open", 0.);
                                cx.notify();
                            }),
                        )
                        .recent(used),
                    ),
                )
                .child(div().text_size(px(16.)).child(shown)),
            |g, _, _| g.samples.kit.clear("emoji."),
        )]
    },
};
