//! Draws the days, months and years of a calendar.
use gpui_kit::{
    AnyElement, App, Entity, Pixels, Role, SharedString, TestSupportExt, Window,
    base::A11yDisabledExt,
    component::{Icon, Sizable},
    div,
    prelude::*,
    px,
};
use jiff::civil::Date;

use super::{
    calendar::{CalendarState, today},
    month::{View, decade, month, weeks},
};
use crate::{Controls, IconName, Tone};

fn month_name(day: Date) -> SharedString {
    (crate::locale().date.year_month)(day.year(), day.month()).into()
}

/// A calendar that stays in the page, or inside a panel of the host.
#[derive(IntoElement)]
pub struct Calendar {
    ui: Controls,
    state: Entity<CalendarState>,
    bare: bool,
    tight: bool,
}

impl Controls {
    /// A calendar that stays in the page. Subscribe to the state for choices.
    pub fn calendar(self, state: &Entity<CalendarState>) -> Calendar {
        Calendar {
            ui: self,
            state: state.clone(),
            bare: false,
            tight: false,
        }
    }
}

impl Calendar {
    setters! {
        /// Leave out the surface, for a calendar in a panel that has one.
        flag bare;
        /// Leave out the space below the heading, so that the rows line up with
        /// the columns of a clock.
        flag tight;
    }
}

impl RenderOnce for Calendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (ui, state) = (self.ui, self.state);
        let grid = Grid::new(ui, &state, window, cx);
        let body = match grid.state(cx).view {
            View::Days => grid.days(cx),
            view => grid.periods(view, cx),
        };
        let focus = grid.state(cx).focus.clone();
        let heading = grid.heading(cx);
        let frame = if self.bare {
            div()
        } else {
            ui.overlay().p(px(8.))
        };
        frame
            .id("calendar")
            .test_support()
            .flex_none()
            .flex()
            .flex_col()
            .when(!self.tight, |s| s.gap(px(6.)))
            .text_size(px(14.))
            .line_height(px(22.))
            .text_color(ui.colors.text)
            .role(Role::Group)
            .aria_label(crate::locale().date.calendar)
            .track_focus(&focus)
            .on_key_down(move |event, window, cx| {
                if state.update(cx, |state, cx| state.key(event, cx)) {
                    window.prevent_default();
                    cx.stop_propagation();
                }
            })
            .child(heading)
            .child(body)
    }
}

/// Everything the cells of one drawing share.
struct Grid<'a> {
    ui: Controls,
    state: &'a Entity<CalendarState>,
    cell: Pixels,
    /// Where to draw the keyboard mark.
    cursor: Option<Date>,
}

impl<'a> Grid<'a> {
    fn new(ui: Controls, state: &'a Entity<CalendarState>, window: &Window, cx: &App) -> Self {
        let now = state.read(cx);
        let typing = now.focus.is_focused(window) && window.last_input_was_keyboard();
        Self {
            ui,
            state,
            cell: px(if ui.touch { 44. } else { 32. }),
            cursor: typing.then(|| now.standing()),
        }
    }

    fn state<'b>(&self, cx: &'b App) -> &'b CalendarState {
        self.state.read(cx)
    }

    fn heading(&self, cx: &App) -> AnyElement {
        let now = self.state(cx);
        let text: SharedString = match now.view {
            View::Days if now.range => format!(
                "{} - {}",
                month_name(now.shown),
                month_name(month(now.shown, 1))
            )
            .into(),
            View::Days => month_name(now.shown),
            View::Months => (crate::locale().date.year)(now.shown.year()).into(),
            View::Years => {
                let first = decade(now.shown);
                format!("{first} - {}", first + 9).into()
            }
        };
        let hover = self.ui.colors.overlay_hover;
        let step = |id: &'static str, label: &'static str, icon, forward: bool| {
            let state = self.state.clone();
            div()
                .id(id)
                .test_support()
                .role(Role::Button)
                .aria_label(label)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(self.cell)
                .rounded(px(4.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .on_click(move |_, _, cx| state.update(cx, |state, cx| state.turn(forward, cx)))
                .child(Icon::new(icon).with_size(px(16.)))
        };
        let top = now.view == View::Years;
        let state = self.state.clone();
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(step(
                "previous",
                crate::locale().date.previous,
                IconName::ChevronLeft,
                false,
            ))
            .child(
                div()
                    .id("heading")
                    .test_support()
                    .role(Role::Button)
                    .aria_label(text.clone())
                    .flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .h(self.cell)
                    .rounded(px(4.))
                    .font_weight(crate::MEDIUM)
                    .when(!top, |s| {
                        s.cursor_pointer()
                            .hover(move |s| s.bg(hover))
                            .on_click(move |_, _, cx| {
                                state.update(cx, |state, cx| {
                                    state.view = match state.view {
                                        View::Days => View::Months,
                                        _ => View::Years,
                                    };
                                    state.cursor = None;
                                    cx.notify();
                                });
                            })
                    })
                    .child(text),
            )
            .child(step(
                "next",
                crate::locale().date.next,
                IconName::ChevronRight,
                true,
            ))
            .into_any_element()
    }

    fn days(&self, cx: &App) -> AnyElement {
        let now = self.state(cx);
        let names = crate::locale().date.weekdays;
        let first = usize::from(now.first().to_monday_zero_offset().unsigned_abs());
        let months = (0..now.months()).map(|at| {
            let shown = month(now.shown, at);
            let weekdays = (0..7).map(|day| {
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(self.cell)
                    .child(names[(first + day) % 7])
            });
            let days = weeks(shown, now.first());
            div()
                .w(self.cell * 7.)
                .when(now.range, |s| {
                    s.child(
                        div()
                            .py(px(6.))
                            .text_center()
                            .text_color(self.ui.colors.menu_ink())
                            .child(month_name(shown)),
                    )
                })
                .child(
                    div()
                        .flex()
                        .text_size(px(12.))
                        .text_color(self.ui.colors.menu_ink())
                        .children(weekdays),
                )
                .children(days.chunks(7).map(|week| {
                    div()
                        .flex()
                        .h(self.cell)
                        .children(week.iter().map(|&day| self.day(day, shown, now)))
                }))
        });
        div()
            .flex()
            .gap(px(16.))
            .children(months)
            .into_any_element()
    }

    fn day(&self, day: Date, shown: Date, now: &CalendarState) -> AnyElement {
        let outside = day.first_of_month() != shown;
        if outside && now.range {
            return div().size(self.cell).into_any_element();
        }
        let colors = self.ui.colors;
        let tone = colors.tone(Tone::Primary);
        let allowed = now.allows(day);
        let span = now.stretch();
        let first = now.from == Some(day) || span.is_some_and(|(from, _)| from == day);
        let last = now.to == Some(day) || span.is_some_and(|(_, to)| to == day);
        let chosen = now.from == Some(day) || now.to == Some(day);
        let within = span.is_some_and(|(from, to)| from < to && (from..=to).contains(&day));
        let band = if now.to.is_some() {
            tone.soft_hover
        } else {
            tone.soft
        };
        let ink = if chosen {
            tone.on_solid
        } else if !allowed {
            colors.choice.disabled_text
        } else if outside {
            colors.aside()
        } else {
            colors.text
        };
        let dot = if chosen || !allowed { ink } else { tone.text };
        let half = self.cell / 2.;
        let state = self.state.clone();
        let pointed = self.state.clone();
        let range = now.range;
        div()
            .relative()
            .size(self.cell)
            .when(within, |s| {
                s.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(if first { half } else { px(0.) })
                        .right(if last { half } else { px(0.) })
                        .bg(band),
                )
            })
            .child(
                div()
                    .id(SharedString::from(day.to_string()))
                    .test_support()
                    .role(Role::Button)
                    .aria_label((crate::locale().date.day)(day.month(), day.day()))
                    .aria_selected(chosen)
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size_full()
                    .rounded(px(4.))
                    .text_color(ink)
                    .when(chosen, |s| s.bg(tone.solid))
                    .when(self.cursor == Some(day) && !outside, |s| {
                        s.shadow(if chosen {
                            colors.ring()
                        } else {
                            colors.inner_ring()
                        })
                    })
                    .map(|s| {
                        if !allowed {
                            return s.cursor_not_allowed();
                        }
                        s.cursor_pointer()
                            .when(!chosen && !within, |s| {
                                s.hover(move |s| s.bg(colors.overlay_hover))
                            })
                            .when(range, |s| {
                                s.on_hover(move |&inside, _, cx| {
                                    pointed.update(cx, |state, cx| {
                                        if inside {
                                            state.hover = Some(day);
                                        } else if state.hover == Some(day) {
                                            state.hover = None;
                                        }
                                        cx.notify();
                                    });
                                })
                            })
                            .on_click(move |_, _, cx| {
                                state.update(cx, |state, cx| state.pick(day, cx));
                            })
                    })
                    .child(day.day().to_string())
                    .when(day == today(), |s| {
                        s.child(
                            div()
                                .absolute()
                                .left(half - px(2.))
                                .top(half + px(8.))
                                .size(px(4.))
                                .rounded_full()
                                .bg(dot),
                        )
                    })
                    .a11y_disabled(!allowed),
            )
            .into_any_element()
    }

    /// The months of a year, or the years of a decade.
    fn periods(&self, view: View, cx: &App) -> AnyElement {
        let now = self.state(cx);
        let colors = self.ui.colors;
        let tone = colors.tone(Tone::Primary);
        let same = |a: Date, b: Date| match view {
            View::Years => a.year() == b.year(),
            _ => a.first_of_month() == b.first_of_month(),
        };
        let first = match view {
            View::Years => Date::new(decade(now.shown), 1, 1),
            _ => Date::new(now.shown.year(), 1, 1),
        }
        .unwrap_or(now.shown);
        let (count, months) = match view {
            View::Years => (10, 12),
            _ => (12, 1),
        };
        let cells = (0..count).map(|at| {
            let period = month(first, at * months);
            let chosen = now.from.is_some_and(|day| same(day, period));
            let marked = self.cursor.is_some_and(|day| same(day, period));
            let state = self.state.clone();
            let text = match view {
                View::Years => (crate::locale().date.year)(period.year()),
                _ => (crate::locale().date.month)(period.month()),
            };
            div()
                .flex()
                .items_center()
                .w(self.cell * 7. / 3.)
                .h(self.cell * 7. / 4.)
                .child(
                    div()
                        .id(("period", at.unsigned_abs() as usize))
                        .test_support()
                        .role(Role::Button)
                        .aria_label(text.clone())
                        .aria_selected(chosen)
                        .flex()
                        .items_center()
                        .justify_center()
                        .w_full()
                        .h(self.cell)
                        .rounded(px(4.))
                        .cursor_pointer()
                        .map(|s| {
                            if chosen {
                                s.bg(tone.solid).text_color(tone.on_solid)
                            } else {
                                s.hover(move |s| s.bg(colors.overlay_hover))
                            }
                        })
                        .when(marked, |s| {
                            s.shadow(if chosen {
                                colors.ring()
                            } else {
                                colors.inner_ring()
                            })
                        })
                        .on_click(move |_, _, cx| {
                            state.update(cx, |state, cx| state.enter(period, cx));
                        })
                        .child(text),
                )
        });
        let width = self.cell * 7.;
        div()
            .flex()
            .justify_center()
            .h(width)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .content_start()
                    .w(width)
                    .children(cells),
            )
            .into_any_element()
    }
}
