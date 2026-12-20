//! Which parts of a toolbar fit in it.

/// One part of a bar, by its width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Slot {
    pub width: f32,
    pub separator: bool,
}

/// How many `slots` show in `room`, `gap` apart. When some do not fit, the
/// button that holds them, `more` wide, takes its place first. A separator is
/// never the last part that shows.
pub(super) fn fitting(slots: &[Slot], room: f32, gap: f32, more: f32) -> usize {
    let all = slots.iter().map(|slot| slot.width).sum::<f32>()
        + gap * slots.len().saturating_sub(1) as f32;
    if all <= room + 0.5 {
        return slots.len();
    }
    let mut used = more;
    let mut count = 0;
    for slot in slots {
        used += slot.width + gap;
        if used > room + 0.5 {
            break;
        }
        count += 1;
    }
    while count > 0 && slots[count - 1].separator {
        count -= 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOOL: Slot = Slot {
        width: 28.,
        separator: false,
    };
    const LINE: Slot = Slot {
        width: 9.,
        separator: true,
    };

    #[test]
    fn everything_shows_where_it_fits_exactly() {
        assert_eq!(fitting(&[TOOL; 4], 4. * 28. + 3. * 2., 2., 28.), 4);
        assert_eq!(fitting(&[], 0., 2., 28.), 0);
    }

    #[test]
    fn the_button_for_the_rest_takes_its_room_first() {
        // Three tools fit, but not with the button beside them.
        let room = 4. * 28. + 3. * 2. - 1.;
        assert_eq!(fitting(&[TOOL; 4], room, 2., 28.), 2);
        assert_eq!(fitting(&[TOOL; 4], 20., 2., 28.), 0);
    }

    #[test]
    fn no_separator_is_left_at_the_end() {
        let slots = [TOOL, LINE, TOOL, TOOL];
        let room = 28. + 9. + 28. + 3. * 2. + 5.;
        assert_eq!(fitting(&slots, room, 2., 28.), 1);
    }
}
