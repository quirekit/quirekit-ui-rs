//! Text to try selecting with a finger on: every character has a cell of its
//! own, so the ends are easy to find.
use super::*;
use crate::words::{fill, is_english, t};
use gpui_kit::{Bounds, Point, Render, TestSupportExt, canvas};
use quirekit_ui::{
    CaretLine, Colors, Controls, GestureEvent, HandleEnd, HandleEvent, Nudge, SelectionEnd,
    SelectionShape, selection_gesture,
};

const COLUMNS: usize = 8;
const CELL: f32 = 28.;
const LINE: f32 = 40.;

/// Fits two lines of `COLUMNS` characters in either language.
fn content() -> &'static str {
    if is_english() {
        "Morning at sea."
    } else {
        "清晨的河道很安静，适合慢慢走。"
    }
}

pub struct Selecting {
    /// Counted in characters. They are equal for a caret.
    anchor: usize,
    focus: usize,
    /// Whether a caret was held and is being dragged into a range.
    extending: bool,
    /// Whether a long press on the text is selecting.
    selecting: bool,
    /// Whether anything is selected yet.
    active: bool,
    bounds: Bounds<Pixels>,
    note: SharedString,
}

impl Selecting {
    pub fn new(selected: bool) -> Self {
        Self {
            anchor: 3,
            focus: 5,
            extending: false,
            selecting: false,
            active: selected,
            bounds: Bounds::default(),
            note: if selected {
                t("拖动手柄调整选区")
            } else {
                t("按住文字开始选择")
            }
            .into(),
        }
    }

    fn count() -> usize {
        content().chars().count()
    }

    /// The place between two characters nearest to a point of the window.
    fn near(&self, point: Point<Pixels>) -> usize {
        let local = point - self.bounds.origin;
        let row = (f32::from(local.y) / LINE).floor().clamp(0., 1.) as usize;
        let column = (f32::from(local.x) / CELL)
            .round()
            .clamp(0., COLUMNS as f32) as usize;
        (row * COLUMNS + column).min(Self::count())
    }

    fn line(at: usize) -> Option<CaretLine> {
        let row = (at / COLUMNS).min(1);
        Some(CaretLine {
            x: (at - row * COLUMNS) as f32 * CELL,
            y: row as f32 * LINE + 8.,
            height: 24.,
        })
    }

    fn shape(&self) -> SelectionShape {
        if !self.active {
            return SelectionShape::Caret(None);
        }
        if self.anchor == self.focus {
            return SelectionShape::Caret(Self::line(self.focus));
        }
        SelectionShape::Range {
            anchor: Self::line(self.anchor),
            focus: Self::line(self.focus),
            backward: self.focus < self.anchor,
        }
    }

    fn handle(&mut self, event: &HandleEvent) {
        match *event {
            HandleEvent::DragStart(_) => {}
            HandleEvent::Held(_) => {
                self.extending = true;
                self.note = t("按住了光标，拖动即可选择").into();
            }
            HandleEvent::Drag(drag) => {
                let to = self.near(drag.point);
                match drag.end {
                    SelectionEnd::Anchor => self.anchor = to,
                    SelectionEnd::Focus => self.focus = to,
                    SelectionEnd::Caret if self.extending => self.focus = to,
                    SelectionEnd::Caret => (self.anchor, self.focus) = (to, to),
                }
            }
            HandleEvent::DragEnd(_, how) => {
                self.extending = false;
                self.note = match how {
                    HandleEnd::Released => self.selected(),
                    HandleEnd::LongPress => t("长按了光标，可以在这里显示菜单").into(),
                    HandleEnd::Cancelled => t("已取消，保留当前选区").into(),
                };
            }
            HandleEvent::Nudge { end, to, far } => {
                let step = if far { 3 } else { 1 };
                let by = match to {
                    Nudge::Left => -step,
                    Nudge::Right => step,
                    Nudge::Up => -(COLUMNS as isize),
                    Nudge::Down => COLUMNS as isize,
                };
                let moved = |at: usize| at.saturating_add_signed(by).min(Self::count());
                match end {
                    SelectionEnd::Anchor => self.anchor = moved(self.anchor),
                    SelectionEnd::Focus => self.focus = moved(self.focus),
                    SelectionEnd::Caret => {
                        self.focus = moved(self.focus);
                        self.anchor = self.focus;
                    }
                }
                self.note = self.selected();
            }
        }
    }

    fn gesture(&mut self, event: &GestureEvent) {
        match *event {
            GestureEvent::Held(at) => {
                let start = self.near(at.point).min(Self::count() - 1);
                (self.anchor, self.focus) = (start, start + 1);
                (self.active, self.selecting) = (true, true);
                self.note = t("按住了文字，拖动即可扩大").into();
            }
            GestureEvent::Start(_) => {}
            GestureEvent::Change(at) => self.focus = self.near(at.point),
            GestureEvent::LongPress(_) => {
                self.selecting = false;
                self.note = t("长按了文字，可以在这里显示菜单").into();
            }
            GestureEvent::Complete(_) => {
                self.selecting = false;
                self.note = self.selected();
            }
            GestureEvent::Cancel(_) => {
                self.selecting = false;
                self.note = t("已取消，保留当前选区").into();
            }
        }
    }

    fn selected(&self) -> SharedString {
        let (from, to) = (self.anchor.min(self.focus), self.anchor.max(self.focus));
        if from == to {
            return fill(t("光标在第 {} 个字后"), &[&from]).into();
        }
        let chosen: String = content().chars().skip(from).take(to - from).collect();
        fill(t("已选择“{}”"), &[&chosen]).into()
    }
}

impl Render for Selecting {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Controls::touch(Colors::current(cx));
        let colors = ui.colors();
        let chosen = self.anchor.min(self.focus)..self.anchor.max(self.focus);
        let cells = content().chars().enumerate().map(|(at, letter)| {
            let on = self.active && chosen.contains(&at);
            div()
                .w(px(CELL))
                .h(px(24.))
                .my(px(8.))
                .flex()
                .items_center()
                .justify_center()
                .when(on, |s| s.bg(colors.primary.opacity(0.2)))
                .child(letter.to_string())
        });
        let place = cx.entity();
        let words = div()
            .id("selecting-text")
            .test_support()
            .relative()
            .flex_none()
            .w(px(CELL * COLUMNS as f32))
            .h(px(LINE * 2.))
            .flex()
            .flex_wrap()
            .text_size(px(18.))
            .text_color(colors.text)
            .children(cells)
            .child(
                canvas(
                    move |bounds, _, cx| place.update(cx, |this, _| this.bounds = bounds),
                    |_, (), _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .child(
                selection_gesture(
                    "selecting-gesture",
                    cx.listener(|this, event, _, cx| {
                        this.gesture(event);
                        cx.notify();
                    }),
                )
                .mouse(),
            )
            .child(
                ui.selection_handles(
                    "selecting-handles",
                    self.shape(),
                    cx.listener(|this, event, _, cx| {
                        this.handle(event);
                        cx.notify();
                    }),
                )
                .selecting(self.selecting),
            );
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(28.))
            .py(px(28.))
            .child(words)
            .child(
                div()
                    .id("selecting-note")
                    .test_support()
                    .aria_label(self.note.clone())
                    .child(text(ui, self.note.clone())),
            )
    }
}

pub(super) static HANDLES: Sheet = Sheet {
    name: "SelectionHandles",
    signature: "ui.selection_handles(id, shape, on)",
    usage: "用于手指操作的正文。选区由宿主保存，手柄只报告拖到了哪里。",
    pointer: "拖动圆点调整一端，两端可以互相越过。按住光标下的圆点再拖动，从光标处开始选择。",
    keyboard: &[
        ("Tab", "聚焦各个手柄。"),
        ("方向键", "移动这一端；按住 Shift 移动得更远。"),
        ("Esc", "取消拖动，保留已有选区。"),
    ],
    sizes: "圆点 16，可以按的范围 44。竖线宽 2，高度由宿主给出。",
    parameters: &[
        ID,
        (
            "shape",
            "SelectionShape",
            "必填",
            "光标或选区两端的竖线，以所在元素的左上角为原点。看不见的一端传 None。",
        ),
        (
            "on",
            "&HandleEvent",
            "必填",
            "开始、移动、结束、长按光标和方向键。坐标以窗口为准。",
        ),
        (
            ".selecting",
            "bool",
            "false",
            "正在长按正文选择：两端显示括号，只留正在移动的手柄。",
        ),
        DISABLED,
    ],
    stories: |g, _, _| {
        vec![story(
            "调整选区",
            "拖动圆点，或用方向键移动。",
            "div().relative().child(text)\n    .child(ui.selection_handles(\"handles\", self.shape(), on_handle))",
            div()
                .flex()
                .justify_center()
                .child(g.samples.kit.selecting[0].clone()),
            |g, _, cx| {
                g.samples.kit.selecting[0].update(cx, |this, cx| {
                    *this = Selecting::new(true);
                    cx.notify();
                });
            },
        )]
    },
};

pub(super) static GESTURE: Sheet = Sheet {
    name: "SelectionGesture",
    signature: "selection_gesture(id, on)",
    usage: "用于手指长按正文后开始选择。点击和滚动照常，不必另外处理。",
    pointer: "按住约半秒后拖动即可选择；不拖动就松开时，可以显示操作菜单。",
    keyboard: &[("Esc", "取消选择，保留已有选区。")],
    sizes: "铺满所在元素，不画任何内容。按住期间允许移动 8。",
    parameters: &[
        ID,
        (
            "on",
            "&GestureEvent",
            "必填",
            "按住、开始、移动、完成、长按和取消。坐标以窗口为准。",
        ),
        (
            ".mouse",
            "—",
            "只用手指",
            "也接受按住鼠标左键，用于桌面预览。",
        ),
        (
            ".delay",
            "Duration",
            "450 毫秒",
            "鼠标需要按住多久。手指由系统判断。",
        ),
        (".tolerance", "f32", "8", "鼠标按住期间允许移动的距离。"),
        DISABLED,
    ],
    stories: |g, _, _| {
        vec![story(
            "长按选择",
            "这里也可以按住鼠标左键试用。",
            "div().relative().child(text)\n    .child(selection_gesture(\"gesture\", on_gesture).mouse())",
            div()
                .flex()
                .justify_center()
                .child(g.samples.kit.selecting[1].clone()),
            |g, _, cx| {
                g.samples.kit.selecting[1].update(cx, |this, cx| {
                    *this = Selecting::new(false);
                    cx.notify();
                });
            },
        )]
    },
};
