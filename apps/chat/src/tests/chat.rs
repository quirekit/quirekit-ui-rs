use std::{cell::RefCell, rc::Rc, time::Duration};

use super::*;
use crate::talk::{Talk, many, sample};
use gpui_kit::{
    AnyWindowHandle, ClipboardItem, EntityInputHandler, Image, ImageFormat, ScrollDelta, point,
};
use quirekit_chat::{ChatEvent, ComposerEvent, Content, Incoming, Message, Request};
use quirekit_ui::AttachmentState;

struct Open {
    window: AnyWindowHandle,
    talk: Entity<Talk>,
}

fn open(cx: &mut TestAppContext, messages: Vec<Message>) -> Open {
    cx.update(gpui_kit::init);
    cx.update(quirekit_ui::apply_theme);
    let mut talk = None;
    let handle = cx.open_window(size(px(800.), px(700.)), |window, cx| {
        let view = cx.new(|cx| Talk::new(messages, window, cx));
        talk = Some(view.clone());
        Root::new(view, window, cx)
    });
    let open = Open {
        window: handle.into(),
        talk: talk.unwrap(),
    };
    open.settle(cx);
    open
}

impl Open {
    fn run<R>(&self, cx: &mut TestAppContext, act: impl FnOnce(&mut Window, &mut App) -> R) -> R {
        let result = cx.update_window(self.window, |_, window, cx| {
            window.render_frame(cx);
            act(window, cx)
        });
        cx.run_until_parked();
        result.unwrap()
    }

    /// Draws until what waits for the layout has been done.
    fn settle(&self, cx: &mut TestAppContext) {
        for _ in 0..4 {
            self.run(cx, |_, _| {});
        }
    }

    fn wheel(&self, cx: &mut TestAppContext, by: f32) {
        self.run(cx, |window, cx| {
            let delta = ScrollDelta::Pixels(point(px(0.), px(by)));
            window.scroll("messages", delta, cx);
        });
        self.settle(cx);
    }

    fn top(&self, cx: &mut TestAppContext, id: &str) -> f32 {
        cx.update(|cx| {
            let list = self.talk.read(cx).list.read(cx);
            f32::from(list.bounds(id).expect("a message laid out").top())
        })
    }

    fn bottom(&self, cx: &mut TestAppContext, id: &str) -> f32 {
        cx.update(|cx| {
            let list = self.talk.read(cx).list.read(cx);
            f32::from(list.bounds(id).expect("a message laid out").bottom())
        })
    }

    fn type_text(&self, cx: &mut TestAppContext, text: &str) {
        self.run(cx, |window, cx| {
            let composer = self.talk.read(cx).composer.clone();
            composer.update(cx, |composer, cx| composer.focus(window, cx));
            window.render_frame(cx);
            window.input(text, cx);
        });
        self.settle(cx);
    }

    fn press(&self, cx: &mut TestAppContext, key: &str) {
        self.run(cx, |window, cx| window.press(key, cx));
        self.settle(cx);
    }

    fn written(&self, cx: &mut TestAppContext) -> String {
        cx.update(|cx| {
            let draft = self.talk.read(cx).composer.read(cx).draft(cx);
            draft.text.to_string()
        })
    }

    /// Everything the composer reports from now on.
    fn heard(&self, cx: &mut TestAppContext) -> Rc<RefCell<Vec<ComposerEvent>>> {
        let heard = Rc::new(RefCell::new(Vec::new()));
        let log = heard.clone();
        cx.update(|cx| {
            let composer = self.talk.read(cx).composer.clone();
            cx.subscribe(&composer, move |_, event, _| {
                log.borrow_mut().push(event.clone())
            })
            .detach();
        });
        heard
    }
}

#[gpui_kit::test]
fn the_end_stays_in_view_until_the_reader_scrolls_away(cx: &mut TestAppContext) {
    let it = open(cx, many(60));
    let end = it.bottom(cx, "n59");
    let grow = |it: &Open, cx: &mut TestAppContext| {
        it.run(cx, |_, cx| {
            let list = it.talk.read(cx).list.clone();
            list.update(cx, |list, cx| {
                assert!(list.append("n59", "text", "\n\n又来了一段。", cx));
            });
        });
        it.settle(cx);
    };
    grow(&it, cx);
    assert!((it.bottom(cx, "n59") - end).abs() < 1.);

    it.wheel(cx, 300.);
    assert!(!cx.update(|cx| it.talk.read(cx).list.read(cx).is_following()));
    let before = it.top(cx, "n59");
    grow(&it, cx);
    assert!((it.top(cx, "n59") - before).abs() < 1.);

    it.run(cx, |window, cx| window.click("latest", cx));
    it.settle(cx);
    assert!((it.bottom(cx, "n59") - end).abs() < 1.);
    grow(&it, cx);
    assert!((it.bottom(cx, "n59") - end).abs() < 1.);
}

#[gpui_kit::test]
fn earlier_messages_do_not_move_what_is_read(cx: &mut TestAppContext) {
    let it = open(cx, many(30));
    for from in ["n0", "n10"] {
        it.run(cx, |_, cx| {
            let list = it.talk.read(cx).list.clone();
            list.update(cx, |list, cx| list.scroll_to(from, cx));
        });
        it.settle(cx);
        if from == "n0" {
            it.wheel(cx, 4000.);
        }
        let before = it.top(cx, from);
        it.run(cx, |_, cx| {
            let mut older = many(12);
            for message in &mut older {
                message.id = format!("{from}-older-{}", message.id).into();
            }
            let list = it.talk.read(cx).list.clone();
            list.update(cx, |list, cx| list.prepend(older, cx));
        });
        it.settle(cx);
        let after = it.top(cx, from);
        assert!(
            (after - before).abs() < 1.,
            "{from}: {before} became {after}"
        );
    }
}

#[gpui_kit::test]
fn messages_far_away_let_go_of_their_layout(cx: &mut TestAppContext) {
    let it = open(cx, many(1000));
    let kept = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let list = it.talk.read(cx).list.read(cx);
            list.kept(cx)
        })
    };
    for at in (0..1000).step_by(50) {
        it.run(cx, |_, cx| {
            let list = it.talk.read(cx).list.clone();
            list.update(cx, |list, cx| list.scroll_to(&format!("n{at}"), cx));
        });
        it.settle(cx);
        assert!(kept(cx) <= 40, "{} messages at {at}", kept(cx));
    }
}

#[gpui_kit::test]
fn the_return_key_sends_only_what_has_been_composed(cx: &mut TestAppContext) {
    let it = open(cx, sample());
    let heard = it.heard(cx);
    let sent = |heard: &Rc<RefCell<Vec<ComposerEvent>>>| {
        let heard = heard.borrow();
        let sent = heard.iter().filter_map(|event| match event {
            ComposerEvent::Submit(draft) => Some(draft.text.to_string()),
            _ => None,
        });
        sent.collect::<Vec<_>>()
    };
    it.type_text(cx, "苏州");
    it.run(cx, |window, cx| {
        let input = it.talk.read(cx).composer.read(cx).input().clone();
        input.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(None, "he", Some(2..2), window, cx);
        });
    });
    it.press(cx, "enter");
    assert_eq!(sent(&heard), Vec::<String>::new());
    it.run(cx, |window, cx| {
        let input = it.talk.read(cx).composer.read(cx).input().clone();
        input.update(cx, |input, cx| {
            input.replace_text_in_range(None, "河", window, cx);
        });
    });
    it.press(cx, "shift-enter");
    it.type_text(cx, "边");
    assert_eq!(it.written(cx), "苏州河\n边");
    it.press(cx, "enter");
    assert_eq!(sent(&heard), ["苏州河\n边"]);
    assert_eq!(it.written(cx), "");

    // An answer is arriving now.
    it.type_text(cx, "下一句");
    it.press(cx, "enter");
    assert_eq!(it.written(cx), "下一句\n");
    it.press(cx, "escape");
    assert!(matches!(heard.borrow().last(), Some(ComposerEvent::Stop)));
    it.press(cx, "enter");
    assert_eq!(sent(&heard).len(), 2);
}

#[gpui_kit::test]
fn a_candidate_becomes_a_mention(cx: &mut TestAppContext) {
    let it = open(cx, sample());
    let heard = it.heard(cx);
    it.type_text(cx, "看看 @");
    // Past the second to the fourth, as the third cannot be chosen.
    it.press(cx, "down");
    it.press(cx, "down");
    it.press(cx, "enter");
    let draft = cx.update(|cx| it.talk.read(cx).composer.read(cx).draft(cx));
    assert_eq!(draft.text.as_ref(), "看看 @治理方案 ");
    assert_eq!(draft.mentions.len(), 1);
    assert_eq!(draft.mentions[0].id.as_ref(), "doc:4");
    assert_eq!(&draft.text[draft.mentions[0].range.clone()], "@治理方案");

    it.type_text(cx, "/");
    it.press(cx, "escape");
    it.press(cx, "enter");
    let heard = heard.borrow();
    let sent = heard.iter().find_map(|event| match event {
        ComposerEvent::Submit(draft) => Some(draft),
        _ => None,
    });
    let sent = sent.expect("closing the list leaves the key to the message");
    assert_eq!(sent.text.as_ref(), "看看 @治理方案 /");
    assert_eq!(sent.mentions.len(), 1);
}

#[gpui_kit::test]
fn pasted_pictures_and_files_are_handed_over(cx: &mut TestAppContext) {
    let it = open(cx, sample());
    let heard = it.heard(cx);
    it.type_text(cx, "看图");
    let image = Image::from_bytes(ImageFormat::Png, vec![1, 2, 3]);
    cx.update(|cx| cx.write_to_clipboard(ClipboardItem::new_image(&image)));
    it.press(cx, "secondary-v");
    let files = heard.borrow().iter().any(
        |event| matches!(event, ComposerEvent::Files(it) if matches!(it[..], [Incoming::Image(_)])),
    );
    assert!(files);
    let count = cx.update(|cx| it.talk.read(cx).composer.read(cx).attachments().len());
    assert_eq!(count, 1);
    assert_eq!(it.written(cx), "看图");
}

#[gpui_kit::test]
fn a_file_is_sent_and_one_too_large_says_so(cx: &mut TestAppContext) {
    let it = open(cx, sample());
    let folder = std::env::temp_dir().join("quirekit-chat-files");
    std::fs::create_dir_all(&folder).unwrap();
    let (small, large) = (folder.join("记录.txt"), folder.join("录像.mov"));
    std::fs::write(&small, "三处需要更正").unwrap();
    std::fs::File::create(&large)
        .and_then(|file| file.set_len(21 * 1024 * 1024))
        .unwrap();
    let states = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let composer = it.talk.read(cx).composer.read(cx);
            let all = composer.attachments().iter();
            all.map(|it| (it.state, it.status.is_some()))
                .collect::<Vec<_>>()
        })
    };
    it.run(cx, |window, cx| window.click("attach", cx));
    cx.simulate_path_prompt_response(|_| Some(vec![small, large]));
    cx.run_until_parked();
    let failed = (AttachmentState::Failed, true);
    assert_eq!(states(cx), [(AttachmentState::Uploading, false), failed]);
    cx.executor().advance_clock(Duration::from_secs(3));
    cx.run_until_parked();
    assert_eq!(states(cx), [(AttachmentState::Ready, false), failed]);
    it.run(cx, |window, cx| {
        window.within("attachment-file2").click("remove", cx);
    });
    assert_eq!(states(cx).len(), 1);
    std::fs::remove_dir_all(folder).unwrap();
}

#[gpui_kit::test]
fn the_box_grows_with_the_text_to_a_limit(cx: &mut TestAppContext) {
    let it = open(cx, sample());
    let height = |cx: &mut TestAppContext| {
        it.run(cx, |window, _| {
            f32::from(window.find("composer").bounds().size.height)
        })
    };
    let empty = height(cx);
    it.type_text(cx, "一\n二\n三\n四");
    let four = height(cx);
    assert!((four - empty - 44.).abs() < 2., "{empty} became {four}");
    it.type_text(cx, &"\n行".repeat(20));
    let most = height(cx);
    assert!((most - empty - 132.).abs() < 2., "{empty} became {most}");
}

#[gpui_kit::test]
fn an_answer_waits_for_a_decision_and_ends(cx: &mut TestAppContext) {
    let it = open(cx, Vec::new());
    let heard = Rc::new(RefCell::new(Vec::new()));
    let log = heard.clone();
    cx.update(|cx| {
        let list = it.talk.read(cx).list.clone();
        cx.subscribe(&list, move |_, event: &ChatEvent, _| {
            log.borrow_mut().push(event.clone());
        })
        .detach();
    });
    it.type_text(cx, "检查格式");
    it.press(cx, "enter");
    let pass = |cx: &mut TestAppContext, seconds: u64| {
        for _ in 0..seconds * 10 {
            cx.executor().advance_clock(Duration::from_millis(100));
            cx.run_until_parked();
        }
        it.settle(cx);
    };
    pass(cx, 8);
    let request = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let list = it.talk.read(cx).list.read(cx);
            let parts = list.messages().last().unwrap().parts.iter();
            let mut found = parts.filter_map(|part| match &part.content {
                Content::Confirmation(it) => Some(it.request.clone()),
                _ => None,
            });
            found.next()
        })
    };
    assert!(matches!(request(cx), Some(Request::Open)));
    it.run(cx, |window, cx| window.click("allow", cx));
    it.settle(cx);
    assert!(matches!(request(cx), Some(Request::Allowed)));
    let decided = heard.borrow().iter().any(
        |event| matches!(event, ChatEvent::Decide { allow: true, place } if place.part.as_ref() == "allow"),
    );
    assert!(decided);
    pass(cx, 20);
    let text = cx.update(|cx| {
        let list = it.talk.read(cx).list.read(cx);
        list.messages().last().unwrap().text()
    });
    assert!(text.trim_end().ends_with("```"), "{text}");
}
