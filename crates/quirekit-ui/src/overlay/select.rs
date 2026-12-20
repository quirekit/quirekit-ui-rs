use super::{GAP, appear, menu::measure, step};
use crate::IconName;
use crate::{Choice, Controls, Tone};
use gpui_kit::{
    App, Bounds, ElementId, FocusHandle, Pixels, Role, ScrollHandle, SharedString, TestSupportExt,
    Window,
    base::{
        self, A11yDisabledExt, DeferredPopover, GlobalState, Popup,
        actions::{SelectDown, SelectUp},
        motion::transition,
    },
    component::{Icon, Sizable},
    div,
    prelude::*,
    px, radians,
};
use std::{cell::Cell, f32::consts::PI, rc::Rc};

type Change = Rc<dyn Fn(usize, &mut Window, &mut App)>;

struct Row {
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    disabled: bool,
}

/// One required value out of a list that would take too much room as segments.
/// Its edge and face mark it as a field in every place, toolbars included.
#[derive(IntoElement)]
pub struct Select {
    ui: Controls,
    id: ElementId,
    label: SharedString,
    rows: Vec<Row>,
    current: Option<usize>,
    change: Change,
    placeholder: SharedString,
    unlisted: Option<SharedString>,
    disabled: bool,
    width: Option<f32>,
    read_only: bool,
    invalid: bool,
    opened: Option<Rc<Cell<bool>>>,
}

struct SelectState {
    open: bool,
    active: Option<usize>,
    trigger: Bounds<Pixels>,
    focus: FocusHandle,
    list: FocusHandle,
    scroll: ScrollHandle,
    /// An enclosing popover stays open while this list is open.
    nested: Option<DeferredPopover>,
}

impl SelectState {
    fn show(&mut self, open: bool, current: Option<usize>, cx: &mut App) {
        self.open = open;
        self.active = current.filter(|_| open);
        self.nested = open.then(|| GlobalState::register_deferred_popover(cx));
        if let Some(row) = self.active {
            self.scroll.scroll_to_item(row);
        }
    }
}

impl Controls {
    /// The host keeps the value. An unknown value shows the placeholder.
    pub fn select<T: PartialEq + 'static>(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        choices: impl IntoIterator<Item = Choice<T>>,
        current: &T,
        change: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> Select {
        let mut rows = Vec::new();
        let mut values = Vec::new();
        for choice in choices {
            rows.push(Row {
                id: choice.id,
                label: choice.label,
                icon: choice.icon,
                disabled: choice.disabled,
            });
            values.push(choice.value);
        }
        Select {
            ui: self,
            id: id.into(),
            label: label.into(),
            rows,
            current: values.iter().position(|value| value == current),
            change: Rc::new(move |row, window, cx| change(&values[row], window, cx)),
            placeholder: crate::locale().common.placeholder.into(),
            unlisted: None,
            disabled: false,
            width: None,
            read_only: false,
            invalid: false,
            opened: None,
        }
    }
}

impl Select {
    /// The name of a current value that is not among the choices.
    #[doc(hidden)]
    pub fn unlisted(mut self, name: Option<impl Into<SharedString>>) -> Self {
        self.unlisted = name.map(Into::into);
        self
    }

    /// Shown while nothing is chosen.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// Show it as unavailable and ignore input.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Fix the trigger width so a toolbar does not shift with the value.
    /// Without it the trigger fills its container.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Keep the value readable without opening the list.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Mark a value that cannot be used.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Keep `opened` at whether the list shows, for a panel around it that
    /// closes on presses outside.
    pub(crate) fn report_open(mut self, opened: Rc<Cell<bool>>) -> Self {
        self.opened = Some(opened);
        self
    }
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            ui,
            id,
            label,
            rows,
            current,
            change,
            disabled,
            ..
        } = self;
        let colors = ui.colors;
        let state = window.use_keyed_state((id.clone(), "select"), cx, |_, cx| SelectState {
            open: false,
            active: None,
            trigger: Bounds::default(),
            focus: cx.focus_handle(),
            list: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            nested: None,
        });
        let still = disabled || self.read_only;
        if still && state.read(cx).open {
            state.update(cx, |state, cx| state.show(false, None, cx));
        }
        let open = state.read(cx).open;
        if let Some(opened) = &self.opened {
            opened.set(open);
        }
        let active = state.read(cx).active.filter(|&row| row < rows.len());
        let (focus, list_focus, scroll, anchor) = {
            let state = state.read(cx);
            (
                state.focus.clone(),
                state.list.clone(),
                state.scroll.clone(),
                state.trigger,
            )
        };
        let set_open = {
            let state = state.clone();
            Rc::new(move |open: bool, window: &mut Window, cx: &mut App| {
                let target = state.update(cx, |state, cx| {
                    state.show(open, current, cx);
                    cx.notify();
                    if open { &state.list } else { &state.focus }.clone()
                });
                // The base control focuses the list again after it reports a choice.
                let state = state.downgrade();
                window.defer(cx, move |window, cx| {
                    if state
                        .upgrade()
                        .is_some_and(|state| state.read(cx).open == open)
                    {
                        target.focus(window, cx);
                    }
                });
            })
        };
        let choose = {
            let set_open = set_open.clone();
            Rc::new(move |row: usize, window: &mut Window, cx: &mut App| {
                set_open(false, window, cx);
                if current != Some(row) {
                    change(row, window, cx);
                }
            })
        };
        let enabled = Rc::new(rows.iter().map(|row| !row.disabled).collect::<Vec<_>>());
        let advance = {
            let (state, enabled) = (state.clone(), enabled.clone());
            move |forward: bool, edge: bool, cx: &mut App| {
                state.update(cx, |state, cx| {
                    let from = state.active.filter(|_| !edge);
                    if let Some(row) = step(&enabled, from, forward) {
                        state.active = Some(row);
                        state.scroll.scroll_to_item(row);
                        cx.notify();
                    }
                });
            }
        };

        let value = current.map(|row| rows[row].label.clone()).or(self.unlisted);
        let turn = transition(
            (id.clone(), "arrow"),
            if open { 1f32 } else { 0. },
            crate::motion::transition(crate::motion::FEEDBACK),
            window,
            cx,
        );
        let ink = if disabled {
            colors.choice.disabled_text
        } else if value.is_some() {
            colors.text
        } else {
            colors.muted
        };
        let focused = focus.is_focused(window) && window.last_input_was_keyboard();
        let face = if disabled {
            colors.choice.disabled_surface
        } else {
            colors.choice.page
        };
        let edge = if self.invalid {
            colors.tone(Tone::Danger).edge
        } else if disabled {
            colors.choice.disabled_edge
        } else if focused {
            colors.accent
        } else if open {
            colors.choice.strong
        } else {
            colors.outline
        };
        let trigger = div()
            .id("trigger")
            .test_support()
            .relative()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(6.))
            .w_full()
            .h(ui.height())
            .pl(ui.inset())
            .pr(px(if ui.touch { 10. } else { 4. }))
            .rounded(ui.radius())
            .bg(face)
            .text_size(ui.font_size())
            .text_color(ink)
            .when(disabled, |s| s.cursor_not_allowed())
            .border_1()
            .border_color(edge)
            .when(!still, |s| {
                let set_open = set_open.clone();
                s.cursor_pointer()
                    .hover(move |s| s.bg(if open { face } else { colors.overlay_hover }))
                    .on_click(move |_, window, cx| set_open(!open, window, cx))
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .min_w_0()
                    .children(
                        current
                            .and_then(|row| rows[row].icon)
                            .map(|icon| Icon::new(icon).with_size(px(16.)).flex_none()),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .child(value.clone().unwrap_or(self.placeholder)),
                    ),
            )
            .child(
                Icon::new(IconName::ChevronDown)
                    .with_size(px(16.))
                    .flex_none()
                    .text_color(if disabled { ink } else { colors.aside() })
                    .rotate(radians(PI * turn)),
            )
            .child(measure({
                let state = state.clone();
                move |bounds, cx| state.update(cx, |state, _| state.trigger = bounds)
            }));

        let popup = Popup::new((id.clone(), "popup"), trigger)
            .offset(px(GAP))
            .w_full();
        let popup = if open {
            let options = rows.into_iter().enumerate().map(|(index, row)| {
                let selected = current == Some(index);
                let state = state.clone();
                let choose = choose.clone();
                let option = div()
                    .id(row.id)
                    .test_support()
                    .role(Role::ListBoxOption)
                    .aria_label(row.label.clone())
                    .aria_selected(selected)
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_between()
                    .gap(px(16.))
                    .h(ui.height())
                    .px(px(8.))
                    .rounded(px(4.))
                    .when(active == Some(index), |s| {
                        s.bg(colors.overlay_hover).aria_active_descendant()
                    })
                    .when(selected, |s| s.text_color(colors.accent))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .min_w_0()
                            .children(
                                row.icon
                                    .map(|icon| Icon::new(icon).with_size(px(16.)).flex_none()),
                            )
                            .child(div().min_w_0().truncate().child(row.label)),
                    )
                    .child(div().flex_none().size(px(16.)).when(selected, |s| {
                        s.child(
                            Icon::new(IconName::Check)
                                .with_size(px(16.))
                                .text_color(colors.accent),
                        )
                    }));
                if row.disabled {
                    return option
                        .text_color(colors.choice.disabled_text)
                        .cursor_not_allowed()
                        .a11y_disabled(true)
                        .into_any_element();
                }
                option
                    .cursor_pointer()
                    .on_hover(move |&inside, window, cx| {
                        if inside && !window.last_input_was_keyboard() {
                            state.update(cx, |state, cx| {
                                state.active = Some(index);
                                cx.notify();
                            });
                        }
                    })
                    .on_click(move |_, window, cx| choose(index, window, cx))
                    .into_any_element()
            });
            let list = ui
                .overlay()
                .id("options")
                .test_support()
                .role(Role::ListBox)
                .aria_label(label.clone())
                .track_focus(&list_focus)
                .min_w(anchor.size.width)
                .max_w(px(320.))
                .child(
                    div()
                        .id("scroll")
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .p(px(4.))
                        .max_h(px(248.))
                        .overflow_y_scroll()
                        .track_scroll(&scroll)
                        .children(options),
                )
                .on_mouse_down_out({
                    let (state, set_open) = (state.clone(), set_open.clone());
                    move |event, window, cx| {
                        // The trigger toggles itself. Closing here would reopen it on release.
                        if !state.read(cx).trigger.contains(&event.position) {
                            set_open(false, window, cx);
                        }
                    }
                });
            popup.content(appear(list, "options-enter", cx))
        } else {
            popup
        };
        let select = base::Select::new(id)
            .open(open)
            .disabled(still)
            .focus_handle(&focus)
            .content_focus_handle(&list_focus)
            .accessibility_label(label)
            .accessibility_value(value.unwrap_or_default())
            .on_open_change({
                let set_open = set_open.clone();
                move |open, window, cx| set_open(open, window, cx)
            })
            .on_confirm({
                let (state, choose) = (state.clone(), choose.clone());
                move |window, cx| {
                    if let Some(row) = state.read(cx).active {
                        choose(row, window, cx);
                    }
                }
            })
            .map(|s| match self.width {
                Some(width) => s.w(px(width)),
                None => s.w_full(),
            })
            .child(popup);
        let (down, home) = (advance.clone(), advance.clone());
        // The list opens on the current value. Later arrow keys move from there.
        div()
            .when(self.width.is_none(), |s| s.w_full())
            .when(self.width.is_some(), |s| s.flex_none())
            .when(open, |s| {
                s.on_action(move |_: &SelectUp, _, cx| advance(false, false, cx))
                    .on_action(move |_: &SelectDown, _, cx| down(true, false, cx))
                    .on_key_down(move |event, _, cx| match event.keystroke.key.as_str() {
                        "home" => home(true, true, cx),
                        "end" => home(false, true, cx),
                        _ => {}
                    })
            })
            .child(select)
    }
}
