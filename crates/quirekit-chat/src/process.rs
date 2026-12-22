//! Rows that open: reasoning, tools and whole processes.
use super::{
    Action, Code, Process, Progress, Reasoning, Scene, Tool,
    actions::{CopyButton, mark, scene_actions},
    message::{parts, selectable},
    small,
};
use crate::ChatColors;
use gpui_kit::{
    AnyElement, App, ElementId, SharedString, Window,
    base::{AccordionTrigger, motion::transition},
    component::Icon,
    component::Sizable,
    div,
    prelude::*,
    px, radians,
};
use quirekit_prose::ProseControls;
use quirekit_ui::{IconName, Tone};
use std::f32::consts::FRAC_PI_2;

/// How much of the reasoning is in view while it arrives.
const LIVE: f32 = 168.;
/// Code in a tool scrolls beyond this height.
const CODE: f32 = 240.;

impl Progress {
    fn label(&self) -> &'static str {
        match self {
            Self::Pending => "等待执行",
            Self::Running => "执行中",
            Self::Waiting => "等待确认",
            Self::Done => "已完成",
            Self::Stopped => "已取消",
            Self::Unknown => "结果未确认",
            Self::Failed(_) => "执行失败",
        }
    }

    /// Stands in for the step's own icon once something needs attention.
    fn icon(&self) -> Option<IconName> {
        Some(match self {
            Self::Pending | Self::Running | Self::Done => return None,
            Self::Waiting => IconName::Clock,
            Self::Stopped => IconName::Stop,
            Self::Unknown => IconName::CircleHelp,
            Self::Failed(_) => IconName::CircleX,
        })
    }
}

struct Row<'a> {
    title: SharedString,
    icon: IconName,
    progress: &'a Progress,
    status: Option<SharedString>,
    preview: Option<SharedString>,
    meta: Option<SharedString>,
    open: bool,
}

impl Row<'_> {
    fn draw(self, scene: &Scene, window: &mut Window, cx: &mut App) -> AccordionTrigger {
        let colors = scene.colors();
        let ink = match self.progress {
            Progress::Failed(_) => colors.danger(),
            Progress::Waiting => colors.tone(Tone::Warning).text,
            _ => colors.quiet(),
        };
        let calm = ink == colors.quiet();
        let id: ElementId = scene.id("row").into();
        let turn = transition(
            (id.clone(), "arrow"),
            if self.open { 1f32 } else { 0. },
            quirekit_ui::motion::transition(quirekit_ui::motion::CONTROL),
            window,
            cx,
        );
        let status = self.status.unwrap_or(self.progress.label().into());
        let name = [Some(&self.title), self.preview.as_ref(), Some(&status)]
            .into_iter()
            .flatten()
            .map(SharedString::as_ref)
            .collect::<Vec<_>>()
            .join("，");
        let (keep, part) = (scene.keep.clone(), scene.place.part.clone());
        let shown = match self.progress {
            Progress::Done => None,
            progress if progress.is_live() => Some(
                scene
                    .ui
                    .shimmer(scene.id("status"), status)
                    .into_any_element(),
            ),
            _ => Some(div().child(status).into_any_element()),
        };
        AccordionTrigger::new(id)
            .open(self.open)
            .aria_label(name)
            .on_change(move |open, _, _, cx| {
                keep.update(cx, |keep, cx| keep.set_open(&part, open, cx));
            })
            .max_w_full()
            .flex()
            .items_center()
            .gap(px(6.))
            .py(px(5.))
            .rounded(px(4.))
            .text_size(px(12.))
            .line_height(px(20.))
            .text_color(ink)
            .cursor_pointer()
            .when(calm, |s| s.hover(|s| s.text_color(colors.text)))
            .focus_visible(|s| s.bg(colors.selected))
            .child(mark(self.progress.icon().unwrap_or(self.icon)))
            .child(div().min_w_0().truncate().child(self.title))
            .when_some(self.preview, |s, preview| {
                s.child(div().flex_none().size(px(2.)).rounded_full().bg(ink))
                    .child(div().min_w_0().max_w(px(384.)).truncate().child(preview))
            })
            .when_some(shown, |s, shown| {
                s.child(div().flex_none().max_w(px(192.)).truncate().child(shown))
            })
            .when_some(self.meta, |s, meta| {
                // Room for three digits and a unit, so a running count does not move the arrow.
                s.child(
                    div()
                        .flex_none()
                        .min_w(px(37.))
                        .max_w(px(192.))
                        .truncate()
                        .text_center()
                        .child(meta),
                )
            })
            .child(
                Icon::new(IconName::ChevronRight)
                    .with_size(px(14.))
                    .flex_none()
                    .rotate(radians(FRAC_PI_2 * turn)),
            )
    }
}

/// A row, what it opens, and what stays in view below it either way.
fn fold(
    row: AccordionTrigger,
    details: Option<AnyElement>,
    always: Option<AnyElement>,
) -> AnyElement {
    div()
        .w_full()
        .flex()
        .flex_col()
        .items_start()
        .child(row)
        .children(details.map(|details| div().w_full().pt(px(4.)).pb(px(6.)).child(details)))
        .children(always.map(|always| div().w_full().pt(px(4.)).child(always)))
        .into_any_element()
}

fn failure(scene: &Scene, text: &SharedString) -> AnyElement {
    small(false)
        .flex()
        .items_start()
        .gap(px(6.))
        .text_color(scene.colors().danger())
        .child(div().pt(px(2.)).child(mark(IconName::CircleX)))
        .child(div().min_w_0().child(text.clone()))
        .into_any_element()
}

/// An error and the buttons stay in view when the row is closed.
fn outside(scene: &Scene, progress: &Progress, actions: &[Action]) -> Option<AnyElement> {
    let error = match progress {
        Progress::Failed(text) if !text.is_empty() => Some(failure(scene, text)),
        _ => None,
    };
    let buttons = scene_actions(scene, actions, progress.is_live());
    let buttons = (!buttons.is_empty()).then_some(buttons);
    (error.is_some() || buttons.is_some()).then(|| {
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(6.))
            .children(error)
            .children(buttons)
            .into_any_element()
    })
}

fn note(scene: &Scene, text: impl Into<SharedString>) -> AnyElement {
    small(false)
        .text_color(scene.colors().quiet())
        .child(text.into())
        .into_any_element()
}

pub(super) fn reasoning(
    scene: &Scene,
    reasoning: &Reasoning,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let part = &scene.place.part;
    let live = reasoning.progress.is_live();
    let open = scene.keep.read(cx).is_open(part, live);
    let row = Row {
        title: reasoning.title.clone().unwrap_or("思考过程".into()),
        icon: IconName::Lightbulb,
        progress: &reasoning.progress,
        status: live.then(|| "正在思考".into()),
        preview: None,
        meta: reasoning.meta.clone(),
        open,
    };
    let row = row.draw(scene, window, cx);
    let details = open.then(|| {
        if reasoning.text.is_empty() {
            return note(
                scene,
                if live {
                    "正在思考…"
                } else {
                    "暂无可展示的详情"
                },
            );
        }
        let text = small(true)
            .text_color(scene.colors().third())
            .child(selectable(scene, "reasoning", &reasoning.text));
        if !live {
            return text.into_any_element();
        }
        let scroll = scene.keep.update(cx, |keep, _| keep.scroll(part));
        // Measured before this text was added, so a reader who scrolled up stays there.
        if -scroll.offset().y >= scroll.max_offset().y - px(2.) {
            scroll.scroll_to_bottom();
        }
        div()
            .id(scene.id("live"))
            .max_h(px(LIVE))
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .child(text)
            .into_any_element()
    });
    fold(row, details, outside(scene, &reasoning.progress, &[]))
}

fn code(
    scene: &Scene,
    name: &'static str,
    label: &'static str,
    code: &Code,
    copy: bool,
) -> AnyElement {
    let colors = scene.colors();
    let source: SharedString = match code.text.len() > 64 * 1024 {
        // Nobody reads more here, and coloring it would be felt.
        true => {
            let end = code.text.floor_char_boundary(64 * 1024);
            format!("{}\n…", &code.text[..end]).into()
        }
        false => code.text.clone(),
    };
    let copy = copy.then(|| CopyButton {
        ui: scene.ui,
        id: scene.id(&format!("{name}-copy")).into(),
        label: "复制".into(),
        text: code.text.clone(),
    });
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            small(false)
                .min_h(px(24.))
                .flex()
                .items_center()
                .justify_between()
                .text_color(colors.quiet())
                .child(label)
                .children(copy),
        )
        .child(
            div()
                .id(scene.id(name))
                .w_full()
                .max_h(px(CODE))
                .overflow_y_scroll()
                .px(px(12.))
                .py(px(8.))
                .rounded(px(6.))
                .bg(colors.bubble())
                .child(
                    scene
                        .ui
                        .code_block(scene.id(&format!("{name}-code")), &code.language, source)
                        .bare(),
                ),
        )
        .into_any_element()
}

pub(super) fn tool(scene: &Scene, tool: &Tool, window: &mut Window, cx: &mut App) -> AnyElement {
    let open = scene.keep.read(cx).is_open(&scene.place.part, tool.open);
    let row = Row {
        title: tool.title.clone(),
        icon: tool.icon.unwrap_or(IconName::Terminal),
        progress: &tool.progress,
        status: None,
        preview: tool.preview.clone(),
        meta: tool.meta.clone(),
        open,
    };
    let row = row.draw(scene, window, cx);
    let details = open.then(|| {
        if tool.input.is_none() && tool.output.is_none() {
            return note(scene, "暂无可展示的详情");
        }
        let input = tool.input.as_ref();
        let output = tool.output.as_ref();
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .children(input.map(|input| code(scene, "input", "输入", input, true)))
            .children(
                output.map(|output| code(scene, "output", "输出", output, tool.cut.is_none())),
            )
            .children(tool.cut.clone().map(|text| note(scene, text)))
            .into_any_element()
    });
    fold(row, details, outside(scene, &tool.progress, &tool.actions))
}

pub(super) fn process(
    scene: &Scene,
    process: &Process,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let open = scene.keep.read(cx).is_open(&scene.place.part, process.open);
    let row = Row {
        title: process.title.clone(),
        icon: process.icon.unwrap_or(IconName::ListTree),
        progress: &process.progress,
        status: None,
        preview: process.preview.clone(),
        meta: process.meta.clone(),
        open,
    };
    let row = row.draw(scene, window, cx);
    let details = open.then(|| {
        div()
            .ml(px(7.))
            .pl(px(15.))
            .border_l_1()
            .border_color(scene.colors().hairline())
            .child(parts(scene, &process.steps, false, window, cx))
            .into_any_element()
    });
    fold(row, details, outside(scene, &process.progress, &[]))
}
