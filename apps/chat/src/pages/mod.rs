pub mod chat;
mod parts;
pub mod prose;
pub mod samples;

use crate::Samples;
use gpui_kit::Context;
use quirekit_chat::{ChatControls, ChatEvent, MessageView};
use quirekit_gallery::Guide;
use quirekit_ui::Controls;

/// A message of the samples that shows what the reader did to it.
fn shown(g: &Guide, ui: Controls, cx: &Context<Guide>, at: usize) -> MessageView {
    let on = cx.listener(move |g, event: &ChatEvent, _, cx| {
        samples::respond(&mut g.extra_mut::<Samples>().messages[at], event);
        cx.notify();
    });
    ui.message(g.extra::<Samples>().messages[at].clone())
        .on_event(move |event, window, cx| on(&event, window, cx))
}
