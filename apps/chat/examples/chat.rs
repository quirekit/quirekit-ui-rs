//! Shows a conversation with an answer that is played back.
//!
//! ```text
//! cargo run -p quirekit-chat-gallery --example chat -- [--dark] [--states] [--many COUNT] [--answer] [--close SECONDS]
//! ```
use std::time::Duration;

use gpui_kit::{
    Context, Entity, WeakEntity, Window, WindowOptions,
    component::{ActiveTheme, ThemeMode},
    div,
    prelude::*,
};
use quirekit_chat_gallery::talk::{self, Talk};

/// Empty once the conversation has been closed.
struct Page(Option<Entity<Talk>>);

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = match cx.theme().is_dark() {
            true => 0x121824,
            false => 0xffffff,
        };
        div()
            .size_full()
            .bg(gpui_kit::rgb(page))
            .children(self.0.clone())
    }
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let has = |flag: &str| arguments.iter().any(|argument| argument == flag);
    let (dark, answer, states) = (has("--dark"), has("--answer"), has("--states"));
    let number = |flag: &str| {
        let at = arguments.iter().position(|argument| argument == flag)?;
        Some(arguments[at + 1].parse::<u32>().expect("a number"))
    };
    let many = number("--many").map(|count| count as usize);
    let close = number("--close").map(|seconds| Duration::from_secs(seconds.into()));
    let application = gpui_kit::application().with_assets(quirekit_ui::Assets);
    application.run(move |cx| {
        gpui_kit::init(cx);
        if dark {
            gpui_kit::component::Theme::change(ThemeMode::Dark, None, cx);
        }
        quirekit_ui::apply_theme(cx);
        gpui_kit::open_window(WindowOptions::default(), cx, move |window, cx| {
            window.set_window_title("对话");
            let messages = match many {
                Some(count) => talk::many(count),
                None if states => talk::states(),
                None => talk::sample(),
            };
            let view = cx.new(|cx| {
                let mut talk = Talk::new(messages, window, cx);
                if answer {
                    talk.answer(cx);
                }
                talk
            });
            cx.new(|cx| {
                if let Some(wait) = close {
                    cx.spawn(async move |page: WeakEntity<Page>, cx| {
                        cx.background_executor().timer(wait).await;
                        let _ = page.update(cx, |page, cx| {
                            page.0 = None;
                            cx.notify();
                        });
                    })
                    .detach();
                }
                Page(Some(view))
            })
        })
        .detach_and_log_err(cx);
    });
}
