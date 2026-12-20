//! Which lines of a long change show at first.
use super::parse::{Kind, Line};
use std::ops::Range;

/// At most `limit` lines around the changed ones, starting no later than the first
/// change. Lines that fit beside the changes are context, half of them before.
pub(super) fn window(lines: &[Line], limit: usize) -> Range<usize> {
    let limit = limit.max(2);
    let changed = |line: &Line| matches!(line.kind, Kind::Added | Kind::Removed);
    let first = lines.iter().position(changed);
    let last = lines.iter().rposition(changed);
    let (Some(first), Some(last)) = (first.filter(|_| lines.len() > limit), last) else {
        return 0..lines.len().min(limit);
    };
    let before = limit.saturating_sub(last - first + 1) / 2;
    let start = first.saturating_sub(before).min(lines.len() - limit);
    start..start + limit
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(count: usize, changed: Range<usize>) -> Vec<Line> {
        (0..count)
            .map(|at| Line {
                kind: match changed.contains(&at) {
                    true => Kind::Added,
                    false => Kind::Context,
                },
                old: None,
                new: None,
                text: "".into(),
            })
            .collect()
    }

    #[test]
    fn a_short_change_shows_whole() {
        assert_eq!(window(&lines(6, 2..3), 6), 0..6);
        assert_eq!(window(&lines(0, 0..0), 6), 0..0);
    }

    #[test]
    fn the_first_changed_line_is_always_in_view() {
        assert_eq!(window(&lines(100, 50..52), 10), 46..56);
        assert_eq!(window(&lines(100, 98..100), 10), 90..100);
        assert_eq!(window(&lines(100, 20..80), 10), 20..30);
        assert_eq!(window(&lines(100, 0..0), 10), 0..10);
    }
}
