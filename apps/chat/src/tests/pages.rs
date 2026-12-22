use super::*;
use gpui_kit::test::ElementSnapshot;
use quirekit_gallery::testing::{self, pointer::*};

#[rustfmt::skip]
const PARTS: &[Parts] = &[
    ("Prose", "", &[("收起代码", HAND)]),
    ("MessageList", "", &[("消息列表", ARROW), ("引用来源，共 3 项", HAND), ("下一个版本", NO), ("输入消息", TEXT), ("发送", NO)]),
    ("MessageList", "重新回答", &[("复制消息", HAND)]),
    ("MessageList", "更多操作", &[("插入文档", HAND)]),
    ("MessageList", "引用文档", &[("调查报告终稿", HAND), ("会议记录", NO)]),
    ("Message", "", &[("思考过程，已完成", HAND), ("已切换到离线词典，网络恢复后会自动更新。", ARROW)]),
    ("Message", "读取文档，共 38 页、14 个表格，已完成", &[("复制", HAND)]),
    ("Message", "更多操作", &[("插入文档", HAND)]),
    ("Composer", "", &[("输入消息", TEXT), ("发送", NO), ("预览图片：平江路.png", HAND), ("平江路.png，PNG · 94 KB", HAND)]),
    ("Composer", "查看后面的附件", &[("查看前面的附件", HAND)]),
    ("MessageActions", "", &[("复制消息", HAND), ("有帮助", HAND), ("上一个版本", HAND)]),
    ("MessageActions", "更多操作", &[("删除", HAND)]),
    ("Confirmation", "", &[("允许", HAND), ("拒绝", HAND), ("开始改写", HAND)]),
    ("Process", "", &[("已完成 3 个步骤，检索资料、读取文档、核对数据，已完成", HAND), ("引用来源，共 3 项", HAND)]),
    ("ChatControls", "", &[("发送", HAND), ("输入消息", TEXT)]),
];

fn own(page: &str) -> bool {
    EXTENSION.groups.iter().any(|(_, parts)| {
        let mut entries = parts.iter().copied().flatten();
        entries.any(|entry| entry.name == page)
    })
}

#[gpui_kit::test]
fn every_page_shows_examples_api_and_interaction_in_both_densities(cx: &mut TestAppContext) {
    cx.update(|cx| extend(&EXTENSION, cx));
    testing::pages_show_all_sections(cx, own);
}

#[gpui_kit::test]
fn every_part_has_its_cursor(cx: &mut TestAppContext) {
    cx.update(|cx| extend(&EXTENSION, cx));
    has_cursors(cx, PARTS);
}

#[gpui_kit::test]
fn a_page_to_press_declares_its_cursors(cx: &mut TestAppContext) {
    cx.update(|cx| extend(&EXTENSION, cx));
    declares_cursors(cx, PARTS, own);
}

/// The button leads somewhere, rather than only looking right.
#[gpui_kit::test]
fn allowing_a_request_answers_it(cx: &mut TestAppContext) {
    cx.update(|cx| extend(&EXTENSION, cx));
    let allow =
        |all: &[ElementSnapshot]| all.iter().filter(|it| it.label() == Some("允许")).count();
    let (window, before) = open(cx, "Confirmation", "允许");
    assert_eq!(allow(&elements(cx, window)), allow(&before) - 1);
}
