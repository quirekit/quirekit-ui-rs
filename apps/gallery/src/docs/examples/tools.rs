use super::{Guide, Layout, TITLE};
use crate::words::{named, t};
use crate::{INKS, controls::ALIGNMENTS};
use gpui_kit::{AnyElement, Context, FontWeight, div, prelude::*, px, rgb};
use quirekit_ui::{icon_choices, stepper, swatches};

impl Guide {
    pub(in crate::docs) fn stepper(&self, layout: Layout, cx: &Context<Self>) -> AnyElement {
        let points = self.samples.style.points;
        let control = stepper(
            "demo-stepper",
            points,
            12..=32,
            "pt",
            layout.tools(),
            cx.listener(|this, value, _, cx| {
                this.samples.style.points = *value;
                cx.notify();
            }),
        );
        div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(14.))
            .child(control)
            .child(
                div()
                    .w_full()
                    .text_center()
                    .text_size(px(f32::from(points) * 96. / 72.))
                    .line_height(px(56.))
                    .child(t("城市漫步")),
            )
            .into_any_element()
    }

    pub(in crate::docs) fn alignment(&self, layout: Layout, cx: &Context<Self>) -> AnyElement {
        let align = self.samples.style.align;
        let alignments = named(ALIGNMENTS);
        let group = icon_choices(
            "demo-alignment",
            &alignments,
            align,
            layout.tools(),
            cx.listener(|this, value, _, cx| {
                this.samples.style.align = *value;
                cx.notify();
            }),
        );
        div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(16.))
            .child(group)
            .child(
                div()
                    .w_full()
                    .text_size(px(20.))
                    .text_align(align)
                    .child(t(TITLE)),
            )
            .into_any_element()
    }

    pub(in crate::docs) fn palette(&self, layout: Layout, cx: &Context<Self>) -> AnyElement {
        let ink = self.samples.style.ink;
        let palette = swatches(
            "demo-ink",
            &named(INKS),
            ink,
            layout.tools(),
            cx.listener(|this, value, _, cx| {
                this.samples.style.ink = *value;
                cx.notify();
            }),
        );
        div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(14.))
            .child(palette)
            .child(
                div()
                    .w_full()
                    .bg(rgb(0xffffff))
                    .rounded(px(6.))
                    .p(px(14.))
                    .text_color(rgb(ink))
                    .text_center()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(20.))
                            .child(t(TITLE)),
                    )
                    .child(
                        div()
                            .mt(px(4.))
                            .font_family(crate::MONO)
                            .text_size(px(12.))
                            .child(format!("#{ink:06X}")),
                    ),
            )
            .into_any_element()
    }
}
