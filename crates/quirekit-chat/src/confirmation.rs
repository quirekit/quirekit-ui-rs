use super::{ChatEvent, Confirmation, Request, Scene, actions::mark, small};
use crate::ChatColors;
use gpui_kit::{AnyElement, App, FontWeight, Role, SharedString, Window, div, prelude::*, px};
use quirekit_ui::{ButtonKind, ControlSize, IconName, Tone};

pub(super) fn confirmation(
    scene: &Scene,
    it: &Confirmation,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (colors, review) = (scene.colors(), it.review);
    let tone = |tone| colors.tone(tone).text;
    let (label, ink): (SharedString, _) = match &it.request {
        Request::Open if review => ("等待审阅".into(), colors.third()),
        Request::Open => ("等待确认".into(), colors.third()),
        Request::Sending => ("正在提交".into(), colors.third()),
        Request::Allowed => (format!("已{}", it.allow).into(), tone(Tone::Success)),
        Request::Denied => (format!("已{}", it.deny).into(), colors.third()),
        Request::Expired if review => ("已失效".into(), colors.third()),
        Request::Expired => ("请求已过期".into(), colors.third()),
        Request::Failed(_) => ("提交失败".into(), colors.danger()),
    };
    let open = matches!(it.request, Request::Open | Request::Failed(_));
    let sending = it.request == Request::Sending;
    let button = |id: &'static str, label: &SharedString, kind, allow| {
        let (emit, place) = (scene.emit.clone(), scene.place.clone());
        scene
            .ui
            .sized(ControlSize::Sm)
            .button(id, label.clone(), kind)
            .disabled(!open)
            .on_click(move |_, window, cx| {
                let place = place.clone();
                emit(ChatEvent::Decide { place, allow }, window, cx);
            })
    };
    let buttons = (open || sending).then(|| {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.))
            .when(review, |s| s.justify_end())
            .child(button("allow", &it.allow, ButtonKind::Primary, true).loading(sending))
            .child(button("deny", &it.deny, ButtonKind::Ghost, false))
    });
    let heading = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .when(review, |s| s.child(mark(IconName::FileCheck)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(14.))
                .line_height(px(21.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(it.title.clone()),
        )
        .child(
            small(false)
                .flex()
                .flex_none()
                .items_center()
                .gap(px(6.))
                .text_color(ink)
                .when(review && it.request == Request::Open, |s| {
                    let dot = colors.tone(Tone::Warning).solid;
                    s.child(div().size(px(6.)).rounded_full().bg(dot))
                })
                .child(label),
        );
    let text = it.text.clone().map(|text| {
        small(true)
            .text_color(colors.second())
            .child(text)
            .into_any_element()
    });
    let evidence = it.evidence.as_ref().map(|draw| draw(window, cx));
    let error = match &it.request {
        Request::Failed(text) => Some(small(false).text_color(colors.danger()).child(
            match text.is_empty() {
                true => "提交失败，可重试".into(),
                false => text.clone(),
            },
        )),
        _ => None,
    };
    let card = div()
        .id(scene.id("request"))
        .role(Role::Group)
        .aria_label(it.title.clone())
        .w_full()
        .flex()
        .flex_col()
        .text_color(colors.text);
    if !review {
        return card
            .gap(px(12.))
            .px(px(16.))
            .py(px(14.))
            .rounded(px(6.))
            .bg(colors.bubble())
            .child(heading)
            .children(text)
            .children(evidence)
            .children(error)
            .children(buttons)
            .into_any_element();
    }
    let edge = colors.hairline();
    card.rounded(px(12.))
        .border_1()
        .border_color(edge)
        .bg(colors.choice.page)
        .overflow_hidden()
        .child(
            heading
                .px(px(16.))
                .py(px(12.))
                .border_b_1()
                .border_color(edge),
        )
        .child(
            div()
                .px(px(16.))
                .py(px(12.))
                .flex()
                .flex_col()
                .gap(px(12.))
                .children(text)
                .children(evidence)
                .children(error),
        )
        .children(buttons.map(|buttons| {
            buttons
                .px(px(16.))
                .py(px(12.))
                .border_t_1()
                .border_color(edge)
                .bg(colors.bubble())
        }))
        .into_any_element()
}
