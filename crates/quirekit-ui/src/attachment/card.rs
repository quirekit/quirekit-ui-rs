//! One attachment, in any of the layouts.
use super::{
    AttachmentAction, AttachmentItem, AttachmentState, Attachments, AttachmentsLayout as Layout,
    OnAction, item::parts,
};
use crate::{
    Button, ButtonKind, ControlSize, Controls, FileIcon, IconName, theme::mix, viewer::failed,
};
use gpui_kit::{
    AnyElement, App, Div, ImageSource, SharedString, TestSupportExt, Window,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};

impl AttachmentAction {
    fn name(self) -> &'static str {
        match self {
            Self::Open => crate::locale().attachment.open,
            Self::Download => crate::locale().attachment.download,
            Self::Retry => crate::locale().common.retry,
            Self::Remove => crate::locale().attachment.remove,
        }
    }

    const fn id(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Download => "download",
            Self::Retry => "retry",
            Self::Remove => "remove",
        }
    }

    const fn icon(self) -> IconName {
        match self {
            Self::Open => IconName::ExternalLink,
            Self::Download => IconName::Download,
            Self::Retry => IconName::RefreshCw,
            Self::Remove => IconName::Close,
        }
    }
}

impl AttachmentState {
    fn name(self) -> Option<&'static str> {
        match self {
            Self::Ready => None,
            Self::Uploading => Some(crate::locale().attachment.uploading),
            Self::Failed => Some(crate::locale().attachment.failed),
            Self::Unavailable => Some(crate::locale().attachment.unavailable),
        }
    }
}

/// The name on one line, whose end is never cut.
fn name(name: &SharedString) -> Div {
    let (start, end) = parts(name);
    div()
        .flex()
        .min_w_0()
        .max_w_full()
        .child(
            div()
                .min_w_0()
                .flex_initial()
                .truncate()
                .child(start.to_owned()),
        )
        .when(!end.is_empty(), |s| {
            s.child(
                div()
                    .flex_none()
                    .max_w_full()
                    .truncate()
                    .child(end.to_owned()),
            )
        })
}

/// `over` is for a button that lies on a picture.
pub(super) fn action(
    ui: Controls,
    on: &OnAction,
    item: &AttachmentItem,
    action: AttachmentAction,
    over: bool,
) -> Button {
    let colors = ui.colors;
    let label = format!("{} {}", action.name(), item.name);
    let (on, id) = (on.clone(), item.id.clone());
    let button = if over {
        let side = px(if ui.touch { 44. } else { 24. });
        let face = mix(colors.surface, colors.tip, 0.72);
        let face = gpui_kit::Rgba { a: 0.8, ..face };
        let paint = [
            face.into(),
            colors.tip.into(),
            colors.tip.into(),
            colors.tip_text.into(),
        ];
        Button::painted(
            action.id().into(),
            label.into(),
            paint,
            Icon::new(action.icon()).with_size(px(14.)),
        )
        .size(side)
        .rounded_full()
    } else {
        ui.sized(ControlSize::Xs)
            .icon_button(action.id(), label, action.icon(), ButtonKind::Ghost)
            .text_color(colors.muted)
    };
    button
        .tooltip(action.name())
        .on_click(move |_, window, cx| on(&id, action, window, cx))
}

impl Attachments {
    fn actions(&self, item: &AttachmentItem, group: &SharedString, over: bool) -> Option<Div> {
        let offered = item.offered();
        let quiet = item.state == AttachmentState::Ready && !self.ui.touch;
        (!offered.is_empty()).then(|| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(2.))
                .children(offered.into_iter().map(|action| {
                    let button = self::action(self.ui, &self.on, item, action, over);
                    let hides = quiet && action == AttachmentAction::Remove;
                    div()
                        .flex_none()
                        .when(hides, |s| {
                            s.opacity(0.)
                                .group_hover(group.clone(), |s| s.opacity(1.))
                                .in_focus(|s| s.opacity(1.))
                        })
                        .child(button)
                }))
        })
    }

    /// What is drawn small for `item`.
    fn small(&self, item: &AttachmentItem, cx: &App) -> Option<ImageSource> {
        match &self.thumbnails {
            Some(small) => small.read(cx).source(item),
            None => item.shown().cloned(),
        }
    }

    fn face(
        &self,
        at: usize,
        item: &AttachmentItem,
        small: Option<ImageSource>,
        side: f32,
        icon: f32,
    ) -> Div {
        let colors = self.ui.colors;
        let grid = self.layout == Layout::Grid;
        let Some(source) = small else {
            return div()
                .flex_none()
                .size(px(side))
                .flex()
                .items_center()
                .justify_center()
                .child(FileIcon::named(&item.name).width(px(icon)));
        };
        let opened = self.opened.clone();
        let place = self.places.iter().position(|it| *it == at);
        let place = place.filter(|_| self.looks());
        let picture = self
            .ui
            .image(
                "thumbnail",
                source,
                item.alt.clone().unwrap_or_else(|| item.name.clone()),
            )
            .height(if grid { 112. } else { side })
            .compact(if self.layout == Layout::Inline {
                16.
            } else {
                20.
            })
            .unhinted()
            .when_some(self.thumbnails.clone(), |s, small| {
                let id = item.id.clone();
                s.on_reload(move |_, cx| small.update(cx, |small, cx| small.again(&id, cx)))
            })
            .rounding(if self.layout == Layout::Strip { 6. } else { 4. })
            .when(!grid, |s| s.width(side))
            .when_some(place.zip(opened), |s, (place, opened)| {
                s.on_preview(move |_, cx| {
                    opened.update(cx, |opened, cx| {
                        (opened.at, opened.used) = (Some(place), true);
                        cx.notify();
                    });
                })
            });
        div()
            .flex_none()
            .when(grid, |s| s.w_full().h(px(112.)).flex().flex_col())
            .when(!grid, |s| s.size(px(side)))
            .text_color(colors.muted)
            .child(picture)
    }

    pub(super) fn card(
        &self,
        at: usize,
        item: &AttachmentItem,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (ui, colors, layout) = (self.ui, self.ui.colors, self.layout);
        let group = SharedString::from(format!("attachment-{}", item.id));
        let small = self.small(item, cx);
        let broken = small
            .as_ref()
            .is_some_and(|source| failed(source, window, cx));
        let uploading = item.state == AttachmentState::Uploading;
        let progress = item.progress.filter(|_| uploading);
        let status = item
            .status
            .clone()
            .or_else(|| item.state.name().map(Into::into))
            .or_else(|| broken.then(|| crate::locale().attachment.no_thumbnail.into()))
            .map(|text| match progress {
                Some(part) => format!("{text} · {:.0}%", part.clamp(0., 1.) * 100.).into(),
                None => text,
            });
        let media = item.is_picture();
        let touch = ui.touch;
        let frame = div()
            .id(group.clone())
            .test_support()
            .group(group.clone())
            .relative()
            .min_w_0()
            .max_w_full()
            .text_color(colors.text);
        let bar = progress.map(|part| {
            let label = format!("{} {}", crate::locale().attachment.uploading, item.name);
            ui.progress("progress", label, part)
        });
        if layout == Layout::Strip && media {
            let side = if touch { 96. } else { 64. };
            let label = crate::locale().said(&item.name, &item.meta());
            return frame
                .flex_none()
                .size(px(side))
                .aria_label(label)
                .child(self.face(at, item, small, side, 28.))
                .children(
                    status
                        .filter(|_| item.state != AttachmentState::Ready)
                        .map(|text| {
                            ui.note(text)
                                .absolute()
                                .left(px(3.))
                                .right(px(3.))
                                .bottom(px(3.))
                                .p(px(2.))
                                .rounded(px(4.))
                                .bg(colors.surface)
                                .truncate()
                                .when(item.state == AttachmentState::Failed, |s| {
                                    s.text_color(colors.error)
                                })
                        }),
                )
                .children(
                    self.actions(item, &group, true)
                        .map(|actions| actions.absolute().top(px(3.)).right(px(3.))),
                )
                .children(bar.map(|bar| {
                    div()
                        .absolute()
                        .left(px(3.))
                        .right(px(3.))
                        .bottom_0()
                        .child(bar)
                }))
                .into_any_element();
        }
        let strip = layout == Layout::Strip;
        let inline = layout == Layout::Inline;
        let tall = layout == Layout::Grid && media;
        let side = match layout {
            Layout::Inline | Layout::List if touch => 44.,
            Layout::Inline => 24.,
            _ => 40.,
        };
        let meta = item.meta();
        let known = !inline && !meta.is_empty() && !(strip && status.is_some());
        let content = div()
            .min_w_0()
            .flex()
            .flex_col()
            .justify_center()
            .gap(px(2.))
            .map(|s| match inline {
                true => s.max_w(px(256.)),
                false => s.flex_1(),
            })
            .child(name(&item.name).map(|s| match strip {
                true => s.text_size(px(13.)).line_height(px(21.)),
                false => s.text_size(px(14.)).line_height(px(22.)),
            }))
            .when(known, |s| s.child(ui.note(meta).truncate()))
            .children(status.map(|text| {
                let note = match uploading && progress.is_none() {
                    true => ui.note_around(ui.shimmer("status", text)),
                    false => ui.note(text),
                };
                note.truncate()
                    .text_color(if item.state == AttachmentState::Failed {
                        colors.error
                    } else {
                        colors.menu_ink()
                    })
            }));
        let preview = self.face(at, item, small, side, if inline { 18. } else { 28. });
        let (above, beside) = match tall {
            true => (Some(preview), None),
            false => (None, Some(preview)),
        };
        let row = div()
            .flex()
            .items_center()
            .min_w_0()
            .gap(px(if inline { 6. } else { 8. }))
            .children(beside)
            .child(content)
            .children(self.actions(item, &group, false));
        frame
            .flex()
            .flex_col()
            .gap(px(8.))
            .map(|s| match layout {
                Layout::List => s
                    .w_full()
                    .py(px(8.))
                    .when(self.bare, |s| {
                        s.px(px(8.))
                            .rounded(px(4.))
                            .border_1()
                            .border_color(colors.rule())
                    })
                    .when(at > 0 && !self.bare, |s| {
                        s.border_t_1().border_color(colors.rule())
                    }),
                _ => s.border_1().border_color(colors.rule()).rounded(px(4.)),
            })
            .when(inline, |s| s.px(px(6.)).py(px(4.)))
            .when(layout == Layout::Grid, |s| {
                s.w_full().p(px(8.)).min_h(px(64.))
            })
            .when(strip, |s| {
                s.flex_none()
                    .w(px(220.))
                    .h(px(64.))
                    .p(px(8.))
                    .rounded(px(6.))
                    .bg(colors.overlay)
                    .justify_center()
            })
            .children(above)
            .child(row)
            .children(bar.map(|bar| {
                div()
                    .when(strip, |s| {
                        s.absolute().left(px(8.)).right(px(8.)).bottom(px(3.))
                    })
                    .child(bar)
            }))
            .into_any_element()
    }
}
