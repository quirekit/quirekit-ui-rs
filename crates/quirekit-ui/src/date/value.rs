//! What a date field holds, as text and as units that are still being chosen.
use gpui_kit::SharedString;
use jiff::civil::{Date, DateTime, Time};

/// The parts a field asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Date,
    Time,
    DateTime,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Format {
    pub kind: Kind,
    pub seconds: bool,
}

impl Format {
    pub(crate) fn has_date(self) -> bool {
        self.kind != Kind::Time
    }

    pub(crate) fn has_time(self) -> bool {
        self.kind != Kind::Date
    }

    /// Hours and minutes, and seconds where they are shown.
    pub(crate) fn units(self) -> usize {
        if self.seconds { 3 } else { 2 }
    }

    pub(crate) fn placeholder(self) -> SharedString {
        let words = crate::locale().date;
        let time = match self.seconds {
            true => words.exact_time,
            false => words.time,
        };
        match self.kind {
            Kind::Date => words.date.into(),
            Kind::Time => time.into(),
            Kind::DateTime => format!("{} {time}", words.date).into(),
        }
    }

    pub(crate) fn write(self, value: DateTime) -> SharedString {
        let date = format!(
            "{:04}-{:02}-{:02}",
            value.year(),
            value.month(),
            value.day()
        );
        let mut time = format!("{:02}:{:02}", value.hour(), value.minute());
        if self.seconds {
            time += &format!(":{:02}", value.second());
        }
        match self.kind {
            Kind::Date => date,
            Kind::Time => time,
            Kind::DateTime => format!("{date} {time}"),
        }
        .into()
    }
}

/// A value in a panel before it is confirmed. A unit that was not chosen stays empty.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Draft {
    pub date: Option<Date>,
    pub time: [Option<i8>; 3],
}

impl Draft {
    pub(crate) fn new(value: Option<DateTime>) -> Self {
        value.map_or_else(Self::default, |value| Self {
            date: Some(value.date()),
            time: [value.hour(), value.minute(), value.second()].map(Some),
        })
    }

    /// The whole value, once every part the field asks for is there.
    pub(crate) fn value(&self, format: Format) -> Option<DateTime> {
        let date = match format.has_date() {
            true => self.date?,
            false => Date::ZERO,
        };
        if !format.has_time() {
            return Some(date.to_datetime(Time::midnight()));
        }
        let second = match format.seconds {
            true => self.time[2]?,
            false => 0,
        };
        let time = Time::new(self.time[0]?, self.time[1]?, second, 0).ok()?;
        Some(date.to_datetime(time))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::{date, datetime};

    const DATE: Format = Format {
        kind: Kind::Date,
        seconds: false,
    };
    const TIME: Format = Format {
        kind: Kind::Time,
        seconds: false,
    };
    const BOTH: Format = Format {
        kind: Kind::DateTime,
        seconds: true,
    };

    #[test]
    fn a_value_is_written_as_the_field_asks() {
        let value = datetime(2026, 12, 1, 8, 5, 9, 0);
        assert_eq!(DATE.write(value), "2026-12-01");
        assert_eq!(BOTH.write(value), "2026-12-01 08:05:09");
        assert_eq!(TIME.write(value), "08:05");
    }

    #[test]
    fn a_draft_is_a_value_only_when_every_unit_is_chosen() {
        let mut draft = Draft {
            date: Some(date(2026, 9, 6)),
            ..Draft::default()
        };
        assert_eq!(draft.value(DATE), Some(datetime(2026, 9, 6, 0, 0, 0, 0)));
        assert_eq!(draft.value(BOTH), None);
        draft.time = [Some(9), Some(30), None];
        assert_eq!(draft.value(TIME), Some(Date::ZERO.at(9, 30, 0, 0)));
        assert_eq!(draft.value(BOTH), None);
    }
}
