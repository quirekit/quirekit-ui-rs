//! The days, months and years a calendar shows, and how the keyboard moves among them.
use jiff::{
    ToSpan,
    civil::{Date, Weekday},
};

/// What the cells of a calendar stand for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum View {
    #[default]
    Days,
    Months,
    Years,
}

/// The first day of the month `offset` months away.
pub(super) fn month(of: Date, offset: i32) -> Date {
    let first = of.first_of_month();
    first.checked_add(offset.months()).unwrap_or(first)
}

/// Six weeks, so that the calendar keeps its height from month to month.
pub(super) fn weeks(of: Date, start: Weekday) -> Vec<Date> {
    let first = of.first_of_month();
    let before = i32::from(first.weekday().since(start));
    (0..42)
        .filter_map(|day| first.checked_add((day - before).days()).ok())
        .collect()
}

/// The first year of the ten shown together.
pub(super) fn decade(of: Date) -> i16 {
    of.year().div_euclid(10) * 10
}

/// Where a key moves the highlighted day, month or year.
pub(super) fn travel(
    from: Date,
    view: View,
    key: &str,
    shift: bool,
    start: Weekday,
) -> Option<Date> {
    let column = i32::from(from.weekday().since(start));
    let span = match (view, key) {
        (View::Days, "left") => (-1).days(),
        (View::Days, "right") => 1.days(),
        (View::Days, "up") => (-7).days(),
        (View::Days, "down") => 7.days(),
        (View::Days, "home") => (-column).days(),
        (View::Days, "end") => (6 - column).days(),
        (View::Days, "pageup") if shift => (-1).years(),
        (View::Days, "pagedown") if shift => 1.years(),
        (View::Days, "pageup") => (-1).months(),
        (View::Days, "pagedown") => 1.months(),
        (View::Months, "left") => (-1).months(),
        (View::Months, "right") => 1.months(),
        (View::Months, "up") => (-3).months(),
        (View::Months, "down") => 3.months(),
        (View::Months, "pageup") => (-1).years(),
        (View::Months, "pagedown") => 1.years(),
        (View::Years, "left") => (-1).years(),
        (View::Years, "right") => 1.years(),
        (View::Years, "up") => (-3).years(),
        (View::Years, "down") => 3.years(),
        (View::Years, "pageup") => (-10).years(),
        (View::Years, "pagedown") => 10.years(),
        _ => return None,
    };
    from.checked_add(span).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn a_month_fills_six_weeks_from_the_chosen_weekday() {
        let days = weeks(date(2026, 9, 18), Weekday::Monday);
        assert_eq!(days.len(), 42);
        assert_eq!(days[0], date(2026, 8, 31));
        assert_eq!(
            weeks(date(2026, 9, 1), Weekday::Sunday)[0],
            date(2026, 8, 30)
        );
    }

    #[test]
    fn months_and_decades_cross_years() {
        assert_eq!(month(date(2026, 12, 31), 1), date(2027, 1, 1));
        assert_eq!(month(date(2026, 1, 31), -1), date(2025, 12, 1));
        assert_eq!(decade(date(2026, 1, 1)), 2020);
    }

    #[test]
    fn keys_move_within_and_across_months() {
        let go = |from, key, shift| travel(from, View::Days, key, shift, Weekday::Monday);
        let day = date(2026, 1, 31);
        assert_eq!(go(day, "right", false), Some(date(2026, 2, 1)));
        assert_eq!(go(day, "pagedown", false), Some(date(2026, 2, 28)));
        assert_eq!(go(day, "pageup", true), Some(date(2025, 1, 31)));
        assert_eq!(go(day, "home", false), Some(date(2026, 1, 26)));
        assert_eq!(go(day, "end", false), Some(date(2026, 2, 1)));
        assert_eq!(go(day, "a", false), None);
    }
}
