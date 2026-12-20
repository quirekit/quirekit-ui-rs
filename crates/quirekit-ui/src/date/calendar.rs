//! The month on view, the chosen days and the day the keyboard stands on.
use std::rc::Rc;

use gpui_kit::{Context, EventEmitter, FocusHandle, KeyDownEvent};
use jiff::{
    ZonedDateTime,
    civil::{Date, Weekday},
};

use super::month::{View, month, travel};

/// Says whether a day can be chosen.
pub(super) type Allow = Rc<dyn Fn(Date) -> bool>;

/// Reports the chosen day, or both ends of a range once the second is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarEvent {
    /// One day.
    Picked(Date),
    /// The first and the last day.
    Ranged(Date, Date),
}

/// The month on view and the chosen days. The host keeps the entity.
pub struct CalendarState {
    pub(super) focus: FocusHandle,
    pub(super) view: View,
    /// The first day of the first month on view.
    pub(super) shown: Date,
    pub(super) range: bool,
    pub(super) from: Option<Date>,
    pub(super) to: Option<Date>,
    /// The day the keyboard stands on.
    pub(super) cursor: Option<Date>,
    /// The day under the pointer, which previews the end of a range.
    pub(super) hover: Option<Date>,
    /// The first day of a range was chosen and the second was not.
    pub(super) begun: bool,
    start: Option<Weekday>,
    allow: Option<Allow>,
}

impl EventEmitter<CalendarEvent> for CalendarState {}

impl CalendarState {
    /// One day at a time.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle().tab_stop(true),
            view: View::Days,
            shown: today().first_of_month(),
            range: false,
            from: None,
            to: None,
            cursor: None,
            hover: None,
            begun: false,
            start: None,
            allow: None,
        }
    }

    /// Two months side by side, and the days between two choices.
    pub fn range(cx: &mut Context<Self>) -> Self {
        Self {
            range: true,
            ..Self::new(cx)
        }
    }

    /// The first column. The language decides it unless the host does.
    pub fn week_start(mut self, day: Weekday) -> Self {
        self.start = Some(day);
        self
    }

    pub(super) fn first(&self) -> Weekday {
        self.start
            .unwrap_or_else(|| crate::locale().date.week_start)
    }

    /// Days that `allow` refuses stay visible and cannot be chosen.
    pub fn allow(mut self, allow: impl Fn(Date) -> bool + 'static) -> Self {
        self.allow = Some(Rc::new(allow));
        self
    }

    /// The chosen day, or the start of the range.
    pub fn date(&self) -> Option<Date> {
        self.from
    }

    /// Both ends of the range.
    pub fn span(&self) -> (Option<Date>, Option<Date>) {
        (self.from, self.to)
    }

    /// Chooses days without reporting them, and turns to their month.
    pub fn select(&mut self, from: Option<Date>, to: Option<Date>, cx: &mut Context<Self>) {
        self.from = from;
        self.to = to.filter(|_| self.range);
        self.cursor = None;
        self.hover = None;
        self.begun = false;
        self.view = View::Days;
        self.shown = from.unwrap_or_else(today).first_of_month();
        cx.notify();
    }

    /// Drops a start without an end, so that the next choice is a new start.
    pub(super) fn ask_start(&mut self) {
        if self.range && self.to.is_none() {
            self.from = None;
        }
    }

    /// Keeps the start, so that the next choice is the end.
    pub(super) fn ask_end(&mut self) {
        if self.from.is_some()
            && let Some(to) = self.to.take()
            && !self.shows(to)
        {
            self.shown = month(to, 1 - self.months());
        }
    }

    pub(super) fn set_allow(&mut self, allow: Allow) {
        self.allow = Some(allow);
    }

    pub(super) fn months(&self) -> i32 {
        if self.range { 2 } else { 1 }
    }

    pub(super) fn allows(&self, day: Date) -> bool {
        self.allow.as_ref().is_none_or(|allow| allow(day))
    }

    /// Whether a month is on view.
    fn shows(&self, day: Date) -> bool {
        (0..self.months()).any(|at| month(self.shown, at) == day.first_of_month())
    }

    /// The day the keyboard starts from: where it was, the choice, today, or the first day.
    pub(super) fn standing(&self) -> Date {
        [self.cursor, self.from, Some(today())]
            .into_iter()
            .flatten()
            .find(|&day| self.shows(day))
            .unwrap_or(self.shown)
    }

    pub(super) fn pick(&mut self, day: Date, cx: &mut Context<Self>) {
        if !self.allows(day) {
            return;
        }
        self.cursor = Some(day);
        match (self.range, self.from, self.to) {
            (false, ..) => {
                self.from = Some(day);
                self.shown = day.first_of_month();
                cx.emit(CalendarEvent::Picked(day));
            }
            (true, Some(from), None) => {
                let (from, to) = (from.min(day), from.max(day));
                (self.from, self.to) = (Some(from), Some(to));
                self.begun = false;
                cx.emit(CalendarEvent::Ranged(from, to));
            }
            _ => {
                (self.from, self.to) = (Some(day), None);
                self.begun = true;
            }
        }
        cx.notify();
    }

    /// Opens the days of a month, or the months of a year.
    pub(super) fn enter(&mut self, period: Date, cx: &mut Context<Self>) {
        self.shown = period.first_of_month();
        self.cursor = Some(period);
        self.view = match self.view {
            View::Years => View::Months,
            _ => View::Days,
        };
        cx.notify();
    }

    pub(super) fn turn(&mut self, forward: bool, cx: &mut Context<Self>) {
        let months = match self.view {
            View::Days => 1,
            View::Months => 12,
            View::Years => 120,
        };
        self.shown = month(self.shown, if forward { months } else { -months });
        self.cursor = None;
        cx.notify();
    }

    pub(super) fn key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let keys = event.keystroke.modifiers;
        if keys.control || keys.alt || keys.platform {
            return false;
        }
        let from = self.standing();
        let key = event.keystroke.key.as_str();
        if matches!(key, "enter" | "space") {
            match self.view {
                View::Days => self.pick(from, cx),
                _ => self.enter(from, cx),
            }
            return true;
        }
        let Some(day) = travel(from, self.view, key, keys.shift, self.first()) else {
            return false;
        };
        self.cursor = Some(day);
        if !self.shows(day) {
            let later = day > self.shown;
            let back = if later { 1 - self.months() } else { 0 };
            self.shown = month(day, back);
        }
        cx.notify();
        true
    }

    /// The ends of the range, with the day under the pointer standing in for the second.
    pub(super) fn stretch(&self) -> Option<(Date, Date)> {
        let from = self.from.filter(|_| self.range)?;
        let to = self.to.or(self.hover)?;
        Some((from.min(to), from.max(to)))
    }
}

pub(super) fn today() -> Date {
    ZonedDateTime::now().date()
}
