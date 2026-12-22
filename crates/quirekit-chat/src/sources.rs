use super::{ChatEvent, Scene, Source, small};
use crate::ChatColors;
use gpui_kit::{
    AnyElement, App, Role, Window, base::AccordionTrigger, component::Icon, component::Sizable,
    div, prelude::*, px,
};
use quirekit_ui::IconName;

pub(super) fn sources(
    scene: &Scene,
    sources: &[Source],
    _: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let colors = scene.colors();
    let part = scene.place.part.clone();
    let open = scene.keep.read(cx).is_open(&part, false);
    let keep = scene.keep.clone();
    let small_icon = |icon| Icon::new(icon).with_size(px(12.)).flex_none();
    let row = AccordionTrigger::new(scene.id("sources"))
        .open(open)
        .aria_label(format!("引用来源，共 {} 项", sources.len()))
        .on_change(move |open, _, _, cx| {
            keep.update(cx, |keep, cx| keep.set_open(&part, open, cx));
        })
        .flex()
        .items_center()
        .gap(px(6.))
        .py(px(5.))
        .rounded(px(4.))
        .text_size(px(12.))
        .line_height(px(20.))
        .text_color(colors.second())
        .cursor_pointer()
        .hover(|s| s.text_color(colors.text))
        .focus_visible(|s| s.bg(colors.selected))
        .child(small_icon(IconName::BookOpen))
        .child(div().font_weight(quirekit_ui::MEDIUM).child("引用来源"))
        .child(sources.len().to_string())
        .child(small_icon(match open {
            true => IconName::ChevronDown,
            false => IconName::ChevronRight,
        }));
    let list = open.then(|| {
        let rows = sources.iter().enumerate().map(|(at, source)| {
            let (emit, place, id) = (scene.emit.clone(), scene.place.clone(), source.id.clone());
            let aside = [&source.origin, &source.note].into_iter().flatten();
            div()
                .id(source.id.clone())
                .role(Role::Link)
                .aria_label(source.title.clone())
                .flex()
                .items_start()
                .gap(px(6.))
                .rounded(px(4.))
                .when(source.disabled, |s| s.opacity(0.6).cursor_not_allowed())
                .when(!source.disabled, |s| {
                    s.tab_index(0)
                        .cursor_pointer()
                        .group("source")
                        .focus_visible(|s| s.bg(colors.selected))
                        .on_click(move |_, window, cx| {
                            let (place, source) = (place.clone(), id.clone());
                            emit(ChatEvent::Source { place, source }, window, cx);
                        })
                })
                .child(
                    small(false)
                        .flex_none()
                        .min_w(px(16.))
                        .text_color(colors.quiet())
                        .child((at + 1).to_string()),
                )
                .child(
                    div()
                        .min_w_0()
                        .child(
                            small(true)
                                .flex()
                                .items_center()
                                .gap(px(4.))
                                .text_color(colors.text)
                                .group_hover("source", |s| s.underline())
                                .child(div().min_w_0().truncate().child(source.title.clone()))
                                .when(!source.disabled, |s| {
                                    s.child(small_icon(IconName::ArrowUpRight))
                                }),
                        )
                        .children(aside.map(|text| {
                            small(false).text_color(colors.third()).child(text.clone())
                        })),
                )
        });
        div()
            .mt(px(6.))
            .max_w(px(576.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .children(rows)
    });
    div()
        .flex()
        .flex_col()
        .items_start()
        .child(row)
        .children(list)
        .into_any_element()
}
