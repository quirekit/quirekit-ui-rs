//! The picture itself, and what to say while there is none.
use super::{
    look::{Act, Look, act},
    shown::Progress,
};
use crate::{
    ButtonKind, ButtonLook, Controls, Spinner, SpinnerSize,
    handler::Run,
    hold::{NoPreview, hold},
    overlay::measure,
};
use gpui_kit::{
    AnyElement, App, ClickEvent, Div, DragMoveEvent, Entity, EntityId, ImageSource, MouseButton,
    ObjectFit, Rgba, Role, ScrollEvent, SharedString, TestSupportExt, div, img, prelude::*, px,
};

struct Grip(EntityId);

/// The picture, which can be dragged, pinched, scrolled and pressed twice to come closer.
pub(super) fn stage(
    ui: Controls,
    look: &Entity<Look>,
    label: SharedString,
    background: Option<Rgba>,
    close: Run,
    cx: &App,
) -> AnyElement {
    let now = look.read(cx);
    let (stage, area) = (now.stage, now.area);
    let drawn = now.shown.as_ref().and_then(|it| it.read(cx).image.clone());
    let shown = stage.shown();
    let owner = look.entity_id();
    let placed = look.clone();
    let (pressed, moved) = (look.clone(), look.clone());
    let (wheel, pinch, click) = (look.clone(), look.clone(), look.clone());
    let picture = drawn.filter(|_| stage.ready()).map(|image| {
        img(ImageSource::Render(image))
            .id("picture")
            .aria_label(label)
            .absolute()
            .left(area.size.width / 2. + stage.offset.x - shown.width / 2.)
            .top(area.size.height / 2. + stage.offset.y - shown.height / 2.)
            .w(shown.width)
            .h(shown.height)
            .when_some(background, |s, color| s.bg(color))
            .object_fit(ObjectFit::Fill)
    });
    let status = match now.progress(cx) {
        Progress::Ready => None,
        Progress::Waiting => Some(waiting(ui)),
        Progress::Failed => Some(failed(ui, look)),
    };
    div()
        .id("stage")
        .test_support()
        .flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .items_center()
        .justify_center()
        .relative()
        .overflow_hidden()
        .map(|s| match stage.is_enlarged() {
            true => s.cursor_grab().on_drag(Grip(owner), hold),
            false => s.on_drag(Grip(owner), |_, _, _, cx| cx.new(|_| NoPreview)),
        })
        .child(measure(move |bounds, cx| {
            placed.update(cx, |look, cx| {
                if look.place(bounds) {
                    cx.notify();
                }
            });
        }))
        .on_mouse_down(MouseButton::Left, move |event, _, cx| {
            pressed.update(cx, |look, _| {
                look.held = Some((event.position, look.stage.offset));
            });
        })
        .on_drag_move::<Grip>(move |event: &DragMoveEvent<Grip>, _, cx| {
            if event.drag(cx).0 != owner {
                return;
            }
            moved.update(cx, |look, cx| {
                if let Some((from, start)) = look.held {
                    look.stage.pan(start + (event.event.position - from));
                    cx.notify();
                }
            });
        })
        .on_scroll(move |event: &ScrollEvent, window, cx| {
            let by = f32::from(event.delta.pixel_delta(window.line_height()).y);
            wheel.update(cx, |look, cx| {
                let scale = look.stage.scale * (by.clamp(-100., 100.) * 0.004).exp();
                let anchor = look.offset_of(event.position);
                look.stage.zoom(scale, anchor);
                cx.notify();
            });
            cx.stop_propagation();
        })
        .on_pinch(move |event, _, cx| {
            pinch.update(cx, |look, cx| {
                let anchor = look.offset_of(event.position);
                look.stage
                    .zoom(look.stage.scale * (1. + event.delta), anchor);
                cx.notify();
            });
        })
        .on_click(move |event: &ClickEvent, window, cx| {
            let at = event.position();
            let on_picture = click.update(cx, |look, cx| {
                let from = look.offset_of(at) - look.stage.offset;
                let shown = look.stage.shown();
                let inside = from.x.abs() <= shown.width / 2. && from.y.abs() <= shown.height / 2.;
                if inside && event.click_count() == 2 {
                    let anchor = look.offset_of(at);
                    look.stage.toggle(anchor);
                    cx.notify();
                }
                inside
            });
            if !on_picture {
                close(window, cx);
            }
        })
        .children(picture)
        .children(status)
        .into_any_element()
}

/// What stands in the middle where there is no picture.
pub(super) fn message(ui: Controls) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.))
        .text_size(px(14.))
        .line_height(px(22.))
        .text_color(ui.colors().menu_ink())
}

fn waiting(ui: Controls) -> AnyElement {
    let text = crate::locale().image.opening;
    message(ui)
        .id("loading")
        .test_support()
        .role(Role::Status)
        .aria_label(text)
        .child(Spinner::new(text, ui.colors()).size(SpinnerSize::Large))
        .child(text)
        .into_any_element()
}

fn failed(ui: Controls, look: &Entity<Look>) -> AnyElement {
    let text = crate::locale().image.failed;
    let look = look.clone();
    message(ui)
        .id("failed")
        .test_support()
        .role(Role::Alert)
        .aria_label(text)
        // A press here is not one beside the picture, which closes the preview.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(text)
        .child(
            ui.button("again", crate::locale().common.reload, ButtonKind::Neutral)
                .look(ButtonLook::Outline)
                .on_click(move |_, _, cx| act(&look, Act::Again, 0, cx)),
        )
        .into_any_element()
}
