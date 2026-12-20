//! The value of a date field and the draft in its panel.
use std::rc::Rc;

use gpui_kit::{
    App, AppContext, Bounds, Context, Entity, EventEmitter, FocusHandle, Pixels, SharedString,
    Subscription, Window,
    base::{DeferredPopover, GlobalState},
};
use jiff::{
    ZonedDateTime,
    civil::{Date, DateTime},
};

use super::{
    calendar::{Allow, CalendarEvent, CalendarState},
    clock::Clock,
    value::{Draft, Format, Kind},
};

/// The person changed the value. Read it from the state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateFieldEvent;

/// A date, a time or both, or a range of them. The host keeps the entity.
pub struct DateFieldState {
    pub(super) format: Format,
    range: bool,
    /// The start and the end. A field without a range uses only the first.
    value: [Option<DateTime>; 2],
    pub(super) drafts: [Draft; 2],
    /// The end that the panel edits.
    pub(super) active: usize,
    /// One editor for both ends in turn, or one for each end.
    editors: Vec<Editor>,
    /// One for each end, or only the first without a range.
    pub(super) focus: [FocusHandle; 2],
    /// The end that takes the focus when the panel closes.
    side: usize,
    pub(super) open: bool,
    /// The field on screen. A press there does not close the panel.
    pub(super) bounds: Bounds<Pixels>,
    allow: Option<Allow>,
    /// An enclosing popover stays open while this panel is open.
    nested: Option<DeferredPopover>,
    _events: Vec<Subscription>,
}

/// What the panel shows for an end.
#[derive(Clone)]
pub(super) struct Editor {
    pub calendar: Entity<CalendarState>,
    pub clock: Clock,
}

impl EventEmitter<DateFieldEvent> for DateFieldState {}

impl DateFieldState {
    /// A field for a date.
    pub fn date(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::new(Kind::Date, window, cx)
    }

    /// A field for a time.
    pub fn time(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::new(Kind::Time, window, cx)
    }

    /// A field for a date with a time.
    pub fn date_time(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::new(Kind::DateTime, window, cx)
    }

    fn new(kind: Kind, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let format = Format {
            kind,
            seconds: false,
        };
        let mut state = Self {
            format,
            range: false,
            value: [None; 2],
            drafts: [Draft::default(); 2],
            active: 0,
            editors: Vec::new(),
            focus: std::array::from_fn(|_| cx.focus_handle().tab_index(0).tab_stop(true)),
            side: 0,
            open: false,
            bounds: Bounds::default(),
            allow: None,
            nested: None,
            _events: Vec::new(),
        };
        state.add_editor(CalendarState::new, window, cx);
        state
    }

    /// Ask for a start and an end.
    pub fn range(mut self, window: &mut Window, cx: &mut Context<Self>) -> Self {
        self.range = true;
        if self.format.kind == Kind::Date {
            self.editors.clear();
            self.add_editor(CalendarState::range, window, cx);
        }
        self
    }

    /// Show both ends of a range of dates and times side by side. Without this the
    /// panel edits one end after the other.
    pub fn dual(mut self, window: &mut Window, cx: &mut Context<Self>) -> Self {
        if self.is_moments() && self.editors.len() == 1 {
            self.add_editor(CalendarState::new, window, cx);
        }
        self
    }

    /// Ask for seconds too.
    pub fn seconds(mut self) -> Self {
        self.format.seconds = true;
        self
    }

    /// Refuse some days.
    pub fn allow(self, allow: impl Fn(Date) -> bool + 'static, cx: &mut Context<Self>) -> Self {
        let allow: Allow = Rc::new(allow);
        for editor in &self.editors {
            editor
                .calendar
                .update(cx, |calendar, _| calendar.set_allow(allow.clone()));
        }
        Self {
            allow: Some(allow),
            ..self
        }
    }

    /// The value, or the start of a range. A time alone comes with the year zero.
    pub fn value(&self) -> Option<DateTime> {
        self.value[0]
    }

    /// Both ends of a range.
    pub fn span(&self) -> (Option<DateTime>, Option<DateTime>) {
        (self.value[0], self.value[1])
    }

    /// Whether the end comes before the start.
    pub fn is_invalid(&self) -> bool {
        !ordered(self.value)
    }

    /// Replaces the value without reporting it.
    pub fn set_value(&mut self, value: Option<DateTime>, cx: &mut Context<Self>) {
        self.set_span(value, None, cx);
    }

    /// Replaces both ends without reporting them.
    pub fn set_span(
        &mut self,
        start: Option<DateTime>,
        end: Option<DateTime>,
        cx: &mut Context<Self>,
    ) {
        self.value = [start, end.filter(|_| self.range)];
        self.restart(cx);
        cx.notify();
    }

    pub(super) fn is_range(&self) -> bool {
        self.range
    }

    /// Whether the field asks for a start and an end that each have a date and a time.
    pub(super) fn is_moments(&self) -> bool {
        self.range && self.format.kind == Kind::DateTime
    }

    pub(super) fn is_dual(&self) -> bool {
        self.editors.len() == 2
    }

    /// The editor of an end.
    pub(super) fn editor(&self, end: usize) -> &Editor {
        &self.editors[end.min(self.editors.len() - 1)]
    }

    pub(super) fn is_empty(&self) -> bool {
        self.value == [None; 2]
    }

    /// What the field says for an end. A range of moments shows its draft while
    /// the panel is open, since the panel has room for one end only. A range of
    /// days shows a new start that waits for its end.
    pub(super) fn text(&self, at: usize, cx: &App) -> Option<SharedString> {
        let calendar = self.editor(0).calendar.read(cx);
        let value = match (self.open, calendar.begun) {
            (true, true) => Draft {
                date: calendar.from.filter(|_| at == 0),
                ..Draft::default()
            }
            .value(self.format),
            (true, false) if self.is_moments() => self.drafted()[at],
            _ => self.value[at],
        };
        value.map(|value| self.format.write(value))
    }

    /// The end that the next choice changes.
    pub(super) fn asked(&self, cx: &Context<Self>) -> usize {
        match self.editor(0).calendar.read(cx).begun {
            true => 1 - self.active,
            false => self.active,
        }
    }

    fn add_editor(
        &mut self,
        calendar: fn(&mut Context<CalendarState>) -> CalendarState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let at = self.editors.len();
        let calendar = cx.new(calendar);
        if let Some(allow) = self.allow.clone() {
            calendar.update(cx, |calendar, _| calendar.set_allow(allow));
        }
        self.editors.push(Editor {
            calendar: calendar.clone(),
            clock: Clock::new(cx),
        });
        let watch =
            cx.subscribe_in(
                &calendar,
                window,
                move |this, _, event, window, cx| match *event {
                    CalendarEvent::Picked(day) => {
                        if this.is_dual() {
                            this.active = at;
                        }
                        if this.format.has_time() {
                            return this.edit(|draft| draft.date = Some(day), window, cx);
                        }
                        this.drafts[this.active].date = Some(day);
                        this.confirm(window, cx);
                    }
                    CalendarEvent::Ranged(from, to) => {
                        this.drafts[0].date = Some(from);
                        this.drafts[1].date = Some(to);
                        this.confirm(window, cx);
                    }
                },
            );
        self._events.push(watch);
    }

    /// Points the panel at one end.
    pub(super) fn turn_to(&mut self, at: usize, cx: &mut Context<Self>) {
        if self.active == at && !self.editor(0).calendar.read(cx).begun {
            return;
        }
        self.active = at;
        self.follow(cx);
        cx.notify();
    }

    /// Starts the drafts from the value again.
    fn restart(&mut self, cx: &mut Context<Self>) {
        self.drafts = self.value.map(Draft::new);
        self.follow(cx);
    }

    /// Shows the draft in the calendar and the columns.
    fn follow(&self, cx: &mut Context<Self>) {
        for (at, editor) in self.editors.iter().enumerate() {
            let draft = self.drafts[if self.is_dual() { at } else { self.active }];
            let (from, to) = match self.format.kind {
                Kind::Date if self.range => (self.drafts[0].date, self.drafts[1].date),
                _ => (draft.date, None),
            };
            editor.calendar.update(cx, |calendar, cx| {
                calendar.select(from, to, cx);
                match self.active {
                    0 => calendar.ask_start(),
                    _ => calendar.ask_end(),
                }
            });
            editor.clock.reveal(draft.time);
        }
    }

    /// A press on the field, on one of its ends or beside them.
    pub(super) fn press(&mut self, at: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let at = at.filter(|_| self.range);
        if !self.open {
            let [start, end] = self.value.map(|value| value.is_some());
            // Beside the ends, a start that waits for its end goes on with it.
            let wanted = at.unwrap_or(usize::from(self.range && start && !end));
            self.side = wanted;
            // Days are chosen from the start on, so an end needs one.
            self.active = match self.format.kind {
                Kind::Date if !start => 0,
                _ => wanted,
            };
            return self.show(true, window, cx);
        }
        let asked = self.asked(cx);
        match at {
            Some(at) if at != asked => self.turn_to(at, cx),
            Some(_) if asked != self.active => {}
            _ => return self.show(false, window, cx),
        }
        self.side = at.unwrap_or(self.side);
        self.enter(window, cx);
    }

    pub(super) fn show(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.open == open {
            return;
        }
        if open {
            self.open = true;
            self.nested = Some(GlobalState::register_deferred_popover(cx));
            self.restart(cx);
            self.enter(window, cx);
        } else {
            self.leave(cx);
            let field = self.focus[self.side].clone();
            window.defer(cx, move |window, cx| field.focus(window, cx));
        }
        cx.notify();
    }

    /// Gives the keyboard to the panel once it is on screen.
    fn enter(&self, window: &mut Window, cx: &mut Context<Self>) {
        let editor = self.editor(self.active);
        let target = match self.format.has_date() {
            true => editor.calendar.read(cx).focus.clone(),
            false => editor.clock.focus[0].clone(),
        };
        window.defer(cx, move |window, cx| target.focus(window, cx));
    }

    /// Closes the panel without taking its draft, and leaves the focus where it is.
    pub(super) fn leave(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        self.nested = None;
        self.active = 0;
        cx.notify();
    }

    pub(super) fn set_unit(
        &mut self,
        unit: usize,
        value: i8,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit(|draft| draft.time[unit] = Some(value), window, cx);
    }

    /// Changes the draft of the end being edited. A start that becomes complete
    /// hands over to the end; a complete one stays, so that its units can be changed.
    fn edit(
        &mut self,
        change: impl FnOnce(&mut Draft),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let at = self.active;
        let before = self.drafts[at].value(self.format);
        change(&mut self.drafts[at]);
        let after = self.drafts[at].value(self.format);
        if self.is_moments() {
            let done = before.is_none() && after.is_some_and(|value| !self.refuses(value));
            if done && at == 0 && !self.is_dual() {
                self.turn_to(1, cx);
                let target = self.editor(1).calendar.read(cx).focus.clone();
                target.focus(window, cx);
            }
        }
        cx.notify();
    }

    fn refuses(&self, value: DateTime) -> bool {
        self.format.has_date()
            && self
                .allow
                .as_ref()
                .is_some_and(|allow| !allow(value.date()))
    }

    /// Puts the current time into the end that is being edited.
    pub(super) fn set_now(&mut self, cx: &mut Context<Self>) {
        self.drafts[self.active] = Draft::new(Some(ZonedDateTime::now().datetime()));
        self.follow(cx);
        cx.notify();
    }

    /// Both ends of the draft. Without a range the second one is empty.
    pub(super) fn drafted(&self) -> [Option<DateTime>; 2] {
        self.drafts.map(|draft| draft.value(self.format))
    }

    /// What stops the draft from being confirmed.
    pub(super) fn obstacle(&self) -> Option<Obstacle> {
        let drafted = self.drafted();
        if drafted[0].is_none() || (self.range && drafted[1].is_none()) {
            Some(Obstacle::Missing)
        } else if drafted
            .into_iter()
            .flatten()
            .any(|value| self.refuses(value))
        {
            Some(Obstacle::Refused)
        } else if !ordered(drafted) {
            Some(Obstacle::Reversed)
        } else {
            None
        }
    }

    pub(super) fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.obstacle().is_some() {
            return;
        }
        let [start, end] = self.drafted();
        let changed = [start, end.filter(|_| self.range)] != self.value;
        self.set_span(start, end, cx);
        self.show(false, window, cx);
        if changed {
            cx.emit(DateFieldEvent);
        }
    }

    pub(super) fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let had = !self.is_empty();
        self.set_span(None, None, cx);
        if !self.open {
            self.focus[0].focus(window, cx);
        }
        if had {
            cx.emit(DateFieldEvent);
        }
    }
}

/// Why a draft cannot be confirmed yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Obstacle {
    Missing,
    Refused,
    Reversed,
}

/// Whether the end does not come before the start.
fn ordered([start, end]: [Option<DateTime>; 2]) -> bool {
    start.zip(end).is_none_or(|(start, end)| start <= end)
}
