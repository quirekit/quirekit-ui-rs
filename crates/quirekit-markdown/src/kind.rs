/// Declares the node kinds. Names match the web parser's node names.
macro_rules! kinds {
    ($($name:ident),* $(,)?) => {
        /// The type of a syntax node.
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        #[repr(u8)]
        pub enum NodeKind {
            /// Groups siblings to keep long documents cheap to update. Never
            /// returned by the public node API.
            Group,
            $($name,)*
        }

        impl NodeKind {
            /// Every kind that can appear in a tree, in declaration order.
            pub const ALL: &[NodeKind] = &[$(NodeKind::$name,)*];

            pub fn name(self) -> &'static str {
                match self {
                    NodeKind::Group => "",
                    $(NodeKind::$name => stringify!($name),)*
                }
            }
        }
    };
}

kinds! {
    Document,
    CodeBlock, FencedCode, Blockquote, HorizontalRule, BulletList, OrderedList, ListItem,
    ATXHeading1, ATXHeading2, ATXHeading3, ATXHeading4, ATXHeading5, ATXHeading6,
    SetextHeading1, SetextHeading2,
    HTMLBlock, LinkReference, Paragraph, CommentBlock, ProcessingInstructionBlock,
    // Inline.
    Escape, Entity, HardBreak, Emphasis, StrongEmphasis, Link, Image, InlineCode,
    HTMLTag, Comment, ProcessingInstruction, Autolink,
    // Tokens.
    HeaderMark, QuoteMark, ListMark, LinkMark, EmphasisMark, CodeMark, CodeText, CodeInfo,
    LinkTitle, LinkLabel, URL,
    // GitHub's extensions.
    Table, TableHeader, TableRow, TableCell, TableDelimiter, Task, TaskMarker,
    Strikethrough, StrikethroughMark,
    // QuireKit's extensions.
    ContainerMark, ContainerName, ContainerTitle, CustomContainer,
    DefinitionTerm, DefinitionMark, DefinitionList, DefinitionDescription,
    InlineFootnote, InlineFootnoteMark, FootnoteReference, FootnoteLabel, FootnoteDefinition,
    Frontmatter, FrontmatterMark, FrontmatterText,
    InlineMath, InlineMathMark, DisplayMath, DisplayMathMark, DisplayMathText,
    Subscript, SubscriptMark, Superscript, SuperscriptMark,
    InsertedText, InsertedTextMark, Highlight, HighlightMark,
}

impl NodeKind {
    /// The level of a heading, from 1 to 6.
    pub fn heading_level(self) -> Option<u8> {
        use NodeKind::*;
        Some(match self {
            ATXHeading1 | SetextHeading1 => 1,
            ATXHeading2 | SetextHeading2 => 2,
            ATXHeading3 => 3,
            ATXHeading4 => 4,
            ATXHeading5 => 5,
            ATXHeading6 => 6,
            _ => return None,
        })
    }

    pub(crate) fn atx_heading(level: usize) -> NodeKind {
        use NodeKind::*;
        [
            ATXHeading1,
            ATXHeading2,
            ATXHeading3,
            ATXHeading4,
            ATXHeading5,
            ATXHeading6,
        ][level - 1]
    }

    /// Whether blocks nest inside this one.
    pub fn is_container(self) -> bool {
        use NodeKind::*;
        matches!(
            self,
            Document
                | Blockquote
                | BulletList
                | OrderedList
                | ListItem
                | CustomContainer
                | DefinitionList
                | DefinitionDescription
                | FootnoteDefinition
        )
    }
}
