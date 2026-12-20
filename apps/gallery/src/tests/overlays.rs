use super::*;
use gpui_kit::{
    Entity,
    component::input::{InputState, TextareaState},
};
use quirekit_ui::ButtonKind;
use std::time::Duration;

fn item(row: usize) -> gpui_kit::ElementId {
    ("item", row).into()
}

/// Press and release in separate updates, so deferred work runs between them as it does for input.
fn press_at(cx: &mut TestAppContext, handle: gpui_kit::AnyWindowHandle, id: &'static str) {
    use gpui_kit::{InputEvent as _, MouseButton, MouseDownEvent, MouseUpEvent};
    let mut position = Default::default();
    cx.update_window(handle, |_, w, cx| {
        w.hover(id, cx);
        position = w.find(id).bounds().center();
        let event = MouseDownEvent {
            button: MouseButton::Left,
            position,
            click_count: 1,
            ..Default::default()
        };
        w.dispatch_event(event.to_platform_input(), cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle, |_, w, cx| {
        w.render_frame(cx);
        let event = MouseUpEvent {
            button: MouseButton::Left,
            position,
            click_count: 1,
            ..Default::default()
        };
        w.dispatch_event(event.to_platform_input(), cx);
    })
    .unwrap();
    cx.run_until_parked();
}

fn focus(w: &mut Window, cx: &mut App, id: &'static str) {
    for _ in 0..140 {
        if w.find(id).focused() == Some(true) {
            return;
        }
        w.press("tab", cx);
    }
    panic!("{id} is not reachable by Tab");
}

type Check<'a> = &'a dyn Fn(&mut Window, &mut App);

/// Deferred focus and commands run between window updates, as they do in the application.
fn steps(cx: &mut TestAppContext, page: &'static str, checks: &[Check]) {
    let (handle, _) = open_gallery(cx, 1060., 1000.);
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        w.click("docs", cx);
        open_page(w, page, cx);
    })
    .unwrap();
    for check in checks {
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            check(w, cx);
        })
        .unwrap();
    }
}

#[gpui_kit::test]
fn select_keyboard_skips_disabled_and_restores_focus(cx: &mut TestAppContext) {
    steps(
        cx,
        "Select",
        &[
            &|w, cx| {
                assert_eq!(w.find("street").disabled(), Some(true));
                w.click("city", cx);
            },
            &|w, cx| {
                assert_eq!(w.find("options").focused(), Some(true));
                for _ in 0..3 {
                    w.press("down", cx);
                }
                // Suzhou, Hangzhou, then Yangzhou. Shaoxing is unavailable.
                w.press("enter", cx);
            },
            &|w, cx| {
                assert!(w.try_find("options").is_none());
                assert_eq!(w.find("city").value(), Some("扬州"));
                assert_eq!(w.find("city").focused(), Some(true));
                assert_ne!(w.find("street").disabled(), Some(true));
                w.press("down", cx);
            },
            &|w, cx| {
                assert_eq!(w.find("city-yangzhou").selected(), Some(true));
                w.press("home", cx);
                w.press("escape", cx);
            },
            &|w, _| {
                assert!(w.try_find("options").is_none());
                assert_eq!(w.find("city").value(), Some("扬州"));
            },
        ],
    );
}

#[gpui_kit::test]
fn select_trigger_toggles_and_a_press_outside_closes(cx: &mut TestAppContext) {
    steps(
        cx,
        "Select",
        &[
            &|w, cx| {
                w.click("city", cx);
                assert!(w.try_find("options").is_some());
                w.click("city", cx);
                assert!(w.try_find("options").is_none());
                w.click("city", cx);
                w.click("demo-reset", cx);
                assert!(w.try_find("options").is_none());
                w.within("points").click("trigger", cx);
            },
            &|w, _| {
                // A long list opens on its current value, which is below the first rows.
                let list = w.find("options").bounds();
                let row = w.find(("points", 6usize)).bounds();
                assert_eq!(list.intersect(&row), row);
                assert!(list.size.height <= px(248.));
            },
        ],
    );
}

#[gpui_kit::test]
fn popover_survives_a_nested_list(cx: &mut TestAppContext) {
    let (handle, _) = open_gallery(cx, 1060., 1000.);
    let at = |cx: &mut TestAppContext, check: &dyn Fn(&mut Window, &mut App)| {
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            check(w, cx);
        })
        .unwrap();
    };
    at(cx, &|w, cx| {
        w.click("docs", cx);
        open_page(w, "Popover", cx);
    });
    for id in ["demo-page", "demo-columns", "columns-3"] {
        press_at(cx, handle.into(), id);
    }
    at(cx, &|w, _| {
        assert!(w.try_find("popover-panel").is_some());
        assert!(w.try_find("options").is_none());
        assert_eq!(w.find("demo-columns").value(), Some("三栏"));
    });
    press_at(cx, handle.into(), "demo-columns");
    at(cx, &|w, cx| w.press("escape", cx));
    at(cx, &|w, cx| {
        // Escape closes one level at a time.
        assert!(w.try_find("options").is_none());
        assert!(w.try_find("popover-panel").is_some());
        w.press("escape", cx);
    });
    at(cx, &|w, _| assert!(w.try_find("popover-panel").is_none()));
    press_at(cx, handle.into(), "open-feature");
    press_at(cx, handle.into(), "finish-feature");
    at(cx, &|w, _| assert!(w.try_find("popover-panel").is_none()));
    press_at(cx, handle.into(), "open-ink");
    at(cx, &|w, cx| w.within("popover-ink").click(2usize, cx));
    at(cx, &|w, cx| {
        assert!(w.try_find("popover-panel").is_none());
        w.click("docs-search", cx);
        focus(w, cx, "demo-page");
        w.press("enter", cx);
    });
    at(cx, &|w, cx| {
        assert!(w.try_find("popover-panel").is_some());
        w.press("escape", cx);
    });
    at(cx, &|w, _| {
        assert_eq!(w.find("demo-page").focused(), Some(true))
    });
}

#[gpui_kit::test]
fn menu_runs_commands_from_the_keyboard(cx: &mut TestAppContext) {
    steps(
        cx,
        "Menu",
        &[
            &|w, cx| {
                w.click("demo-menu-button", cx);
                assert!(w.try_find(("menu", 0usize)).is_some());
                w.press("down", cx);
                w.press("down", cx);
                w.press("down", cx);
                // Paste and the separator are skipped, so the third row is the destructive one.
                w.press("enter", cx);
            },
            &|w, cx| {
                assert!(w.try_find(("menu", 0usize)).is_none());
                w.click("demo-menu-button", cx);
                w.press("escape", cx);
            },
            &|w, cx| {
                assert!(w.try_find(("menu", 0usize)).is_none());
                w.click("demo-menu-button", cx);
                w.within("rows").click(item(2), cx);
                assert!(
                    w.try_find(("menu", 0usize)).is_some(),
                    "disabled rows do nothing"
                );
                w.click("demo-menu-button", cx);
                assert!(w.try_find(("menu", 0usize)).is_none());
            },
        ],
    );
}

#[gpui_kit::test]
fn menu_checks_share_a_column_at_the_end_of_the_row(cx: &mut TestAppContext) {
    steps(
        cx,
        "Menu",
        &[&|w, cx| {
            w.click("view-button", cx);
            w.render_frame(cx);
            let rows = [1usize, 2, 4, 5, 6];
            let checked = rows.map(|row| w.find(item(row)).checked());
            assert_eq!(checked, [true, false, false, true, false].map(Some));
            for row in rows {
                let bounds = w.find(item(row)).bounds();
                let mark = w.within(item(row)).find("mark").bounds();
                assert_eq!(bounds.size.height, px(32.), "{row}");
                assert_eq!(mark.right(), bounds.right() - px(12.), "{row}");
            }
        }],
    );
}

#[gpui_kit::test]
fn nested_menus_open_by_pointer_and_by_arrow_keys(cx: &mut TestAppContext) {
    steps(
        cx,
        "Menu",
        &[
            &|w, cx| {
                w.click("insert-button", cx);
                w.hover(item(1), cx);
                w.render_frame(cx);
                let parent = w.find(("menu", 0usize)).bounds();
                let child = w.find(("menu", 1usize)).bounds();
                assert!(
                    child.left() >= parent.right() - px(4.),
                    "{parent:?} {child:?}"
                );
                // Stepping back into the parent closes the child.
                w.within(("menu", 0usize)).hover(item(0), cx);
                w.render_frame(cx);
                assert!(w.try_find(("menu", 1usize)).is_none());
                w.hover(item(1), cx);
                w.render_frame(cx);
                w.within(("menu", 1usize)).click(item(0), cx);
            },
            &|w, cx| {
                assert!(w.try_find(("menu", 0usize)).is_none());
                w.click("insert-button", cx);
                w.press("home", cx);
                for key in ["down", "right", "end", "right"] {
                    w.press(key, cx);
                    w.render_frame(cx);
                }
                assert!(w.try_find(("menu", 2usize)).is_some());
                w.press("left", cx);
                w.render_frame(cx);
                assert!(w.try_find(("menu", 2usize)).is_none());
                assert!(w.try_find(("menu", 1usize)).is_some());
                // A press outside every panel closes the whole chain.
                w.click("demo-reset", cx);
            },
            &|w, _| assert!(w.try_find(("menu", 0usize)).is_none()),
        ],
    );
}

#[gpui_kit::test]
fn dialog_confirms_by_enter_and_restores_focus(cx: &mut TestAppContext) {
    steps(
        cx,
        "Dialog",
        &[
            &|w, cx| {
                w.click("demo-reset", cx);
                w.click("docs-search", cx);
                focus(w, cx, "demo-dialog-open");
                w.press("enter", cx);
            },
            &|w, cx| {
                assert_eq!(w.find("demo-name").focused(), Some(true));
                w.input("平江路漫步", cx);
                w.press("enter", cx);
            },
            &|w, _| {
                assert!(w.try_find("dialog-panel").is_none());
                assert_eq!(w.find("demo-dialog-open").focused(), Some(true));
            },
            &|w, cx| w.click("demo-dialog-open", cx),
            &|w, cx| {
                assert_eq!(w.find("demo-name").value(), Some("平江路漫步"));
                w.press("backspace", cx);
                assert_eq!(w.find("demo-dialog-save").disabled(), Some(true));
                w.press("enter", cx);
                assert!(
                    w.try_find("dialog-panel").is_some(),
                    "an empty name is kept open"
                );
                w.press("escape", cx);
            },
            &|w, _| assert!(w.try_find("dialog-panel").is_none()),
        ],
    );
}

#[gpui_kit::test]
fn dialog_enter_activates_the_focused_button_only(cx: &mut TestAppContext) {
    steps(
        cx,
        "Dialog",
        &[
            &|w, cx| w.click("demo-dialog-open", cx),
            &|w, cx| {
                w.input("不应保存", cx);
                for _ in 0..4 {
                    if w.find("demo-dialog-cancel").focused() == Some(true) {
                        break;
                    }
                    w.press("tab", cx);
                }
                assert_eq!(w.find("demo-dialog-cancel").focused(), Some(true));
                w.press("enter", cx);
            },
            &|w, cx| {
                assert!(w.try_find("dialog-panel").is_none());
                w.click("demo-dialog-open", cx);
            },
            &|w, _| assert_eq!(w.find("demo-name").value(), Some("苏州游记")),
        ],
    );
}

#[gpui_kit::test]
fn dialog_fits_the_window_and_a_persistent_one_ignores_the_backdrop(cx: &mut TestAppContext) {
    steps(
        cx,
        "Dialog",
        &[
            &|w, cx| w.click("open-reading", cx),
            &|w, cx| {
                let view = w.fully_visible_bounds();
                let panel = w.find("dialog-panel").bounds();
                assert_eq!(view.intersect(&panel), panel);
                let done = w.find("read-done").bounds();
                assert_eq!(panel.intersect(&done), done);
                w.click_at("dialog-0", gpui_kit::point(px(8.), px(8.)), cx);
            },
            &|w, cx| {
                assert!(w.try_find("dialog-panel").is_none());
                w.click("open-remove", cx);
            },
            &|w, cx| {
                w.click_at("dialog-0", gpui_kit::point(px(8.), px(8.)), cx);
                assert!(w.try_find("dialog-panel").is_some());
                w.click("remove-confirm", cx);
            },
            &|w, _| {
                assert!(w.try_find("dialog-panel").is_none());
                assert_eq!(w.find("open-remove").disabled(), Some(true));
            },
        ],
    );
}

#[gpui_kit::test]
fn tooltip_waits_and_leaves_on_press(cx: &mut TestAppContext) {
    let (handle, _) = open_gallery(cx, 1060., 1000.);
    let on = |cx: &mut TestAppContext, check: &dyn Fn(&mut Window, &mut App)| {
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            check(w, cx);
        })
        .unwrap();
    };
    on(cx, &|w, cx| {
        w.click("docs", cx);
        open_page(w, "Tooltip", cx);
        w.hover("demo-tip", cx);
        assert!(w.try_find("tooltip").is_none());
    });
    cx.executor().advance_clock(Duration::from_millis(700));
    cx.run_until_parked();
    on(cx, &|w, cx| {
        let tip = w.find("tooltip");
        assert_eq!(tip.label(), Some("加粗"));
        assert!(tip.bounds().top() > w.find("demo-tip").bounds().center().y);
        w.click("demo-tip", cx);
        w.render_frame(cx);
        assert!(w.try_find("tooltip").is_none());
    });
}

/// A page with a popover and a dialog.
struct Layers {
    page: FocusHandle,
    popover: bool,
    dialog: bool,
}

impl Render for Layers {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = quirekit_ui::Controls::desktop(quirekit_ui::Colors::current(cx));
        div()
            .size_full()
            .child(div().id("page").size(px(20.)).track_focus(&self.page))
            // The popover is drawn later, and so gives the keyboard back later.
            .child(ui.dialog("layer", "对话框", self.dialog, |_, _| {}))
            .child(
                gpui_kit::base::Popover::new("popover")
                    .trigger_with(|_, _, _| div().size(px(20.)).into_any_element())
                    .open(self.popover)
                    .content(|_, _, _| div().size(px(20.))),
            )
    }
}

/// What a menu opens takes the keyboard from it, and gives it back to the page.
#[gpui_kit::test]
fn a_dialog_has_the_keyboard_after_the_menu_it_was_opened_from(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        quirekit_ui::apply_theme(cx);
    });
    let (view, cx) = cx.add_window_view(|window, cx| {
        let page = cx.focus_handle();
        page.focus(window, cx);
        Layers {
            page,
            popover: false,
            dialog: false,
        }
    });
    let mut show = |popover: bool, dialog: bool| {
        view.update(cx, |view, cx| {
            (view.popover, view.dialog) = (popover, dialog);
            cx.notify();
        });
        cx.run_until_parked();
        let page = view.read_with(cx, |view, _| view.page.clone());
        cx.update(|window, cx| (page.is_focused(window), window.focused(cx).is_some()))
    };
    assert_eq!(show(false, false), (true, true));
    assert_eq!(show(true, false), (false, true), "in the popover");
    // Both change in one frame.
    assert_eq!(show(false, true), (false, true), "in the dialog");
    assert_eq!(show(false, false), (true, true), "on the page again");
}

#[gpui_kit::test]
fn a_command_palette_runs_the_command_under_the_keyboard(cx: &mut TestAppContext) {
    for (typed, keys, done) in [
        ("pdf", &["enter"][..], true),
        ("", &["down", "down", "up", "enter"][..], true),
        ("没有这个命令", &["enter"][..], false),
    ] {
        let (handle, _) = open_gallery(cx, 1060., 1000.);
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            w.click("docs", cx);
            open_page(w, "CommandPalette", cx);
            focus(w, cx, "demo-command-open");
            w.press("enter", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.simulate_input(handle.into(), typed);
        cx.run_until_parked();
        for key in keys {
            cx.simulate_keystrokes(handle.into(), key);
            cx.run_until_parked();
        }
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            let open = w.try_find("dialog-panel").is_some();
            assert_eq!(open, !done, "{typed} {keys:?}");
            if !open {
                let said = gpui_kit::component::WindowExt::notifications(w, cx).len();
                assert_eq!(said, 1, "{typed} {keys:?}");
                assert_eq!(w.find("demo-command-open").focused(), Some(true));
            }
        })
        .unwrap();
    }
}

/// What holds the search box, or the text box, that has the keyboard.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Holder {
    Dialog,
    Drawer(quirekit_ui::Side),
    Popover,
}

/// A layer on a page, and who answered the Enter key.
struct Answers {
    holder: Holder,
    /// Whether the layer is inside a dialog that has a main action.
    nested: bool,
    /// Whether the layer, when it is a dialog, has a main action.
    confirms: bool,
    query: Entity<InputState>,
    lines: Entity<TextareaState>,
    log: Vec<&'static str>,
}

impl Render for Answers {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = quirekit_ui::Controls::desktop(quirekit_ui::Colors::current(cx));
        let view = cx.entity();
        let note = move |who: &'static str| {
            let view = view.clone();
            move |cx: &mut App| view.update(cx, |view, _| view.log.push(who))
        };
        let chosen = cx.entity();
        let choices = ["甲", "乙"].map(|name| quirekit_ui::Choice::new(name, name, name));
        let content = div()
            .child(ui.finder(
                "finder",
                "搜索",
                &self.query,
                choices,
                &[],
                move |&name, _, cx| {
                    chosen.update(cx, |view, _| view.log.push(name));
                },
            ))
            .child(ui.textarea("lines", "简介", &self.lines, 2));
        let dialog = |side: Option<quirekit_ui::Side>| {
            let confirm = note("confirm");
            ui.dialog("inner", "里层", true, |_, _| {})
                .when_some(side, |s, side| s.side(side))
                .when(self.confirms, |s| s.on_confirm(move |_, cx| confirm(cx)))
        };
        let layer = match self.holder {
            Holder::Dialog => dialog(None).child(content).into_any_element(),
            Holder::Drawer(side) => dialog(Some(side)).child(content).into_any_element(),
            Holder::Popover => ui
                .popover("inner", ui.button("trigger", "打开", ButtonKind::Neutral))
                .open(true)
                .child(content)
                .into_any_element(),
        };
        let (outer, page) = (note("outer"), note("page"));
        div()
            .size_full()
            .on_key_down(move |event, _, cx| {
                if event.keystroke.key == "enter" {
                    page(cx);
                }
            })
            .map(|s| match self.nested {
                false => s.child(layer),
                true => s.child(
                    ui.dialog("outer", "外层", true, |_, _| {})
                        .on_confirm(move |_, cx| outer(cx))
                        .child(layer),
                ),
            })
    }
}

const HOLDERS: [Holder; 6] = [
    Holder::Dialog,
    Holder::Drawer(quirekit_ui::Side::Start),
    Holder::Drawer(quirekit_ui::Side::End),
    Holder::Drawer(quirekit_ui::Side::Top),
    Holder::Drawer(quirekit_ui::Side::Bottom),
    Holder::Popover,
];

/// Presses Enter after `ready` has put the keyboard somewhere.
fn enter_in(
    cx: &mut TestAppContext,
    (holder, nested, confirms): (Holder, bool, bool),
    ready: impl FnOnce(&Answers, &mut Window, &mut App),
) -> (Vec<&'static str>, String) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        quirekit_ui::apply_theme(cx);
    });
    let (view, cx) = cx.add_window_view(|window, cx| Answers {
        holder,
        nested,
        confirms,
        query: cx.new(|cx| InputState::new(window, cx)),
        lines: cx.new(|cx| TextareaState::new(window, cx)),
        log: Vec::new(),
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        let answers = view.read(cx);
        let copy = Answers {
            query: answers.query.clone(),
            lines: answers.lines.clone(),
            log: Vec::new(),
            ..*answers
        };
        ready(&copy, window, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        (view.log.clone(), view.lines.read(cx).value().to_string())
    })
}

fn in_the_search(view: &Answers, window: &mut Window, cx: &mut App) {
    view.query.focus_handle(cx).focus(window, cx);
}

/// Only the innermost layer that has something to do answers.
#[gpui_kit::test]
fn enter_reaches_the_search_in_every_layer(cx: &mut TestAppContext) {
    for holder in HOLDERS {
        for nested in [false, true] {
            let (log, _) = enter_in(cx, (holder, nested, false), in_the_search);
            assert_eq!(log, ["甲"], "{holder:?}, nested: {nested}");
            let (log, _) = enter_in(cx, (holder, nested, false), |view, window, cx| {
                in_the_search(view, window, cx);
                window.render_frame(cx);
                window.press("down", cx);
            });
            assert_eq!(log, ["乙"], "{holder:?}, nested: {nested}");
        }
    }
}

#[gpui_kit::test]
fn enter_still_confirms_a_dialog_with_a_main_action(cx: &mut TestAppContext) {
    for holder in HOLDERS {
        if holder == Holder::Popover {
            continue;
        }
        let (log, _) = enter_in(cx, (holder, false, true), in_the_search);
        assert_eq!(log, ["confirm"], "{holder:?}");
    }
}

/// The dialog itself has the keyboard, or the search has nothing to choose.
#[gpui_kit::test]
fn enter_stays_in_a_dialog_where_nothing_answers(cx: &mut TestAppContext) {
    let at = (Holder::Dialog, false, false);
    let (log, _) = enter_in(cx, at, |_, _, _| {});
    assert!(log.is_empty(), "{log:?}");
    for nested in [false, true] {
        let (log, _) = enter_in(cx, (Holder::Dialog, nested, false), |view, window, cx| {
            let query = view.query.clone();
            query.update(cx, |query, cx| query.set_value("丙", window, cx));
            in_the_search(view, window, cx);
        });
        assert!(log.is_empty(), "nested: {nested}, {log:?}");
    }
}

#[gpui_kit::test]
fn enter_breaks_the_line_in_every_layer(cx: &mut TestAppContext) {
    for holder in HOLDERS {
        for confirms in [false, true] {
            let (log, text) = enter_in(cx, (holder, true, confirms), |view, window, cx| {
                view.lines.focus_handle(cx).focus(window, cx);
            });
            assert_eq!((log, text.as_str()), (vec![], "\n"), "{holder:?}");
        }
    }
}

/// The Enter key belongs to the input method until the characters are in.
#[gpui_kit::test]
fn enter_chooses_nothing_while_composing(cx: &mut TestAppContext) {
    use gpui_kit::EntityInputHandler as _;
    for holder in HOLDERS {
        let (log, _) = enter_in(cx, (holder, false, false), |view, window, cx| {
            in_the_search(view, window, cx);
            view.query.clone().update(cx, |query, cx| {
                query.replace_and_mark_text_in_range(None, "甲", Some(1..1), window, cx);
            });
        });
        assert!(!log.contains(&"甲"), "{holder:?}, {log:?}");
    }
}

/// A list of choices as a phone shows it.
struct Sheet {
    chosen: Vec<&'static str>,
}

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = quirekit_ui::Controls::touch(quirekit_ui::Colors::current(cx));
        let choices = ["甲", "乙"].map(|name| quirekit_ui::Choice::new(name, name, name));
        let submit = cx.listener(|view, chosen: &[&'static str], _, cx| {
            view.chosen = chosen.to_vec();
            cx.notify();
        });
        ui.choice_picker("sheet", "标签", choices, self.chosen.clone(), submit)
            .searchable()
    }
}

#[gpui_kit::test]
fn enter_chooses_from_the_search_of_a_sheet(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        quirekit_ui::apply_theme(cx);
    });
    let (view, cx) = cx.add_window_view(|_, _| Sheet { chosen: Vec::new() });
    cx.run_until_parked();
    let part = |name| gpui_kit::ElementId::from((gpui_kit::ElementId::from("sheet"), name));
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.click(part("trigger"), cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.click(part("query"), cx);
    });
    cx.simulate_input("乙");
    cx.run_until_parked();
    for key in ["down", "enter"] {
        cx.update(|window, cx| {
            window.render_frame(cx);
            window.press(key, cx);
        });
        cx.run_until_parked();
    }
    assert_eq!(view.read_with(cx, |view, _| view.chosen.clone()), ["乙"]);
}
