//! Adds the conversation and Markdown to the component guide.
mod pages;
pub mod talk;
#[cfg(test)]
mod tests;
mod words;

use gpui_kit::{Context, Entity, Subscription, Task, Window, prelude::*};
use quirekit_chat::{Composer, Draft, Message};
use quirekit_gallery::{Extension, Guide};
use quirekit_prose::Markdown;
use talk::Talk;

pub static EXTENSION: Extension = Extension {
    title: "QuireKit Chat",
    groups: &[
        ("对话", &[pages::chat::ENTRIES]),
        ("阅读", &[pages::prose::ENTRIES]),
    ],
    samples: |window, cx| Box::new(Samples::new(window, cx)),
    words: words::WORDS,
};

/// The Markdown sample in the current language.
pub fn reading() -> &'static str {
    in_language(
        include_str!("../../../crates/quirekit-prose/samples/reading.md"),
        include_str!("../../../crates/quirekit-prose/samples/reading.en.md"),
    )
}

fn answer() -> &'static str {
    in_language(
        include_str!("../../../crates/quirekit-prose/samples/answer.md"),
        include_str!("../../../crates/quirekit-prose/samples/answer.en.md"),
    )
}

fn in_language(chinese: &'static str, english: &'static str) -> &'static str {
    if quirekit_ui::locale().code == "en" {
        english
    } else {
        chinese
    }
}

/// What the examples of these pages keep.
struct Samples {
    /// A long text and an answer that arrives while it is read.
    reading: Entity<Markdown>,
    answer: Entity<Markdown>,
    arriving: Option<Task<()>>,
    talk: Entity<Talk>,
    /// One box per look.
    composers: [Entity<Composer>; 3],
    /// Messages with steps and requests in every state.
    messages: Vec<Message>,
    /// A draft with files in every state.
    draft: Entity<Composer>,
    /// Finds documents and commands to mention.
    mention: Entity<Composer>,
    /// A draft that can be kept and brought back.
    kept: Entity<Composer>,
    saved: Option<Draft>,
    /// In a panel beside other parts.
    panel: Entity<Composer>,
    rated: Option<bool>,
    version: usize,
    busy: bool,
    _events: Vec<Subscription>,
}

impl Samples {
    fn new(window: &mut Window, cx: &mut Context<Guide>) -> Self {
        let draft = cx.new(|cx| pages::chat::draft(window, cx));
        let composers = [2, 2, 1].map(|rows| {
            cx.new(|cx| {
                let mut composer = Composer::new(window, cx);
                composer.set_rows(rows, 8, cx);
                composer
            })
        });
        let mention = cx.new(|cx| Composer::new(window, cx).complete("@/", talk::find));
        let kept = cx.new(|cx| {
            let mut composer = Composer::new(window, cx).complete("@/", talk::find);
            composer.set_draft(pages::samples::draft(), window, cx);
            composer
        });
        let panel = cx.new(|cx| {
            let mut composer = Composer::new(window, cx);
            composer.set_rows(1, 4, cx);
            composer
        });
        let events = composers.iter().chain([&draft, &mention, &kept, &panel]);
        let events = events.map(|it| cx.subscribe_in(it, window, pages::chat::on_draft));
        Self {
            _events: events.collect(),
            reading: text(reading(), cx),
            answer: text(answer(), cx),
            arriving: None,
            talk: cx.new(|cx| Talk::new(talk::sample(), window, cx)),
            composers,
            messages: pages::samples::all(),
            draft,
            mention,
            kept,
            saved: None,
            panel,
            rated: None,
            version: 1,
            busy: false,
        }
    }
}

fn text(source: &str, cx: &mut Context<Guide>) -> Entity<Markdown> {
    cx.new(|cx| {
        let mut markdown = Markdown::new(cx);
        markdown.update(source, cx);
        markdown
    })
}
