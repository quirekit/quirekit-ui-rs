//! When a comment was written, in words.
use jiff::{Timestamp, ZonedDateTime, civil::DateTime, tz::TimeZone};

/// `date` in ISO 8601, for a reader at `now`: the time alone today, with the
/// day this year, and else with the year too. One that names no zone is in the
/// reader's own. What is no date shows as it is.
pub(super) fn written_at(date: &str, now: &ZonedDateTime) -> String {
    let Some(at) = read(date, now.time_zone()) else {
        return date.to_owned();
    };
    let day = if at.date() == now.date() {
        ""
    } else if at.year() == now.year() {
        "%-m/%-d "
    } else {
        "%Y/%-m/%-d "
    };
    at.strftime(&format!("{day}%H:%M")).to_string()
}

/// The day of `date` in ISO 8601 for a reader of today, with the year only
/// where that is another.
pub fn written_on(date: &str) -> String {
    let now = ZonedDateTime::now();
    let Some(at) = read(date, now.time_zone()) else {
        return date.to_owned();
    };
    let day = match at.year() == now.year() {
        true => "%-m/%-d",
        false => "%Y/%-m/%-d",
    };
    at.strftime(day).to_string()
}

/// The same in full.
pub(super) fn written_at_exactly(date: &str, now: &ZonedDateTime) -> String {
    read(date, now.time_zone()).map_or_else(
        || date.to_owned(),
        |at| at.strftime("%Y/%-m/%-d %H:%M:%S").to_string(),
    )
}

fn read(date: &str, zone: &TimeZone) -> Option<DateTime> {
    if let Ok(at) = date.parse::<Timestamp>() {
        return Some(zone.to_datetime(at));
    }
    date.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::{written_at, written_at_exactly};
    use jiff::{ZonedDateTime, civil::date, tz};

    fn now() -> ZonedDateTime {
        let zone = tz::TimeZone::fixed(tz::offset(8));
        date(2026, 3, 2)
            .at(9, 0, 0, 0)
            .to_zoned_datetime(zone)
            .unwrap()
    }

    #[test]
    fn a_time_is_as_short_as_its_day_allows() {
        assert_eq!(written_at("2026-03-01T16:05:00Z", &now()), "00:05");
        assert_eq!(written_at("2026-03-01T15:05:00.123Z", &now()), "3/1 23:05");
        assert_eq!(written_at("2025-08-08T09:05:00Z", &now()), "2025/8/8 17:05");
        assert_eq!(
            written_at_exactly("2025-08-08T09:05:07Z", &now()),
            "2025/8/8 17:05:07"
        );
    }

    #[test]
    fn a_date_without_a_zone_is_the_reader_s() {
        assert_eq!(written_at("2026-03-02T08:30:00", &now()), "08:30");
    }

    #[test]
    fn what_is_no_date_shows_as_it_is() {
        assert_eq!(written_at("", &now()), "");
        assert_eq!(written_at("昨天", &now()), "昨天");
    }
}
