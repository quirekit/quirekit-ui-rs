//! Forms, files, sheets and discussions.
use super::editor::{move_to, press_at, release_at};
use super::kit::visit;
use super::*;
use gpui_kit::point;

const TRIGGER: &str = "trigger";

fn inside(id: &'static str, part: &'static str) -> gpui_kit::ElementId {
    (gpui_kit::ElementId::from(id), part).into()
}

fn says(w: &mut Window, id: &'static str) -> String {
    w.find(id).label().unwrap_or_default().to_owned()
}

/// Let timers end, then look again.
fn later(
    cx: &mut TestAppContext,
    handle: gpui_kit::WindowHandle<Root>,
    check: impl FnOnce(&mut Window, &mut App),
) {
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(2));
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        check(w, cx);
    })
    .unwrap();
}

#[gpui_kit::test]
fn a_form_is_checked_then_saved_once(cx: &mut TestAppContext) {
    let handle = visit(
        cx,
        "Form",
        &[
            &|w, cx| w.click("form-title", cx),
            &|w, cx| {
                w.press("secondary-a", cx);
                w.input("短题", cx);
            },
            &|w, cx| w.press("enter", cx),
            &|w, cx| {
                assert_eq!(says(w, "form-saved"), "尚未保存", "too short to save");
                // The field with the error has the keyboard.
                w.press("secondary-a", cx);
                w.input("年度设计回顾", cx);
            },
            &|w, cx| {
                w.press("enter", cx);
                w.press("enter", cx);
            },
        ],
    );
    later(cx, handle, |w, _| {
        assert_eq!(says(w, "form-saved"), "最近保存：年度设计回顾");
    });
}

#[gpui_kit::test]
fn a_rule_may_take_time(cx: &mut TestAppContext) {
    let wrong = "这个名称已经被使用";
    let handle = visit(
        cx,
        "Form",
        &[&|w, cx| w.click("unique-submit", cx), &|w, _| {
            assert_eq!(says(w, "field-busy"), "正在更新…")
        }],
    );
    later(cx, handle, |w, cx| {
        assert!(w.try_find("field-busy").is_none());
        assert_eq!(says(w, wrong), wrong);
        // The field has the keyboard, and what it said stays while it is checked.
        w.press("secondary-a", cx);
        w.input("年度设计", cx);
        w.render_frame(cx);
        assert!(w.try_find(wrong).is_some());
    });
    later(cx, handle, |w, cx| {
        assert!(w.try_find(wrong).is_none());
        w.click("unique-off", cx);
        w.render_frame(cx);
        w.click("unique-submit", cx);
    });
    later(cx, handle, |w, _| {
        assert!(w.try_find("校验失败，请重试").is_some());
        assert!(w.try_find("无法连接服务器，请稍后重试").is_some());
    });
}

#[gpui_kit::test]
fn a_failed_save_keeps_what_was_typed(cx: &mut TestAppContext) {
    let handle = visit(
        cx,
        "Form",
        &[&|w, cx| w.click(("form-outcome", 2usize), cx), &|w, cx| {
            w.click("form-submit", cx)
        }],
    );
    later(cx, handle, |w, cx| {
        assert_eq!(says(w, "form-saved"), "尚未保存");
        // The title has the keyboard again, for the host refused it.
        w.press("secondary-a", cx);
        w.input("另一个标题", cx);
        w.click(("form-outcome", 0usize), cx);
        w.click("form-submit", cx);
    });
    later(cx, handle, |w, _| {
        assert_eq!(says(w, "form-saved"), "最近保存：另一个标题");
    });
}

#[gpui_kit::test]
fn files_offer_what_their_state_allows(cx: &mut TestAppContext) {
    visit(
        cx,
        "Attachments",
        &[
            &|w, cx| {
                let mut failed = w.within("attachment-failed");
                assert!(failed.try_find("remove").is_some());
                failed.click("retry", cx);
            },
            &|w, cx| {
                assert_eq!(says(w, "files-said"), "Retry：failed");
                assert!(w.within("attachment-failed").try_find("retry").is_none());
                w.within("attachment-upload").click("remove", cx);
            },
            &|w, cx| {
                assert!(w.try_find("attachment-upload").is_none());
                w.within("attachment-report").click("open", cx);
            },
            &|w, _| assert_eq!(says(w, "files-said"), "Open：report"),
        ],
    );
}

#[gpui_kit::test]
fn a_picture_is_removed_from_its_preview(cx: &mut TestAppContext) {
    let window = visit(
        cx,
        "Attachments",
        &[&|w, cx| w.within("attachment-photo").click("preview", cx)],
    );
    later(cx, window, |w, cx| {
        assert!(w.try_find("stage").is_some());
        w.within((gpui_kit::ElementId::from("demo-files"), "preview"))
            .click("remove", cx);
    });
    later(cx, window, |w, _| {
        assert_eq!(says(w, "files-said"), "Remove：photo");
        assert!(w.try_find("stage").is_none());
    });
}

#[gpui_kit::test]
fn a_named_area_scrolls_by_key(cx: &mut TestAppContext) {
    let top = |w: &mut Window| w.find(("fact", 0usize)).bounds().top();
    let start = std::cell::Cell::new(px(0.));
    visit(
        cx,
        "ScrollArea",
        &[
            &|w, cx| {
                start.set(top(w));
                w.click("scroll-bottom", cx);
            },
            &|w, cx| {
                assert!(top(w) < start.get() - px(100.), "at the end");
                w.click("demo-scroll", cx);
                w.press("home", cx);
            },
            &|w, cx| {
                assert_eq!(top(w), start.get());
                w.press("down", cx);
            },
            &|w, _| assert!(top(w) < start.get()),
        ],
    );
}

#[gpui_kit::test]
fn a_sheet_runs_one_action_and_closes(cx: &mut TestAppContext) {
    let handle = visit(
        cx,
        "ActionSheet",
        &[&|w, cx| w.click("demo-sheet-open", cx)],
    );
    // It slides in first.
    later(cx, handle, |w, cx| w.click("sheet-move", cx));
    later(cx, handle, |w, cx| {
        assert_eq!(says(w, "sheet-done"), "尚未选择", "it is disabled");
        w.click("sheet-trash", cx);
    });
    later(cx, handle, |w, cx| {
        assert_eq!(says(w, "sheet-done"), "移到回收站");
        assert!(w.try_find("sheet-trash").is_none());
        w.click("demo-sheet-open", cx);
    });
    later(cx, handle, |w, cx| {
        assert!(w.try_find("sheet-trash").is_some());
        w.press("escape", cx);
    });
    later(cx, handle, |w, _| {
        assert!(w.try_find("sheet-trash").is_none());
    });
}

#[gpui_kit::test]
fn a_sheet_is_pulled_down_by_its_grip(cx: &mut TestAppContext) {
    let handle = visit(
        cx,
        "ActionSheet",
        &[&|w, cx| w.click("demo-sheet-open", cx)],
    );
    /// Pull slowly, so that the distance decides.
    fn pull(cx: &mut TestAppContext, handle: gpui_kit::WindowHandle<Root>, far: f32) {
        later(cx, handle, |w, cx| {
            let grip = w.find("sheet-grip").bounds().center();
            press_at(w, grip, cx);
            let from = w.find("sheet-trash").bounds().top();
            move_to(w, grip + point(px(0.), px(far)), cx);
            w.render_frame(cx);
            assert_eq!(w.find("sheet-trash").bounds().top() - from, px(far));
        });
        later(cx, handle, |w, cx| {
            let grip = w.find("sheet-grip").bounds().center();
            release_at(w, grip, cx);
        });
    }
    pull(cx, handle, 40.);
    later(cx, handle, |w, _| {
        assert!(w.try_find("sheet-trash").is_some(), "not far enough");
    });
    pull(cx, handle, 300.);
    later(cx, handle, |w, _| {
        assert!(w.try_find("sheet-trash").is_none());
        assert_eq!(says(w, "sheet-done"), "尚未选择");
    });
}

#[gpui_kit::test]
fn one_choice_counts_at_once_and_many_when_confirmed(cx: &mut TestAppContext) {
    let name = |w: &mut Window, id| {
        let trigger = w.find(inside(id, TRIGGER));
        trigger.label().unwrap_or_default().to_owned()
    };
    visit(
        cx,
        "ChoicePicker",
        &[
            &|w, cx| w.click(inside("demo-density", TRIGGER), cx),
            &|w, cx| w.click(("density", 2usize), cx),
            &|w, cx| {
                assert!(name(w, "demo-density").contains("宽松"));
                w.click(inside("demo-labels", TRIGGER), cx);
            },
            &|w, cx| w.click(("label", 1usize), cx),
            &|w, cx| {
                assert!(!name(w, "demo-labels").contains("研究"), "not confirmed");
                w.click("task-confirm", cx);
            },
            &|_, _| {},
            &|w, cx| {
                let name = name(w, "demo-labels");
                assert!(name.contains("设计") && name.contains("研究"), "{name}");
                w.click("demo-labels-fails", cx);
            },
            &|w, cx| w.click(inside("demo-labels", TRIGGER), cx),
            &|w, cx| w.click(("label", 3usize), cx),
            &|w, cx| w.click("task-confirm", cx),
            &|w, cx| {
                let status = w.find("task-status");
                assert_eq!(status.label(), Some("没有编辑权限，标签未改变"));
                w.press("escape", cx);
            },
            &|w, _| assert!(!name(w, "demo-labels").contains("市场")),
        ],
    );
}

#[gpui_kit::test]
fn a_discussion_is_answered_and_names_people(cx: &mut TestAppContext) {
    visit(
        cx,
        "Comment",
        &[
            &|w, cx| w.within("comment-demo").click("comment-reply", cx),
            &|w, cx| w.input("请 @周", cx),
            &|w, _| {
                assert_eq!(w.find(("mention", 0usize)).label(), Some("周宁"));
                assert!(w.try_find(("mention", 1usize)).is_none());
            },
            &|w, cx| w.press("enter", cx),
            &|w, cx| {
                assert!(w.try_find("mentions").is_none(), "a name was put in");
                w.press("secondary-enter", cx);
            },
            &|w, cx| {
                let mut thread = w.within("comment-demo");
                assert!(thread.try_find("comment-more-m3").is_some(), "the answer");
                thread.click("comment-more-m3", cx);
            },
            &|w, cx| w.click(("item", 1usize), cx),
            &|w, cx| {
                let mut thread = w.within("comment-demo");
                assert!(thread.try_find("comment-more-m3").is_none(), "removed");
                thread.click("comment-resolve-demo", cx);
            },
            &|w, _| {
                let thread = w.within("comment-demo");
                assert!(thread.try_find("comment-reply").is_none(), "resolved");
            },
        ],
    );
}

#[gpui_kit::test]
fn a_person_named_stays_one_piece_while_edited(cx: &mut TestAppContext) {
    let handle = visit(
        cx,
        "Comment",
        &[
            &|w, cx| w.within("comment-demo").click("comment-more-m2", cx),
            &|w, cx| w.click(("item", 0usize), cx),
            &|w, cx| w.press("secondary-a", cx),
            &|w, cx| w.press("right", cx),
            // Back over "，以公告为准。" and " 核对", then the name as a whole.
            &|w, cx| (0..10).for_each(|_| w.press("backspace", cx)),
            &|w, cx| w.press("backspace", cx),
            &|w, cx| w.input("大家", cx),
            &|w, cx| w.press("secondary-enter", cx),
        ],
    );
    later(cx, handle, |w, _| {
        assert_eq!(says(w, "comment-said-m2"), "已与 大家");
    });
}

#[gpui_kit::test]
fn people_are_looked_up_while_a_name_is_typed(cx: &mut TestAppContext) {
    let start = |outcome: usize, cx: &mut TestAppContext| {
        let choose = move |w: &mut Window, cx: &mut App| w.click(("comment-lookup", outcome), cx);
        visit(
            cx,
            "Comment",
            &[
                &choose,
                &|w, cx| w.within("comment-find").click("comment-draft", cx),
                &|w, cx| w.input("@周", cx),
            ],
        )
    };
    let shown = |w: &mut Window| says(w, "mentions-status");

    let handle = start(0, cx);
    cx.update_window(handle.into(), |_, w, cx| {
        assert_eq!(shown(w), "正在查找…");
        // What was asked for before no longer counts.
        w.press("backspace", cx);
        w.input("陈", cx);
    })
    .unwrap();
    later(cx, handle, |w, cx| {
        assert_eq!(w.find(("mention", 0usize)).label(), Some("陈思"));
        assert!(w.try_find(("mention", 1usize)).is_none());
        w.press("enter", cx);
        w.render_frame(cx);
        assert!(w.try_find("mentions").is_none());
    });

    let handle = start(1, cx);
    later(cx, handle, |w, _| assert_eq!(shown(w), "没有匹配的成员"));

    let handle = start(2, cx);
    later(cx, handle, |w, cx| {
        assert!(shown(w).starts_with("成员查找失败"));
        w.click(("comment-lookup", 0usize), cx);
        w.render_frame(cx);
        w.within("comment-find").click("comment-draft", cx);
    });
    later(cx, handle, |w, _| {
        assert_eq!(
            w.find(("mention", 0usize)).label(),
            Some("周宁"),
            "asked again"
        );
    });
}

#[gpui_kit::test]
fn escape_closes_the_names_before_the_answer(cx: &mut TestAppContext) {
    visit(
        cx,
        "Comment",
        &[
            &|w, cx| w.within("comment-demo").click("comment-reply", cx),
            &|w, cx| w.input("@", cx),
            &|w, cx| {
                assert!(w.try_find("mentions").is_some());
                w.press("escape", cx);
            },
            &|w, cx| {
                assert!(w.try_find("mentions").is_none());
                let thread = w.within("comment-demo");
                assert!(thread.try_find("comment-submit").is_some(), "still written");
                w.press("escape", cx);
            },
            &|w, _| {
                let thread = w.within("comment-demo");
                assert!(thread.try_find("comment-submit").is_none());
            },
        ],
    );
}

#[gpui_kit::test]
fn cards_in_the_margin_do_not_cover_each_other(cx: &mut TestAppContext) {
    visit(
        cx,
        "Comment",
        &[&|_, _| {}, &|w, _| {
            let place = |w: &mut Window, id: &'static str| w.find(id).bounds();
            let (first, second) = (place(w, "rail-a-place"), place(w, "rail-b-place"));
            assert!(first.size.height > px(0.));
            assert_eq!(second.top() - first.bottom(), px(12.));
        }],
    );
}
