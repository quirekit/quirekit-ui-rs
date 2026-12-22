//! Blocks and their nesting.

use super::{ColumnAlign, Definition, ListItem, ReadBlock, Text, inline::Context};
use crate::{Node, NodeKind};

impl Context<'_> {
    pub fn blocks(&self, node: Node) -> Vec<ReadBlock> {
        let children = node.children();
        children.filter_map(|child| self.block(child)).collect()
    }

    fn whole(&self, node: Node) -> Text {
        self.read(node, node.from(), node.to())
    }

    /// The block to show for `node`, or `None` for markup and definitions.
    pub fn block(&self, node: Node) -> Option<ReadBlock> {
        use NodeKind::*;
        let kind = node.kind();
        if let Some(level) = kind.heading_level() {
            let text = self.heading(node);
            return Some(ReadBlock::Heading { level, text });
        }
        Some(match kind {
            Paragraph | Task => ReadBlock::Paragraph(self.whole(node)),
            Blockquote => self.quote(node),
            BulletList | OrderedList => {
                let digits = self.text[node.range()].iter().map_while(|&unit| {
                    let digit = char::from_u32(unit.into())?;
                    digit.to_digit(10)
                });
                let number = digits.fold(0u32, |number, digit| {
                    number.saturating_mul(10).saturating_add(digit)
                });
                ReadBlock::List {
                    start: (kind == OrderedList).then_some(number),
                    items: node
                        .children_of(ListItem)
                        .map(|item| self.item(item))
                        .collect(),
                }
            }
            HorizontalRule => ReadBlock::Rule,
            FencedCode | CodeBlock => self.code(node),
            Table => self.table(node),
            DisplayMath => {
                let lines = node.children_of(DisplayMathText);
                let lines: Vec<_> = lines
                    .map(|line| self.source(line.from(), line.to()))
                    .collect();
                ReadBlock::Math {
                    latex: lines.join("\n"),
                    closed: node.children_of(DisplayMathMark).count() == 2,
                }
            }
            DefinitionList => ReadBlock::Definitions(
                node.children()
                    .filter_map(|child| match child.kind() {
                        DefinitionTerm => Some(Definition::Term(self.whole(child))),
                        DefinitionDescription => Some(Definition::Description(self.blocks(child))),
                        _ => None,
                    })
                    .collect(),
            ),
            FootnoteDefinition => {
                match self.resolved.notes.get(&(node.from() - self.base)) {
                    Some(&number) => ReadBlock::Footnote {
                        number,
                        blocks: self.blocks(node),
                    },
                    // Nothing refers to it, or it repeats an earlier label.
                    None => return None,
                }
            }
            CustomContainer => self.container(node),
            HTMLBlock | Frontmatter => ReadBlock::Source(self.source(node.from(), node.to())),
            _ => return None,
        })
    }

    fn heading(&self, node: Node) -> Text {
        let mut marks = node.children_of(NodeKind::HeaderMark);
        let (first, last) = (marks.next(), marks.last());
        let Some(first) = first else {
            return self.whole(node);
        };
        match first.from() == node.from() {
            true => self.read(node, first.to(), last.map_or(node.to(), |mark| mark.from())),
            false => self.read(node, node.from(), first.from()),
        }
    }

    fn quote(&self, node: Node) -> ReadBlock {
        let first = node
            .children()
            .find(|child| child.kind() != NodeKind::QuoteMark);
        let first = first.filter(|first| first.kind() == NodeKind::Paragraph);
        if let Some(first) = first {
            let line = self.text[first.range()].split(|&unit| unit == b'\n' as u16);
            let line = String::from_utf16_lossy(line.into_iter().next().unwrap_or_default());
            let name = line
                .trim_end()
                .strip_prefix("[!")
                .and_then(|line| line.strip_suffix(']'));
            let known = ["NOTE", "TIP", "IMPORTANT", "WARNING", "CAUTION"];
            if let Some(name) = name.filter(|name| known.contains(name)) {
                let from = (first.from() + line.encode_utf16().count() + 1).min(first.to());
                let text = self.read(first, from, first.to());
                let mut blocks = Vec::new();
                if !text.0.is_empty() {
                    blocks.push(ReadBlock::Paragraph(text));
                }
                let rest = node.children().filter(|child| child.from() >= first.to());
                blocks.extend(rest.filter_map(|child| self.block(child)));
                return ReadBlock::Callout {
                    kind: name.to_ascii_lowercase(),
                    title: None,
                    blocks,
                };
            }
        }
        ReadBlock::Quote(self.blocks(node))
    }

    fn item(&self, node: Node) -> ListItem {
        let task = node.child(NodeKind::Task);
        let marker = task.and_then(|task| task.child(NodeKind::TaskMarker));
        ListItem {
            task: marker.map(|marker| {
                let source = self.source(marker.from(), marker.to());
                source.contains(['x', 'X'])
            }),
            blocks: self.blocks(node),
        }
    }

    fn code(&self, node: Node) -> ReadBlock {
        let lines = node.children_of(NodeKind::CodeText);
        let lines: Vec<_> = lines
            .map(|line| self.source(line.from(), line.to()))
            .collect();
        let info = node.child(NodeKind::CodeInfo);
        let info = info.map(|info| self.source(info.from(), info.to()));
        let language = info
            .as_deref()
            .and_then(|info| info.split_whitespace().next());
        ReadBlock::Code {
            language: language.map(str::to_owned),
            code: lines.join("\n"),
            closed: node.kind() == NodeKind::CodeBlock
                || node.children_of(NodeKind::CodeMark).count() == 2,
        }
    }

    fn container(&self, node: Node) -> ReadBlock {
        let name = node.child(NodeKind::ContainerName);
        let title = node.child(NodeKind::ContainerTitle);
        let read = |node: Node| self.source(node.from(), node.to());
        ReadBlock::Callout {
            kind: name.map(read).unwrap_or_default().to_lowercase(),
            title: title.map(read).filter(|title| !title.trim().is_empty()),
            blocks: self.blocks(node),
        }
    }

    fn table(&self, node: Node) -> ReadBlock {
        let delimiter = node.child(NodeKind::TableDelimiter);
        let delimiter = delimiter.map(|node| self.source(node.from(), node.to()));
        let delimiter = delimiter.unwrap_or_default();
        let columns = delimiter.trim();
        let columns = columns.strip_prefix('|').unwrap_or(columns);
        let columns = columns.strip_suffix('|').unwrap_or(columns);
        let aligns: Vec<_> = columns
            .split('|')
            .map(str::trim)
            .map(
                |column| match (column.starts_with(':'), column.ends_with(':')) {
                    (true, true) => ColumnAlign::Center,
                    (false, true) => ColumnAlign::Right,
                    _ => ColumnAlign::Left,
                },
            )
            .collect();
        let row = |row: Node| {
            let mut cells: Vec<_> = row
                .children_of(NodeKind::TableCell)
                .take(aligns.len())
                .map(|cell| self.whole(cell))
                .collect();
            cells.resize(aligns.len(), Text::default());
            cells
        };
        ReadBlock::Table {
            header: node
                .child(NodeKind::TableHeader)
                .map(row)
                .unwrap_or_default(),
            rows: node.children_of(NodeKind::TableRow).map(row).collect(),
            aligns,
        }
    }
}
