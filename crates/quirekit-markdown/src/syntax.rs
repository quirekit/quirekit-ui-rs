/// Which constructs are recognized. The web editor and reader use
/// [`Syntax::extended`].
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Syntax {
    /// `[text]` is a link only when the label is defined. Without this every
    /// bracketed text that could be one becomes a link node.
    pub references: bool,
    pub tables: bool,
    pub tasks: bool,
    pub strikethrough: bool,
    pub autolinks: bool,
    /// `~text~`
    pub subscript: bool,
    /// `^text^`
    pub superscript: bool,
    /// `++text++`
    pub inserted: bool,
    /// `==text==`
    pub highlight: bool,
    /// `$x$` and `$$` blocks
    pub math: bool,
    /// `[^label]`, its definitions, and `^[note]`
    pub footnotes: bool,
    /// Terms followed by `: description` lines
    pub definitions: bool,
    /// Metadata between `---` or `+++` lines at the start of the document
    pub frontmatter: bool,
    /// The names accepted after `:::`
    pub containers: Vec<String>,
}

impl Syntax {
    pub fn commonmark() -> Syntax {
        Syntax {
            references: false,
            tables: false,
            tasks: false,
            strikethrough: false,
            autolinks: false,
            subscript: false,
            superscript: false,
            inserted: false,
            highlight: false,
            math: false,
            footnotes: false,
            definitions: false,
            frontmatter: false,
            containers: Vec::new(),
        }
    }

    /// CommonMark with GitHub's tables, task lists, strikethrough and links.
    pub fn github() -> Syntax {
        Syntax {
            tables: true,
            tasks: true,
            strikethrough: true,
            autolinks: true,
            ..Syntax::commonmark()
        }
    }

    pub fn extended() -> Syntax {
        Syntax {
            references: true,
            subscript: true,
            superscript: true,
            inserted: true,
            highlight: true,
            math: true,
            footnotes: true,
            definitions: true,
            frontmatter: true,
            containers: [
                "info",
                "note",
                "tip",
                "important",
                "warning",
                "danger",
                "caution",
                "details",
            ]
            .map(String::from)
            .to_vec(),
            ..Syntax::github()
        }
    }
}

impl Default for Syntax {
    fn default() -> Self {
        Syntax::extended()
    }
}
