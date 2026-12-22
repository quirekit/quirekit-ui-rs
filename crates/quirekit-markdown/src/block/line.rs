use crate::{element::Element, text::*};

/// The line being parsed, from which the containers around it have taken
/// their share.
#[derive(Default)]
pub(crate) struct Line {
    pub text: Vec<u16>,
    /// Where the innermost container's content starts, as a column and as an
    /// index into `text`.
    pub base_indent: usize,
    pub base: usize,
    /// How many of the open containers continue on this line.
    pub depth: usize,
    /// Markup of those containers found on this line.
    pub markers: Vec<Element>,
    /// The first unit after `base` that is not white space, and its column.
    pub pos: usize,
    pub indent: usize,
}

fn tab(indent: usize) -> usize {
    4 - indent % 4
}

impl Line {
    /// Prepares the text just read.
    pub fn reset(&mut self) {
        (self.base_indent, self.base, self.pos, self.indent) = (0, 0, 0, 0);
        self.depth = 1;
        self.markers.clear();
        self.skip_to_content();
    }

    /// The unit at `pos`, 0 at the end of the line.
    pub fn next(&self) -> u8 {
        self.text.get(self.pos).map_or(0, |&unit| ascii(unit))
    }

    pub fn at_end(&self) -> bool {
        self.pos == self.text.len()
    }

    pub fn rest(&self) -> &[u16] {
        &self.text[self.pos..]
    }

    /// Whether the content is indented enough to be a code block.
    pub fn is_indented(&self) -> bool {
        self.indent >= self.base_indent + 4
    }

    /// Catches up after a container took part of the line.
    pub fn forward(&mut self) {
        if self.base > self.pos {
            self.skip_to_content();
        }
    }

    fn skip_to_content(&mut self) {
        let pos = skip_space(&self.text, self.base);
        self.indent = self.count_indent(pos, self.pos, self.indent);
        self.pos = pos;
    }

    pub fn move_base(&mut self, to: usize) {
        self.base = to;
        self.base_indent = self.count_indent(to, self.pos, self.indent);
    }

    pub fn move_base_column(&mut self, indent: usize) {
        self.base_indent = indent;
        self.base = self.find_column(indent);
    }

    /// The column of `to`, counted from `from` at column `indent`.
    pub fn count_indent(&self, to: usize, from: usize, mut indent: usize) -> usize {
        for at in from..to {
            indent += if unit_at(&self.text, at) == 9 {
                tab(indent)
            } else {
                1
            };
        }
        indent
    }

    pub fn find_column(&self, goal: usize) -> usize {
        let (mut at, mut indent) = (0, 0);
        while at < self.text.len() && indent < goal {
            indent += if self.text[at] == 9 { tab(indent) } else { 1 };
            at += 1;
        }
        at
    }

    /// Appends the line to a block's content. What the containers took becomes
    /// spaces, so positions in the content stay those of the document.
    pub fn append_to(&self, content: &mut Vec<u16>) {
        content.push(b'\n' as u16);
        if self.base_indent == 0 {
            content.extend_from_slice(&self.text);
        } else {
            content.extend(std::iter::repeat_n(0x20, self.base));
            content.extend_from_slice(&self.text[self.base..]);
        }
    }

    /// The indentation of a list item's content whose marker ends at `pos`.
    pub fn list_indent(&self, pos: usize) -> usize {
        let after = self.count_indent(pos, self.pos, self.indent);
        let content = skip_space(&self.text, pos);
        let indented = self.count_indent(content, pos, after);
        if indented >= after + 5 || content == self.text.len() {
            after + 1
        } else {
            indented
        }
    }
}
