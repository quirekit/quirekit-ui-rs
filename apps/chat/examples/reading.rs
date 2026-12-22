//! Shows a Markdown file, all at once or as if it were an answer arriving.
//!
//! ```text
//! cargo run --release -p quirekit-chat-gallery --example reading -- FILE [--dark] [--stream]
//! ```
//! Without a file it shows the sample of the component guide.
use std::time::Duration;

use gpui_kit::{
    App, Context, Entity, ScrollHandle, Window, WindowOptions,
    component::{ActiveTheme, ThemeMode},
    div,
    prelude::*,
};
use quirekit_prose::{Markdown, ProseControls};
use quirekit_ui::{Colors, Controls};

struct Reading {
    markdown: Entity<Markdown>,
    scroll: ScrollHandle,
}

impl Render for Reading {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::current(cx);
        let page = if cx.theme().is_dark() {
            0x121824
        } else {
            0xffffff
        };
        let ui = Controls::desktop(colors);
        div()
            .id("page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .bg(gpui_kit::rgb(page))
            .p(gpui_kit::px(24.))
            .child(ui.markdown(&self.markdown).track_scroll(&self.scroll))
    }
}

/// Lets `text` arrive six characters every 16 ms.
fn stream(text: String, markdown: &Entity<Markdown>, cx: &mut App) {
    markdown.update(cx, |markdown, cx| markdown.set_streaming(true, cx));
    let markdown = markdown.downgrade();
    cx.spawn(async move |cx| {
        let characters: Vec<char> = text.chars().collect();
        for chunk in characters.chunks(6) {
            let chunk: String = chunk.iter().collect();
            let more = markdown.update(cx, |markdown, cx| markdown.append(&chunk, cx));
            if more.is_err() {
                return;
            }
            let pause = Duration::from_millis(16);
            cx.background_executor().timer(pause).await;
        }
        let _ = markdown.update(cx, |markdown, cx| markdown.set_streaming(false, cx));
    })
    .detach();
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let has = |flag: &str| arguments.iter().any(|argument| argument == flag);
    let (dark, arrives) = (has("--dark"), has("--stream"));
    let file = arguments
        .iter()
        .find(|argument| !argument.starts_with("--"));
    let text = match file {
        Some(file) => std::fs::read_to_string(file).expect("a readable file"),
        None => quirekit_chat_gallery::reading().to_owned(),
    };
    let application = gpui_kit::application().with_assets(quirekit_ui::Assets);
    application.run(move |cx| {
        gpui_kit::init(cx);
        if dark {
            gpui_kit::component::Theme::change(ThemeMode::Dark, None, cx);
        }
        quirekit_ui::apply_theme(cx);
        gpui_kit::open_window(WindowOptions::default(), cx, move |window, cx| {
            window.set_window_title("阅读 Markdown");
            let markdown = cx.new(Markdown::new);
            match arrives {
                true => stream(text, &markdown, cx),
                false => markdown.update(cx, |markdown, cx| markdown.update(&text, cx)),
            }
            let scroll = ScrollHandle::new();
            cx.new(|_| Reading { markdown, scroll })
        })
        .detach_and_log_err(cx);
    });
}
