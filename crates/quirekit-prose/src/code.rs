//! Source code: its lines, colored and set only when they are seen.

use std::{
    cell::RefCell,
    collections::HashMap,
    ops::Range,
    rc::{Rc, Weak},
};

use gpui_kit::{
    Hsla, Rgba,
    component::{
        highlighter::{HighlightTheme, SyntaxHighlighter},
        input::Rope,
    },
};
use quirekit_text::paragraph::Paragraph;
#[cfg(not(any(target_os = "ios", target_family = "wasm")))]
use tree_sitter::{InputEdit, Point as TextPoint};
// Without grammars the highlighter takes the input's own types.
#[cfg(any(target_os = "ios", target_family = "wasm"))]
use gpui_kit::component::input::{InputEdit, Point as TextPoint};

use super::text::{Look, Side, TextSpec, TextSystem, UNLIMITED};

/// Longer code is shown in one color.
const COLORED: usize = 400_000;
/// Code up to this long gives up its highlighter to other code: reading it
/// again takes little time.
const SHORT: usize = 20_000;
pub(super) const SIZE: f32 = 14.;
pub(super) const LINE: f32 = 23.8;

pub(super) struct Code {
    pub text: String,
    pub language: Option<String>,
    pub dark: bool,
    pub ink: Rgba,
    /// Where each line starts and, last, one past the end of the text.
    starts: Vec<usize>,
    /// Held by this code alone, or passed on when it only got longer.
    owner: Rc<()>,
    lines: RefCell<HashMap<usize, (TextSpec, Rc<Paragraph>)>>,
}

/// Highlighters are shared, as making one takes longer than reading most code.
pub(super) struct Colors {
    language: String,
    highlighter: SyntaxHighlighter,
    /// The code it has read.
    owner: Weak<()>,
    /// How much of the text it has read, and where that ends.
    read: usize,
    end: TextPoint,
}

impl Code {
    /// `old` is what was shown in its place: text that only got longer is
    /// read on from there.
    pub fn new(
        text: String,
        language: Option<String>,
        (ink, dark): (Rgba, bool),
        old: Option<&Code>,
    ) -> Code {
        let mut starts = vec![0];
        starts.extend(text.match_indices('\n').map(|(at, _)| at + 1));
        starts.push(text.len() + 1);
        let old = old.filter(|old| old.language == language && text.starts_with(&old.text));
        Code {
            owner: old.map(|old| old.owner.clone()).unwrap_or_default(),
            lines: RefCell::new(old.map(|old| old.lines.take()).unwrap_or_default()),
            text,
            language,
            dark,
            ink,
            starts,
        }
    }

    pub fn line_count(&self) -> usize {
        self.starts.len() - 1
    }

    fn range(&self, line: usize) -> Range<usize> {
        self.starts[line]..self.starts[line + 1] - 1
    }

    pub fn line(&self, line: usize) -> &str {
        &self.text[self.range(line)]
    }

    /// The line that looks widest.
    pub fn widest(&self) -> usize {
        let width = |line: &usize| -> usize {
            let characters = self.line(*line).chars();
            characters
                .map(|c| if c >= '\u{1100}' { 2 } else { 1 })
                .sum()
        };
        (0..self.line_count()).max_by_key(width).unwrap_or(0)
    }

    fn look(&self) -> Look {
        Look {
            mono: true,
            ..Look::new(SIZE, self.ink)
        }
    }

    /// One line in one color, to measure.
    pub fn plain(&self, line: usize) -> TextSpec {
        self.spec(vec![(self.line(line).to_owned(), self.look())])
    }

    fn spec(&self, spans: Vec<(String, Look)>) -> TextSpec {
        TextSpec {
            spans,
            base: self.look(),
            line: LINE.into(),
            width: UNLIMITED.into(),
            align: Side::Left,
        }
    }

    fn end(&self) -> TextPoint {
        let line = self.line_count() - 1;
        TextPoint {
            row: line,
            column: self.text.len() - self.starts[line],
        }
    }

    /// A highlighter that has read this code, unless it stays in one color.
    fn color<'a>(&self, shared: &'a mut Vec<Colors>) -> Option<&'a SyntaxHighlighter> {
        let language = self.language.as_deref()?;
        if self.text.len() >= COLORED {
            return None;
        }
        let owner = Rc::downgrade(&self.owner);
        let same = |colors: &Colors| colors.language == language;
        let known = shared
            .iter()
            .position(|colors| same(colors) && colors.owner.ptr_eq(&owner));
        let free = |colors: &Colors| colors.read <= SHORT || colors.owner.strong_count() == 0;
        let index = known.unwrap_or_else(|| {
            match shared
                .iter()
                .position(|colors| same(colors) && free(colors))
            {
                Some(index) => {
                    let colors = &mut shared[index];
                    (colors.owner, colors.read) = (owner, 0);
                    colors.end = TextPoint { row: 0, column: 0 };
                    index
                }
                None => {
                    shared.push(Colors {
                        language: language.to_owned(),
                        highlighter: SyntaxHighlighter::new(language),
                        owner,
                        read: 0,
                        end: TextPoint { row: 0, column: 0 },
                    });
                    shared.len() - 1
                }
            }
        });
        let colors = &mut shared[index];
        if colors.read == self.text.len() {
            return Some(&colors.highlighter);
        }
        let edit = InputEdit {
            start_byte: colors.read,
            old_end_byte: colors.read,
            new_end_byte: self.text.len(),
            start_position: colors.end,
            old_end_position: colors.end,
            new_end_position: self.end(),
        };
        let edit = (colors.read > 0).then_some(edit);
        colors
            .highlighter
            .update(edit, &Rope::from(self.text.as_str()), None);
        (colors.read, colors.end) = (self.text.len(), self.end());
        Some(&colors.highlighter)
    }

    /// The set text of one line.
    pub fn paragraph(&self, line: usize, system: &mut TextSystem) -> Rc<Paragraph> {
        let range = self.range(line);
        let mut spans = Vec::new();
        if let Some(highlighter) = self.color(&mut system.colors) {
            let theme = match self.dark {
                true => HighlightTheme::default_dark(),
                false => HighlightTheme::default_light(),
            };
            let theme: &HighlightTheme = &theme;
            let mut at = range.start;
            for (part, style) in highlighter.styles(&range, theme) {
                let part = part.start.max(at)..part.end.min(range.end);
                let whole = self.text.is_char_boundary(part.start);
                if part.is_empty() || !whole || !self.text.is_char_boundary(part.end) {
                    continue;
                }
                if part.start > at {
                    spans.push((self.text[at..part.start].to_owned(), self.look()));
                }
                let ink = style.color.map_or(self.ink, |color: Hsla| color.into());
                let look = Look {
                    ink: ink.into(),
                    ..self.look()
                };
                at = part.end;
                spans.push((self.text[part].to_owned(), look));
            }
            if at < range.end {
                spans.push((self.text[at..range.end].to_owned(), self.look()));
            }
        } else {
            spans.push((self.text[range].to_owned(), self.look()));
        }
        let spec = self.spec(spans);
        let mut lines = self.lines.borrow_mut();
        if let Some((known, paragraph)) = lines.get(&line)
            && *known == spec
        {
            return paragraph.clone();
        }
        let paragraph = system.set(&spec);
        lines.insert(line, (spec, paragraph.clone()));
        paragraph
    }
}
