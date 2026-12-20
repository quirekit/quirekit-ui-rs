//! Reads a unified diff. It never applies the patch and never guesses a missing line.
use gpui_kit::SharedString;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Context,
    Added,
    Removed,
    /// A remark such as a missing newline at the end of a file. It has no number.
    Note,
}

#[derive(Debug)]
pub(super) struct Line {
    pub kind: Kind,
    pub old: Option<u32>,
    pub new: Option<u32>,
    pub text: SharedString,
}

#[derive(Debug)]
pub(super) struct Hunk {
    pub header: SharedString,
    pub lines: Vec<Line>,
    pub added: usize,
    pub removed: usize,
}

#[derive(Debug)]
pub(super) enum Part {
    /// A line between hunks, such as the name of a file.
    Meta(SharedString),
    Hunk(Hunk),
}

#[derive(Debug)]
pub(super) struct Patch {
    pub parts: Vec<Part>,
    pub added: usize,
    pub removed: usize,
    /// The largest line number, which decides the width of the numbers.
    pub last: u32,
}

const NOTE: &str = "\\ No newline at end of file";

/// Start and length of one side, such as `-12,3`. The length is 1 when it is left out.
fn side(text: &str, sign: char) -> Option<(u32, u32)> {
    let text = text.strip_prefix(sign)?;
    match text.split_once(',') {
        Some((start, count)) => Some((start.parse().ok()?, count.parse().ok()?)),
        None => Some((text.parse().ok()?, 1)),
    }
}

/// `@@ -1,3 +1,4 @@`, with any text after it.
fn heading(line: &str) -> Option<((u32, u32), (u32, u32))> {
    let (old, rest) = line.strip_prefix("@@ ")?.split_once(' ')?;
    let (new, _) = rest.split_once(" @@")?;
    Some((side(old, '-')?, side(new, '+')?))
}

/// Nothing if the text is not a whole unified diff. Show it as it is then.
pub(super) fn parse(patch: &str) -> Option<Patch> {
    let mut lines = patch.lines().peekable();
    let mut out = Patch {
        parts: Vec::new(),
        added: 0,
        removed: 0,
        last: 1,
    };
    let mut hunks = 0;
    while let Some(line) = lines.next() {
        let Some((old, new)) = heading(line) else {
            let file = line.starts_with("--- ") || line.starts_with("+++ ");
            let stray = line.starts_with([' ', '+', '-', '\\']) && !file;
            if line.starts_with("@@") || stray {
                return None;
            }
            out.parts.push(Part::Meta(line.to_owned().into()));
            continue;
        };
        let mut hunk = Hunk {
            header: line.to_owned().into(),
            lines: Vec::new(),
            added: 0,
            removed: 0,
        };
        let (mut left, mut right) = (old.1, new.1);
        while left > 0 || right > 0 {
            let line = lines.next()?;
            if line.starts_with(NOTE) {
                hunk.lines.push(note(line));
                continue;
            }
            // Some tools drop the single space of an empty line.
            let (sign, text) = match line.chars().next() {
                Some(sign) => (sign, &line[sign.len_utf8()..]),
                None => (' ', ""),
            };
            let kind = match sign {
                ' ' => Kind::Context,
                '+' => Kind::Added,
                '-' => Kind::Removed,
                _ => return None,
            };
            let number = |count: &mut u32, (start, all): (u32, u32)| {
                let at = start.checked_add(all.checked_sub(*count)?)?;
                *count = count.checked_sub(1)?;
                Some(at)
            };
            let old = match kind {
                Kind::Added => None,
                _ => Some(number(&mut left, old)?),
            };
            let new = match kind {
                Kind::Removed => None,
                _ => Some(number(&mut right, new)?),
            };
            hunk.added += usize::from(kind == Kind::Added);
            hunk.removed += usize::from(kind == Kind::Removed);
            out.last = out.last.max(old.unwrap_or(0)).max(new.unwrap_or(0));
            hunk.lines.push(Line {
                kind,
                old,
                new,
                text: text.to_owned().into(),
            });
        }
        while let Some(line) = lines.next_if(|line| line.starts_with(NOTE)) {
            hunk.lines.push(note(line));
        }
        out.added += hunk.added;
        out.removed += hunk.removed;
        out.parts.push(Part::Hunk(hunk));
        hunks += 1;
    }
    (hunks > 0).then_some(out)
}

fn note(line: &str) -> Line {
    Line {
        kind: Kind::Note,
        old: None,
        new: None,
        text: line.to_owned().into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PATCH: &str = "--- a/note.md\n+++ b/note.md\n@@ -8,3 +8,4 @@ fn main\n same\n-old\n+new\n+more\n\n\\ No newline at end of file\n";

    #[test]
    fn lines_keep_the_numbers_of_both_files() {
        let patch = parse(PATCH).unwrap();
        assert_eq!((patch.added, patch.removed, patch.last), (2, 1, 11));
        let Some(Part::Hunk(hunk)) = patch.parts.last() else {
            panic!("the last part is a hunk");
        };
        let numbers: Vec<_> = hunk.lines.iter().map(|line| (line.old, line.new)).collect();
        assert_eq!(
            numbers,
            [
                (Some(8), Some(8)),
                (Some(9), None),
                (None, Some(9)),
                (None, Some(10)),
                (Some(10), Some(11)),
                (None, None),
            ]
        );
    }

    #[test]
    fn a_broken_patch_is_refused() {
        assert!(parse("").is_none());
        assert!(parse("only text").is_none());
        assert!(parse("@@ -1,2 +1,2 @@\n a\n").is_none(), "cut short");
        assert!(parse("@@ -1 +1 @@\n-a\n-b\n+c\n").is_none(), "too long");
        assert!(parse("@@ -x +1 @@\n").is_none());
    }
}
