use super::files::{FileRule, pick_files};
use crate::handler::Run;
use crate::{Controls, IconName, Tone};
use gpui_kit::{
    App, ElementId, ExternalPaths, Role, SharedString, TestSupportExt, Window,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};
use std::{path::PathBuf, rc::Rc};

type Files = Rc<dyn Fn(&[PathBuf], &mut Window, &mut App)>;

/// A target for files from the desktop. Pressing it opens the system window for
/// files. Both ways pass the same checks, and the zone says why a file is refused.
#[derive(IntoElement)]
pub struct DropZone {
    ui: Controls,
    id: ElementId,
    title: SharedString,
    hint: Option<SharedString>,
    rule: FileRule,
    taken: usize,
    compact: bool,
    disabled: bool,
    browse: Option<Run>,
    files: Files,
}

#[derive(Default)]
struct Intake {
    /// The system window is open.
    picking: bool,
    refused: Vec<(SharedString, SharedString)>,
}

impl Controls {
    /// The callback receives the files that pass the rule.
    pub fn drop_zone(
        self,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        files: impl Fn(&[PathBuf], &mut Window, &mut App) + 'static,
    ) -> DropZone {
        DropZone {
            ui: self,
            id: id.into(),
            title: title.into(),
            hint: None,
            rule: FileRule::new(),
            taken: 0,
            compact: false,
            disabled: false,
            browse: None,
            files: Rc::new(files),
        }
    }
}

impl DropZone {
    setters! {
        /// Which files fit. One file of any type by default.
        value rule: FileRule;
        /// How many files the host holds. A full zone takes no more.
        value taken: usize;
        /// Replaces the words made from the rule.
        maybe hint: SharedString;
        /// One row, for a form with limited height.
        flag compact;
        /// Show it as unavailable and ignore input.
        value disabled: bool;
    }

    /// Choose files in another way than the system window.
    pub fn on_browse(mut self, browse: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.browse = Some(Rc::new(browse));
        self
    }
}

impl RenderOnce for DropZone {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let disabled = self.disabled || self.rule.room(self.taken) == 0;
        let tone = colors.tone(Tone::Primary);
        let face = colors.choice.recess;
        let intake =
            window.use_keyed_state((self.id.clone(), "intake"), cx, |_, _| Intake::default());
        let refused = intake.read(cx).refused.clone();
        let hint = self.hint.or_else(|| {
            let text = self.rule.describe();
            (!text.is_empty()).then(|| text.into())
        });
        let take: Files = {
            let (intake, rule, taken, files) =
                (intake.clone(), self.rule.clone(), self.taken, self.files);
            Rc::new(move |paths, window, cx| {
                let choice = rule.check(paths, taken);
                intake.update(cx, |intake, cx| {
                    intake.refused = choice.refused;
                    cx.notify();
                });
                if !choice.files.is_empty() {
                    files(&choice.files, window, cx);
                }
            })
        };
        let browse = self.browse.unwrap_or_else(|| {
            let (rule, title, take) = (self.rule, self.title.clone(), take.clone());
            Rc::new(move |window, cx| {
                if std::mem::replace(&mut intake.as_mut(cx).picking, true) {
                    return;
                }
                let (intake, take) = (intake.clone(), take.clone());
                pick_files(
                    title.clone(),
                    &rule,
                    window,
                    cx,
                    move |paths, window, cx| {
                        intake.update(cx, |intake, _| intake.picking = false);
                        if let Some(paths) = paths {
                            take(&paths, window, cx);
                        }
                    },
                );
            })
        });
        let side = px(if self.compact { 32. } else { 40. });
        let zone = div()
            .id(self.id)
            .test_support()
            .role(Role::Button)
            .aria_label(match &hint {
                Some(hint) => crate::locale().said(&self.title, hint).into(),
                None => self.title.clone(),
            })
            .w_full()
            .flex()
            .items_center()
            .gap(px(if self.compact { 12. } else { 8. }))
            .px(px(if self.compact { 12. } else { 24. }))
            .py(px(if self.compact { 12. } else { 16. }))
            .when(!self.compact, |s| {
                s.flex_col().justify_center().min_h(px(160.)).text_center()
            })
            .rounded(px(12.))
            .border_1()
            .border_color(colors.line)
            .bg(face)
            .when(disabled, |s| {
                s.cursor_not_allowed()
                    .border_color(colors.choice.disabled_edge)
                    .text_color(colors.choice.disabled_text)
            })
            .when(!disabled, |s| {
                s.tab_index(0)
                    .cursor_pointer()
                    .hover(|s| s.bg(tone.soft))
                    .focus_visible(|s| s.shadow(colors.ring()))
                    .drag_over::<ExternalPaths>(move |s, _, _, _| {
                        s.bg(tone.soft).border_color(colors.primary)
                    })
                    .on_click(move |_, window, cx| browse(window, cx))
                    .on_drop::<ExternalPaths>(move |paths, window, cx| {
                        take(paths.paths(), window, cx);
                    })
            })
            .child(
                div()
                    .size(side)
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(if disabled { face } else { tone.soft })
                    .text_color(if disabled {
                        colors.choice.disabled_text
                    } else {
                        tone.text
                    })
                    .child(Icon::new(IconName::Upload).with_size(px(20.))),
            )
            .child(
                div()
                    .min_w_0()
                    .text_size(px(13.))
                    .line_height(px(21.))
                    .child(div().font_weight(crate::MEDIUM).child(self.title))
                    .children(hint.map(|hint| {
                        let note = self.ui.note(hint);
                        note.when(disabled, |s| s.text_color(colors.choice.disabled_text))
                    })),
            );
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(zone)
            .children(refused.into_iter().enumerate().map(|(at, (name, why))| {
                div()
                    .id(("refused", at))
                    .test_support()
                    .role(Role::Alert)
                    .aria_label(format!("{name}{}{why}", crate::locale().colon))
                    .flex()
                    .gap(px(8.))
                    .text_size(px(12.))
                    .line_height(px(20.))
                    .text_color(colors.error)
                    .child(div().min_w_0().truncate().child(name))
                    .child(div().flex_none().child(why))
            }))
    }
}
