use super::{Answer, Ask, AskKind, Asking, ChatEvent, Question, Scene, small};
use crate::ChatColors;
use gpui_kit::{
    AnyElement, App, Context, Entity, FontWeight, Role, SharedString, Window,
    component::input::{Textarea, TextareaState},
    div,
    prelude::*,
    px,
};
use quirekit_ui::{ButtonKind, ButtonLook, CheckboxState, Choice, ControlSize, Tone};
use std::collections::HashMap;

/// Stands for the choice of an answer in the reader's own words.
const CUSTOM: &str = "\u{0}custom";

/// What has been entered and not yet sent.
#[derive(Default)]
pub(super) struct Draft {
    chosen: HashMap<SharedString, Vec<SharedString>>,
    texts: HashMap<SharedString, Entity<TextareaState>>,
    /// Sending was tried, so what is missing is pointed out.
    tried: bool,
}

impl Draft {
    pub fn is_blank(&self, cx: &App) -> bool {
        let written = |state: &Entity<TextareaState>| !state.read(cx).value().trim().is_empty();
        self.chosen.values().all(Vec::is_empty) && !self.texts.values().any(written)
    }

    fn picked(&self, ask: &Ask) -> &[SharedString] {
        self.chosen.get(&ask.id).map_or(&[], Vec::as_slice)
    }

    fn is_custom(&self, ask: &Ask) -> bool {
        self.picked(ask).iter().any(|value| value == CUSTOM)
    }

    fn text(&self, ask: &Ask, cx: &App) -> String {
        let state = self.texts.get(&ask.id);
        state.map_or_else(String::new, |state| {
            state.read(cx).value().trim().to_owned()
        })
    }

    fn answer(&self, ask: &Ask, cx: &App) -> Answer {
        let chosen = self.picked(ask).iter().filter(|value| *value != CUSTOM);
        let text = self.text(ask, cx);
        let written = ask.kind == AskKind::Text || self.is_custom(ask);
        Answer {
            ask: ask.id.clone(),
            chosen: chosen.cloned().collect(),
            text: (written && !text.is_empty()).then(|| text.into()),
        }
    }

    /// What to tell the reader about a field that is not complete.
    fn missing(&self, ask: &Ask, cx: &App) -> Option<&'static str> {
        let answer = self.answer(ask, cx);
        if self.is_custom(ask) && answer.text.is_none() {
            return Some("请填写自定义回答");
        }
        let empty = answer.chosen.is_empty() && answer.text.is_none();
        (empty && !ask.optional).then_some("请回答这一项")
    }
}

/// An answer in one line.
fn summary(ask: &Ask, answers: &[Answer]) -> String {
    let Some(answer) = answers.iter().find(|answer| answer.ask == ask.id) else {
        return "未回答".into();
    };
    let label = |value: &SharedString| {
        let option = ask.options.iter().find(|option| option.value == *value);
        option.map_or(value, |option| &option.label).to_string()
    };
    let mut parts: Vec<_> = answer.chosen.iter().map(label).collect();
    parts.extend(answer.text.as_ref().map(ToString::to_string));
    match parts.is_empty() {
        true => "未回答".into(),
        false => parts.join(" · "),
    }
}

fn change(
    scene: &Scene,
    run: impl Fn(&mut Draft) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let (keep, part) = (scene.keep.clone(), scene.place.part.clone());
    move |_, cx| {
        keep.update(cx, |keep, cx| {
            run(keep.drafts.entry(part.clone()).or_default());
            cx.notify();
        });
    }
}

/// The text box of a field, made when it is first shown.
fn field(
    scene: &Scene,
    ask: &Ask,
    rows: usize,
    focus: bool,
    window: &mut Window,
    cx: &mut App,
) -> Entity<TextareaState> {
    let part = &scene.place.part;
    let found = scene
        .keep
        .read(cx)
        .drafts
        .get(part)
        .and_then(|draft| draft.texts.get(&ask.id).cloned());
    found.unwrap_or_else(|| {
        let state = cx.new(|cx: &mut Context<TextareaState>| {
            TextareaState::new(window, cx)
                .auto_grow(rows, 6)
                .placeholder(ask.placeholder.clone())
        });
        scene.keep.update(cx, |keep, _| {
            let draft = keep.drafts.entry(part.clone()).or_default();
            draft.texts.insert(ask.id.clone(), state.clone());
        });
        if focus {
            state.update(cx, |state, cx| state.focus(window, cx));
        }
        state
    })
}

fn text_box(
    scene: &Scene,
    ask: &Ask,
    state: &Entity<TextareaState>,
    open: bool,
    invalid: bool,
) -> AnyElement {
    let colors = scene.colors();
    let edge = if invalid {
        colors.error
    } else {
        colors.outline
    };
    div()
        .w_full()
        .child(
            Textarea::new(state)
                .aria_label(ask.label.clone())
                .disabled(!open)
                .text_size(px(13.))
                .rounded(px(4.))
                .bg(colors.choice.page)
                .border_color(edge),
        )
        .into_any_element()
}

fn ask_view(
    scene: &Scene,
    ask: &Ask,
    open: bool,
    number: Option<String>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (ui, colors, part) = (
        scene.ui.sized(ControlSize::Md),
        scene.colors(),
        scene.place.part.clone(),
    );
    let blank = Draft::default();
    let draft = scene.keep.read(cx).drafts.get(&part).unwrap_or(&blank);
    let custom = draft.is_custom(ask);
    let picked = draft.picked(ask).to_vec();
    let problem = draft.tried.then(|| draft.missing(ask, cx)).flatten();
    let options = ask
        .options
        .iter()
        .map(|it| (it.value.clone(), it.label.clone(), it.note.clone()));
    let own = ask.custom.clone();
    let options = options.chain(own.map(|label| (CUSTOM.into(), label, None)));
    let name = |value: &SharedString| SharedString::from(format!("{}-{value}", scene.id(&ask.id)));
    let body = match ask.kind {
        AskKind::Text => {
            let state = field(scene, ask, 2, false, window, cx);
            text_box(scene, ask, &state, open, problem.is_some())
        }
        AskKind::One => {
            let choices: Vec<_> = options
                .map(|(value, label, note)| {
                    let choice = Choice::new(name(&value), value, label);
                    match note {
                        Some(note) => choice.description(note),
                        None => choice,
                    }
                })
                .collect();
            let current = picked.first().cloned().unwrap_or_default();
            let id = ask.id.clone();
            let run = scene.clone();
            ui.radio_group(
                scene.id(&format!("{}-choices", ask.id)),
                ask.label.clone(),
                choices,
                &current,
                move |value: &SharedString, window, cx| {
                    let (id, value) = (id.clone(), value.clone());
                    change(&run, move |draft| {
                        draft.chosen.insert(id.clone(), vec![value.clone()]);
                    })(window, cx);
                },
            )
            .vertical()
            .read_only(!open)
            .invalid(problem.is_some())
            .into_any_element()
        }
        AskKind::Many => div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .children(options.map(|(value, label, note)| {
                let on = picked.contains(&value);
                let state = match on {
                    true => CheckboxState::Checked,
                    false => CheckboxState::Unchecked,
                };
                let (id, run) = (ask.id.clone(), scene.clone());
                ui.checkbox(name(&value), label, state)
                    .when_some(note, |s, note| s.description(note))
                    .disabled(!open)
                    .on_change(move |_, window, cx| {
                        let (id, value) = (id.clone(), value.clone());
                        change(&run, move |draft| {
                            let chosen = draft.chosen.entry(id.clone()).or_default();
                            match chosen.iter().position(|it| *it == value) {
                                Some(at) => {
                                    chosen.remove(at);
                                }
                                None => chosen.push(value.clone()),
                            }
                        })(window, cx);
                    })
            }))
            .into_any_element(),
    };
    let custom = (custom && ask.kind != AskKind::Text).then(|| {
        let state = field(scene, ask, 1, true, window, cx);
        div().pl(px(24.)).max_w(px(544.)).child(text_box(
            scene,
            ask,
            &state,
            open,
            problem.is_some(),
        ))
    });
    let aside = |text: SharedString, ink| small(false).text_color(ink).child(text);
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .children(number.map(|number| aside(number.into(), colors.quiet())))
        .child(
            small(true)
                .font_weight(FontWeight::SEMIBOLD)
                .child(ask.label.clone()),
        )
        .child(body)
        .children(custom)
        .children(ask.note.clone().map(|note| aside(note, colors.third())))
        .children(problem.map(|text| aside(text.into(), colors.danger())))
        .into_any_element()
}

fn answers(scene: &Scene, question: &Question, answers: &[Answer]) -> AnyElement {
    let colors = scene.colors();
    let rows = question.fields.iter().map(|ask| {
        small(true)
            .flex()
            .flex_wrap()
            .gap_x(px(12.))
            .gap_y(px(2.))
            .child(div().text_color(colors.second()).child(ask.label.clone()))
            .child(
                div()
                    .min_w_0()
                    .font_weight(quirekit_ui::MEDIUM)
                    .child(summary(ask, answers)),
            )
    });
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .children(rows)
        .into_any_element()
}

pub(super) fn question(
    scene: &Scene,
    it: &Question,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let colors = scene.colors();
    let part = scene.place.part.clone();
    let open = matches!(it.asking, Asking::Open | Asking::Failed(_));
    let (label, ink) = match &it.asking {
        Asking::Open => (None, colors.third()),
        Asking::Sending => (Some("正在提交"), colors.third()),
        Asking::Answered(_) => (Some("已回答"), colors.tone(Tone::Success).text),
        Asking::Expired => (Some("问题已过期"), colors.third()),
        Asking::Failed(_) => (Some("提交失败"), colors.danger()),
    };
    let title = it.title.clone().unwrap_or("需要你的回答".into());
    let heading = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(14.))
                .line_height(px(21.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title.clone()),
        )
        .children(label.map(|label| small(false).flex_none().text_color(ink).child(label)));
    let shown = scene.keep.read(cx).is_open(&part, !it.brief);
    let body = match &it.asking {
        Asking::Answered(given) => shown.then(|| answers(scene, it, given)),
        _ if it.brief => None,
        _ => {
            let count = it.fields.len();
            let fields: Vec<_> = it
                .fields
                .iter()
                .enumerate()
                .map(|(at, ask)| {
                    let number = (count > 1).then(|| format!("{} / {count}", at + 1));
                    ask_view(scene, ask, open, number, window, cx)
                })
                .collect();
            Some(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(16.))
                    .children(fields)
                    .into_any_element(),
            )
        }
    };
    let error = match &it.asking {
        Asking::Failed(text) => {
            let text = match text.is_empty() {
                true => "提交失败，回答已保留".into(),
                false => text.clone(),
            };
            Some(small(false).text_color(colors.danger()).child(text))
        }
        _ => None,
    };
    let button = |id: &'static str, label: &'static str, kind| {
        scene.ui.sized(ControlSize::Sm).button(id, label, kind)
    };
    let action = match &it.asking {
        Asking::Answered(_) if it.brief => {
            let (keep, label) = (
                scene.keep.clone(),
                if shown {
                    "收起回答"
                } else {
                    "查看回答"
                },
            );
            Some(
                button("answers", label, ButtonKind::Ghost)
                    .look(ButtonLook::Link)
                    .on_click(move |_, _, cx| {
                        keep.update(cx, |keep, cx| keep.set_open(&part, !shown, cx));
                    }),
            )
        }
        Asking::Answered(_) | Asking::Expired => None,
        _ if it.brief => {
            let (emit, place) = (scene.emit.clone(), scene.place.clone());
            Some(
                button("open", "回答问题", ButtonKind::Neutral)
                    .look(ButtonLook::Outline)
                    .disabled(!open)
                    .on_click(move |_, window, cx| {
                        emit(ChatEvent::OpenQuestion(place.clone()), window, cx);
                    }),
            )
        }
        asking => {
            let (scene, fields) = (scene.clone(), it.fields.clone());
            Some(
                button("send", "提交回答", ButtonKind::Primary)
                    .loading(*asking == Asking::Sending)
                    .disabled(!open)
                    .on_click(move |_, window, cx| {
                        if let Some(answers) = complete(&scene, &fields, cx) {
                            let place = scene.place.clone();
                            (scene.emit)(ChatEvent::Answer { place, answers }, window, cx);
                        }
                    }),
            )
        }
    };
    div()
        .id(scene.id("question"))
        .role(Role::Group)
        .aria_label(title)
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.))
        .text_color(colors.text)
        .when(!it.brief, |s| {
            s.px(px(16.))
                .py(px(14.))
                .rounded(px(6.))
                .bg(colors.bubble())
        })
        .child(heading)
        .children(
            it.note
                .clone()
                .map(|note| small(true).text_color(colors.second()).child(note)),
        )
        .children(body)
        .children(error)
        .children(action.map(|button| div().flex().child(button)))
        .into_any_element()
}

/// The answers, unless something is missing, which is then pointed out.
fn complete(scene: &Scene, fields: &[Ask], cx: &mut App) -> Option<Vec<Answer>> {
    let part = scene.place.part.clone();
    let answers = {
        let blank = Draft::default();
        let cx = &*cx;
        let draft = scene.keep.read(cx).drafts.get(&part).unwrap_or(&blank);
        let whole = fields.iter().all(|ask| draft.missing(ask, cx).is_none());
        whole.then(|| fields.iter().map(|ask| draft.answer(ask, cx)).collect())
    };
    scene.keep.update(cx, |keep, cx| {
        keep.drafts.entry(part).or_default().tried = answers.is_none();
        cx.notify();
    });
    answers
}
