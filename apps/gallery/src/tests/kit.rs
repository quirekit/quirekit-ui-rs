use super::*;
pub(super) use crate::testing::{Check, visit};
use gpui_kit::{TestSupportExt, WindowHandle, point};
use quirekit_ui::{Colors, Controls};

/// Parts of a compound control are named after the control.
fn trigger() -> gpui_kit::ElementId {
    (gpui_kit::ElementId::from("demo-combobox"), "trigger").into()
}

fn thumb(w: &mut Window) -> String {
    let thumb = w.within("demo-slider").find(("thumb", 0usize));
    thumb.value().unwrap_or_default().to_owned()
}

#[gpui_kit::test]
fn every_kit_page_shows_examples_api_and_interaction_in_both_densities(cx: &mut TestAppContext) {
    crate::testing::pages_show_all_sections(cx, |_| true);
}

#[gpui_kit::test]
fn a_split_tool_applies_on_the_left_and_opens_on_the_right(cx: &mut TestAppContext) {
    let action = || gpui_kit::ElementId::from((gpui_kit::ElementId::from("demo-split"), "action"));
    let more = || gpui_kit::ElementId::from((gpui_kit::ElementId::from("demo-split"), "more"));
    // The last color of the panel; nothing else on the page has its id.
    let swatch = |w: &mut Window| w.find_all(3usize);
    visit(
        cx,
        "ToolSplit",
        &[
            &|w, cx| {
                let (left, right) = (w.find(action()).bounds(), w.find(more()).bounds());
                assert_eq!(left.size, gpui_kit::size(px(28.), px(28.)));
                assert_eq!(right.size, gpui_kit::size(px(16.), px(28.)));
                assert_eq!(left.right(), right.left());
                assert_eq!(w.find(action()).label(), Some("字体颜色"));
                assert_eq!(w.find(more()).label(), Some("选择字体颜色"));
                w.click(action(), cx);
            },
            &|w, cx| {
                assert!(swatch(w).is_empty(), "only the arrow opens");
                w.click(more(), cx);
            },
            &|w, cx| {
                assert_eq!(swatch(w).len(), 1);
                w.within("demo-split-colors").click(2usize, cx);
            },
            &|w, _| assert!(swatch(w).is_empty()),
        ],
    );
}

#[gpui_kit::test]
fn slider_follows_keys_and_the_pointer(cx: &mut TestAppContext) {
    visit(
        cx,
        "Slider",
        &[
            &|w, cx| {
                let track = w.find("demo-slider").bounds();
                w.click_at("demo-slider", point(px(2.), track.size.height / 2.), cx);
            },
            &|w, cx| {
                let low: f32 = thumb(w).trim_end_matches('%').parse().unwrap();
                assert!(low < 5., "{low}");
                w.press("end", cx);
            },
            &|w, cx| {
                assert!(thumb(w).starts_with("100"));
                w.press("left", cx);
            },
            &|w, _| assert!(thumb(w).starts_with("99")),
        ],
    );
}

#[gpui_kit::test]
fn a_slider_keeps_the_length_of_its_track(cx: &mut TestAppContext) {
    for id in ["demo-slider", "slider-range", "slider-shift"] {
        let first = std::cell::Cell::new(None);
        let check = |w: &mut Window, cx: &mut App| {
            let slider = w.within(id);
            let place = (slider.find("track").bounds(), slider.find("value").bounds());
            assert_eq!(place, first.get().unwrap_or(place), "{id}");
            first.set(Some(place));
            w.press("pageup", cx);
        };
        let start = |w: &mut Window, cx: &mut App| {
            w.click_at(id, point(px(2.), px(8.)), cx);
            w.press("home", cx);
        };
        let mut steps: Vec<Check> = vec![&start];
        steps.extend((0..12).map(|_| &check as Check));
        visit(cx, "Slider", &steps);
    }
}

#[gpui_kit::test]
fn plain_text_is_edited_from_its_pen(cx: &mut TestAppContext) {
    let left = std::cell::Cell::new(px(0.));
    let value = |w: &mut Window| {
        w.find("demo-editable")
            .value()
            .unwrap_or_default()
            .to_owned()
    };
    visit(
        cx,
        "Editable",
        &[
            &|w, cx| {
                left.set(w.within("demo-editable").find("text").bounds().left());
                w.within("demo-editable").click("text", cx);
            },
            &|w, cx| {
                assert!(w.within("demo-editable").try_find("text").is_some());
                w.within("demo-editable").click("edit", cx);
            },
            &|w, cx| {
                // Everything is selected, so typing replaces it.
                w.input("晚上", cx);
            },
            &|w, cx| {
                assert_eq!(value(w), "晚上");
                w.press("escape", cx);
            },
            &|w, cx| {
                let text = w.within("demo-editable").find("text").bounds();
                assert_eq!(text.left(), left.get());
                assert_eq!(w.find("demo-editable").label(), Some("标题，平江路的清晨"));
                w.within("demo-editable").click("edit", cx);
            },
            &|w, cx| w.input("晚上", cx),
            &|w, cx| w.press("enter", cx),
            &|w, _| assert_eq!(w.find("demo-editable").label(), Some("标题，晚上")),
        ],
    );
}

#[gpui_kit::test]
fn a_block_is_edited_from_anywhere_and_kept_on_leaving(cx: &mut TestAppContext) {
    visit(
        cx,
        "Editable",
        &[
            &|w, cx| w.click("editable-block", cx),
            &|w, cx| w.input("周末", cx),
            &|w, cx| w.within("demo-editable").click("text", cx),
            &|w, _| {
                assert_eq!(
                    w.find("editable-block").label(),
                    Some("文档标题，周末，点击编辑")
                )
            },
        ],
    );
}

#[gpui_kit::test]
fn files_are_picked_checked_and_named(cx: &mut TestAppContext) {
    let folder = std::env::temp_dir().join(format!("quirekit-drop-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let [good, bad] = ["行程.docx", "地图.png"].map(|name| {
        let path = folder.join(name);
        std::fs::write(&path, "文件").unwrap();
        path
    });
    let window = visit(
        cx,
        "DropZone",
        &[
            &|w, cx| w.click("demo-drop", cx),
            // The window is open, so a second press does nothing.
            &|w, cx| w.click("demo-drop", cx),
        ],
    );
    let reasons = |cx: &mut TestAppContext| {
        cx.run_until_parked();
        cx.update_window(window.into(), |_, w, cx| {
            w.render_frame(cx);
            let refused = w.find_all(("refused", 0usize));
            refused
                .first()
                .and_then(|row| row.label().map(str::to_owned))
        })
        .unwrap()
    };
    let press = |key: &str, cx: &mut TestAppContext| {
        cx.update_window(window.into(), |_, w, cx| w.press(key, cx))
            .unwrap();
        cx.run_until_parked();
    };
    cx.simulate_path_prompt_response(|options| {
        assert!(options.files && !options.directories && !options.multiple);
        Some(vec![bad.clone()])
    });
    let refusal = "地图.png：格式不符，只支持 DOCX、PDF、OFD";
    assert_eq!(reasons(cx).as_deref(), Some(refusal));
    // Closing the window changes nothing.
    press("enter", cx);
    cx.simulate_path_prompt_response(|_| None);
    assert_eq!(reasons(cx).as_deref(), Some(refusal));
    press("space", cx);
    cx.simulate_path_prompt_response(|_| Some(vec![good.clone()]));
    assert_eq!(reasons(cx), None);
    std::fs::remove_dir_all(&folder).unwrap();
}

#[gpui_kit::test]
fn table_sorts_and_selects_without_mixing_the_two(cx: &mut TestAppContext) {
    visit(
        cx,
        "Table",
        &[
            &|w, cx| {
                assert_eq!(
                    w.within("demo-table").find(("row", 1usize)).selected(),
                    Some(true)
                );
                w.within("demo-table").click(("row", 0usize), cx);
            },
            &|w, cx| {
                assert_eq!(
                    w.within("demo-table").find(("row", 0usize)).selected(),
                    Some(true)
                );
                w.within("demo-table").click(("column", 0usize), cx);
            },
            &|w, _| {
                assert_eq!(
                    w.within("demo-table").find(("row", 0usize)).selected(),
                    Some(false)
                );
            },
        ],
    );
}

#[gpui_kit::test]
fn tree_opens_branches_and_walks_visible_rows(cx: &mut TestAppContext) {
    visit(
        cx,
        "Tree",
        &[
            &|w, cx| {
                assert!(w.within("demo-tree").try_find("lake").is_none());
                w.within("demo-tree").click("hangzhou", cx);
            },
            &|w, cx| w.press("right", cx),
            &|w, cx| {
                assert!(w.within("demo-tree").try_find("lake").is_some());
                w.press("right", cx);
            },
            &|w, cx| {
                let lake = w.within("demo-tree").find("lake");
                assert_eq!(lake.selected(), Some(true));
                w.press("left", cx);
            },
            &|w, _| {
                let parent = w.within("demo-tree").find("hangzhou");
                assert_eq!(parent.selected(), Some(true));
            },
        ],
    );
}

#[gpui_kit::test]
fn combobox_filters_while_typing_and_returns_focus(cx: &mut TestAppContext) {
    let handle = visit(cx, "Combobox", &[&|w, cx| w.click(trigger(), cx)]);
    cx.run_until_parked();
    cx.simulate_input(handle.into(), "绍");
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        assert!(w.try_find(("city", 0usize)).is_none());
        assert!(w.try_find(("city", 4usize)).is_some());
    })
    .unwrap();
    cx.simulate_keystrokes(handle.into(), "enter");
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        assert!(w.try_find(("city", 4usize)).is_none());
        let button = w.find(trigger());
        assert!(button.label().unwrap().contains("绍兴"));
        assert_eq!(button.focused(), Some(true));
    })
    .unwrap();
}

#[gpui_kit::test]
fn combobox_offers_the_number_typed(cx: &mut TestAppContext) {
    let button = || gpui_kit::ElementId::from((gpui_kit::ElementId::from("combo-size"), "trigger"));
    let handle = visit(cx, "Combobox", &[&|w, cx| w.click(button(), cx)]);
    let mut labels = Vec::new();
    // Out of range, then one that is not listed.
    for text in ["400", "13"] {
        cx.run_until_parked();
        cx.simulate_input(handle.into(), text);
        cx.run_until_parked();
        cx.simulate_keystrokes(handle.into(), "enter");
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            labels.push(w.find(button()).label().unwrap().to_string());
        })
        .unwrap();
        cx.simulate_keystrokes(handle.into(), "secondary-a backspace");
    }
    assert_eq!(labels, ["字号，12", "字号，13"]);
}

#[gpui_kit::test]
fn a_long_combobox_draws_the_rows_in_view_below_their_titles(cx: &mut TestAppContext) {
    let button = || gpui_kit::ElementId::from((gpui_kit::ElementId::from("combo-font"), "trigger"));
    let drawn = |cx: &mut TestAppContext, handle: WindowHandle<Root>| {
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            let list = w.find("results").bounds();
            let rows: Vec<usize> = (0..306)
                .filter(|&at| {
                    let row = w.try_find(("font", at)).map(|row| row.bounds());
                    row.is_some_and(|row| row.top() >= list.top() && row.bottom() <= list.bottom())
                })
                .collect();
            let built = (0..306usize).filter(|&at| w.try_find(("font", at)).is_some());
            (rows, built.count(), list.size)
        })
        .unwrap()
    };
    let handle = visit(cx, "Combobox", &[&|w, cx| w.click(button(), cx)]);
    let (rows, built, size) = drawn(cx, handle);
    assert_eq!(rows[..3], [0, 1, 2]);
    assert!(built < 20, "{built} rows are built");
    assert_eq!((size.width, size.height), (px(280.), px(240.)));

    cx.simulate_keystrokes(handle.into(), &["down"; 40].join(" "));
    let (rows, built, _) = drawn(cx, handle);
    assert_eq!(rows.last(), Some(&42), "the row the keyboard is on");
    assert!(built < 20, "{built} rows are built");

    cx.simulate_input(handle.into(), "120");
    let (rows, built, size) = drawn(cx, handle);
    assert_eq!((rows, built), (vec![125], 1));
    // One title, and one row with its description beside the name.
    assert_eq!(size.height, px(4. + 26. + 28. + 4.));

    cx.simulate_keystrokes(handle.into(), "enter");
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        assert_eq!(w.find(button()).label(), Some("字体，本机字体 120"));
        w.click(button(), cx);
    })
    .unwrap();
    let (rows, ..) = drawn(cx, handle);
    assert!(rows.contains(&125), "the chosen row is in view: {rows:?}");
}

#[gpui_kit::test]
fn a_color_field_takes_a_color_mixes_one_and_clears_it(cx: &mut TestAppContext) {
    let button =
        || gpui_kit::ElementId::from((gpui_kit::ElementId::from("demo-color-field"), "trigger"));
    let shows = |w: &mut Window, words: &str| {
        assert_eq!(
            w.find(button()).label(),
            Some(format!("文字颜色，{words}").as_str())
        );
    };
    let open = |w: &Window, id: &'static str| w.try_find(id).is_some();
    visit(
        cx,
        "ColorField",
        &[
            &|w, cx| {
                shows(w, "自动");
                w.click(button(), cx);
            },
            &|w, cx| w.within(("colors", 0usize)).click(7usize, cx),
            &|w, cx| {
                assert!(!open(w, "color-panel"), "choosing closes it");
                shows(w, "#3E63DD");
                w.click(button(), cx);
            },
            &|w, cx| w.click("more", cx),
            &|w, _| {
                let (palette, editor) = (w.find("color-panel"), w.find("color-editor-panel"));
                assert_eq!(palette.bounds().size.width, px(286.));
                assert_eq!(editor.bounds().size.width, px(304.));
                assert!(!palette.bounds().intersects(&editor.bounds()));
            },
            // The bottom left corner is black, which keeps the hue.
            &|w, cx| {
                let area = w.find(("track", 0usize)).bounds();
                let corner = point(px(1.), area.size.height - px(1.));
                w.click_at(("track", 0usize), corner, cx);
            },
            &|w, _| assert!(open(w, "color-editor-panel"), "it changes as it goes"),
            &|w, cx| w.press("escape", cx),
            &|w, _| {
                assert!(!open(w, "color-editor-panel") && open(w, "color-panel"));
                assert_eq!(w.within("recent").find(0usize).label(), Some("#010101"));
            },
            &|w, cx| w.press("escape", cx),
            &|w, cx| {
                assert!(!open(w, "color-panel"));
                shows(w, "#010101");
                w.click(button(), cx);
            },
            &|w, cx| w.click("reset", cx),
            &|w, _| shows(w, "自动"),
        ],
    );
}

#[gpui_kit::test]
fn confirm_runs_once_and_only_after_agreement(cx: &mut TestAppContext) {
    visit(
        cx,
        "Confirm",
        &[
            &|w, cx| w.click("demo-confirm-open", cx),
            &|w, cx| w.click("confirm-cancel", cx),
            &|w, cx| {
                assert!(w.try_find("confirm-accept").is_none());
                assert_ne!(w.find("demo-confirm-open").disabled(), Some(true));
                w.click("demo-confirm-open", cx);
            },
            &|w, cx| w.click("confirm-accept", cx),
            &|w, _| assert_eq!(w.find("demo-confirm-open").disabled(), Some(true)),
        ],
    );
}

#[gpui_kit::test]
fn context_menu_opens_at_the_pointer_and_closes_on_escape(cx: &mut TestAppContext) {
    visit(
        cx,
        "ContextMenu",
        &[
            &|w, cx| w.right_click("demo-context", cx),
            &|w, _| {
                let area = w.find("demo-context").bounds();
                let menu = w.find(("menu", 0usize)).bounds();
                assert!(
                    (menu.left() - area.center().x).abs() < px(12.),
                    "{menu:?} {area:?}"
                );
                assert!(
                    (menu.top() - area.center().y).abs() < px(12.),
                    "{menu:?} {area:?}"
                );
            },
            &|w, cx| w.press("escape", cx),
            &|w, _| assert!(w.try_find(("menu", 0usize)).is_none()),
        ],
    );
}

#[gpui_kit::test]
fn drawer_stays_on_its_edge_and_closes(cx: &mut TestAppContext) {
    visit(
        cx,
        "Drawer",
        &[
            &|w, cx| w.click("demo-drawer-open", cx),
            &|w, cx| {
                let panel = w.find("dialog-panel").bounds();
                let edge = w.fully_visible_bounds().bottom();
                assert!((panel.bottom() - edge).abs() < px(1.), "{panel:?}");
                w.press("escape", cx);
            },
            &|w, _| assert!(w.try_find("dialog-panel").is_none()),
        ],
    );
}

#[gpui_kit::test]
fn small_value_controls_report_each_change(cx: &mut TestAppContext) {
    visit(
        cx,
        "Pagination",
        &[
            &|w, cx| w.within("demo-pages").click("next-page", cx),
            &|w, cx| {
                let page = w.within("demo-pages").find(("page", 5usize));
                assert_eq!(page.checked(), Some(true));
                w.within("demo-pages").click(("page", 20usize), cx);
            },
            &|w, _| {
                let next = w.within("demo-pages").find("next-page");
                assert_eq!(next.disabled(), Some(true));
            },
            &|w, cx| open_page(w, "Rating", cx),
            &|w, cx| w.within("demo-rating").click(("score", 1usize), cx),
            &|w, cx| {
                let score = w.find("demo-rating");
                assert!(score.value().unwrap().starts_with('1'));
                open_page(w, "ToggleGroup", cx);
            },
            &|w, cx| w.click("toggle-italic", cx),
            &|w, cx| {
                assert_eq!(w.find("demo-toggle").checked(), Some(true));
                assert_eq!(w.find("toggle-italic").checked(), Some(true));
                open_page(w, "Breadcrumb", cx);
            },
            &|w, cx| w.within("demo-path").click(("part", 1usize), cx),
            &|w, _| assert!(w.within("demo-path").try_find(("part", 2usize)).is_none()),
        ],
    );
}

#[gpui_kit::test]
fn grid_picker_covers_cells_by_pointer_keys_and_numbers(cx: &mut TestAppContext) {
    let covered = |w: &mut Window, size: &str| {
        let label = w.find("grid").label().unwrap_or_default().to_owned();
        assert!(label.ends_with(size), "{label} is not {size}");
    };
    visit(
        cx,
        "GridPicker",
        &[
            &|w, cx| w.click("demo-grid-open", cx),
            &|w, cx| {
                covered(w, "2 行 2 列");
                assert_eq!(w.find("grid").focused(), Some(true));
                w.press("down", cx);
                w.press("end", cx);
            },
            &|w, cx| {
                covered(w, "3 行 10 列");
                w.press("ctrl-home", cx);
            },
            &|w, cx| {
                covered(w, "1 行 1 列");
                // The third row's fourth cell.
                w.hover(("cell", 23usize), cx);
            },
            &|w, cx| {
                covered(w, "3 行 4 列");
                w.click("custom", cx);
            },
            &|w, cx| {
                w.press("secondary-a", cx);
                w.input("64", cx);
            },
            &|w, cx| {
                assert_eq!(w.find("insert").disabled(), Some(true), "64 is too many");
                w.press("secondary-a", cx);
                w.input("12", cx);
            },
            &|w, cx| w.press("enter", cx),
            &|w, cx| {
                assert!(w.try_find("grid").is_none(), "inserting closes the panel");
                w.click("demo-grid-open", cx);
            },
            &|w, cx| {
                covered(w, "2 行 2 列");
                w.click(("cell", 23usize), cx);
            },
            &|w, _| assert!(w.try_find("grid").is_none()),
        ],
    );
}

#[gpui_kit::test]
fn symbol_picker_inserts_by_pointer_and_keys(cx: &mut TestAppContext) {
    let open = |w: &mut Window| w.try_find("symbol-list").is_some();
    visit(
        cx,
        "SymbolPicker",
        &[
            &|w, cx| w.click("demo-symbols-open", cx),
            &|w, cx| w.click(("symbol", 4usize), cx),
            &|w, cx| {
                assert!(!open(w));
                w.click("demo-symbols-open", cx);
            },
            &|w, cx| {
                assert_eq!(w.find("symbol-list").focused(), Some(true));
                w.press("down", cx);
            },
            &|w, cx| w.press("end", cx),
            &|w, cx| w.press("enter", cx),
            &|w, _| assert!(!open(w)),
        ],
    );
}

#[gpui_kit::test]
fn preset_gallery_chooses_by_pointer_and_keys(cx: &mut TestAppContext) {
    let chosen = |w: &mut Window| {
        (0..3usize)
            .find(|at| w.find(("columns", *at)).selected() == Some(true))
            .unwrap()
    };
    visit(
        cx,
        "PresetGallery",
        &[
            &|w, cx| {
                assert_eq!(chosen(w), 1);
                w.click(("columns", 2usize), cx);
            },
            &|w, cx| {
                assert_eq!(chosen(w), 2);
                w.click("demo-presets", cx);
            },
            &|w, cx| w.press("left", cx),
            &|w, _| assert!(chosen(w) < 2),
        ],
    );
}

#[gpui_kit::test]
fn presets_shown_as_icons_are_squares_that_keep_their_names(cx: &mut TestAppContext) {
    let item = |w: &mut Window, at: usize| w.find(("numbering", at)).bounds();
    let handle = visit(
        cx,
        "PresetGallery",
        &[
            &|w, cx| {
                let (first, second) = (item(w, 0), item(w, 1));
                assert!((first.size.width - first.size.height).abs() < px(1.));
                assert!((second.left() - first.right() - px(4.)).abs() < px(1.));
                assert_eq!(w.find(("numbering", 1usize)).label(), Some("小写字母"));
                w.click(("numbering", 3usize), cx);
            },
            &|w, cx| {
                assert_eq!(w.find(("numbering", 0usize)).selected(), Some(true));
                w.click("demo-numbering", cx);
            },
            &|w, cx| w.press("left", cx),
            &|w, cx| w.press("right", cx),
            &|w, cx| {
                assert_eq!(w.find(("numbering", 1usize)).selected(), Some(true));
                w.hover(("numbering", 2usize), cx);
            },
        ],
    );
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(700));
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        assert_eq!(w.find("tooltip").label(), Some("中文数字"));
    })
    .unwrap();
}

#[gpui_kit::test]
fn tags_are_added_by_enter_and_removed_by_backspace(cx: &mut TestAppContext) {
    let handle = visit(
        cx,
        "TagsInput",
        &[&|w, cx| {
            assert!(w.within("demo-tags").try_find(("tag", 1usize)).is_some());
            w.click("demo-tags", cx);
        }],
    );
    cx.run_until_parked();
    cx.simulate_input(handle.into(), "园林");
    cx.simulate_keystrokes(handle.into(), "enter");
    let shown = |cx: &mut TestAppContext| {
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            (0..5usize)
                .filter(|&at| w.within("demo-tags").try_find(("tag", at)).is_some())
                .count()
        })
        .unwrap()
    };
    assert_eq!(shown(cx), 3);
    cx.simulate_keystrokes(handle.into(), "backspace");
    assert_eq!(shown(cx), 2);
}

#[gpui_kit::test]
fn textarea_keeps_line_breaks(cx: &mut TestAppContext) {
    let handle = visit(
        cx,
        "Input",
        &[&|w, cx| {
            for _ in 0..3 {
                w.scroll(
                    "guide-page",
                    gpui_kit::ScrollDelta::Pixels(point(px(0.), px(-500.))),
                    cx,
                );
            }
            let at = w.find("memo").bounds();
            assert!(at.size.height > px(60.), "{at:?}");
            w.click("memo", cx);
            w.press("secondary-a", cx);
        }],
    );
    cx.simulate_input(handle.into(), "甲");
    cx.simulate_keystrokes(handle.into(), "enter");
    cx.simulate_input(handle.into(), "乙");
    cx.simulate_keystrokes(handle.into(), "secondary-a secondary-c");
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("甲\n乙"));
}

/// Endless motion belongs to the window. Rendering the page for each frame would stutter.
#[gpui_kit::test]
fn loading_graphics_do_not_render_the_page_again(cx: &mut TestAppContext) {
    for (page, action) in [
        ("Progress", None),
        ("Skeleton", None),
        ("Spinner", Some("demo-export")),
        ("Button", Some("submit-job")),
    ] {
        let handle = visit(cx, page, &[]);
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            if let Some(action) = action {
                w.click(action, cx);
            }
        })
        .unwrap();
        // A short transition may follow the click.
        std::thread::sleep(std::time::Duration::from_millis(400));
        for _ in 0..3 {
            cx.run_until_parked();
            cx.update_window(handle.into(), |_, w, cx| {
                w.simulate_next_frame(cx);
                w.render_frame(cx);
            })
            .unwrap();
        }
        cx.update_window(handle.into(), |_, w, cx| {
            assert_eq!(w.simulate_next_frame(cx), 0, "{page}");
        })
        .unwrap();
    }
}

#[gpui_kit::test]
fn progress_catches_up_with_its_value(cx: &mut TestAppContext) {
    let handle = visit(cx, "Progress", &[]);
    let mut frames = 0;
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        let track = w.find("progress-value").bounds();
        w.click_at("progress-value", point(px(2.), track.size.height / 2.), cx);
    })
    .unwrap();
    loop {
        std::thread::sleep(std::time::Duration::from_millis(8));
        let waiting = cx
            .update_window(handle.into(), |_, w, cx| {
                w.render_frame(cx);
                w.simulate_next_frame(cx)
            })
            .unwrap();
        if waiting == 0 {
            break;
        }
        frames += 1;
        assert!(frames < 200, "the bar never arrives");
    }
    assert!(frames > 3, "the bar should ease toward its value");
}

/// Two fields, one of which has a unit beside its label.
struct Fields;

impl Render for Fields {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Controls::desktop(Colors::current(cx));
        let boxed = |id: &'static str, field: quirekit_ui::Field| {
            div()
                .id(id)
                .test_support()
                .child(field.child(div().h(px(28.))))
        };
        div()
            .w(px(200.))
            .child(boxed("plain", ui.field("字号")))
            .child(boxed("unit", ui.field("字号").meta("磅")))
    }
}

#[gpui_kit::test]
fn a_unit_stays_on_the_line_of_its_label(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let handle = cx.open_window(size(px(300.), px(300.)), |window, cx| {
        let fields = cx.new(|_| Fields);
        Root::new(fields, window, cx)
    });
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        let plain = w.find("plain").bounds().size;
        assert_eq!(w.find("unit").bounds().size, plain);
    })
    .unwrap();
}
