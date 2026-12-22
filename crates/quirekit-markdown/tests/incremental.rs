//! Every incremental parse must give the tree that parsing the whole text
//! again gives.

use std::time::Duration;

use quirekit_markdown::{MarkdownStream, Parser, Syntax, Tree};

/// A small generator, so that failures repeat.
struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % limit.max(1)
    }

    fn pick<'a>(&mut self, from: &[&'a str]) -> &'a str {
        from[self.below(from.len())]
    }
}

/// Pieces that open, continue and close every construct.
const PIECES: &[&str] = &[
    "\n",
    "\n",
    "\n",
    "\n\n",
    "\n\n",
    "\n\n\n",
    " ",
    "  ",
    "    ",
    "\t",
    "> ",
    "> > ",
    ">",
    "- ",
    "* ",
    "+ ",
    "1. ",
    "2) ",
    "10. ",
    "-",
    "---",
    "***",
    "===",
    "+++",
    "# ",
    "## ",
    " ##",
    "```",
    "```js\n",
    "~~~",
    "`",
    "``",
    "$$",
    "$",
    "$x$",
    "::: tip",
    ":::",
    ":::: details 标题",
    "::::",
    ": ",
    "~ ",
    ": 说明",
    "[^1]: ",
    "[^1]",
    "^[",
    "[a]: /b",
    "[b]: </c> \"t\"",
    "[a]",
    "[b][a]",
    "[",
    "]",
    "](/u)",
    "![",
    "(",
    ")",
    "| a | b |",
    "| --- | :-: |",
    "|",
    "| - |",
    "[ ] ",
    "[x] ",
    "*",
    "**",
    "_",
    "~~",
    "~",
    "^",
    "==",
    "++",
    "\\",
    "&amp;",
    "<div>",
    "</div>",
    "<!--",
    "-->",
    "<b>",
    "<script>",
    "</script>",
    "https://a.co/b",
    "a@b.co",
    "word",
    "文字",
    "。",
    "😀",
    "a",
    "Term",
];

fn document(random: &mut Random, pieces: usize) -> String {
    (0..pieces).map(|_| random.pick(PIECES)).collect()
}

fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn describe(tree: &Tree) -> String {
    let mut result = String::new();
    tree.walk(|node| {
        result.push_str(&format!("{node:?} "));
        true
    });
    result
}

fn check(stream: &MarkdownStream, parser: &Parser, seed: u64, step: usize, before: &str) {
    let fresh = parser.parse(&stream.text().to_vec(), &[]);
    if *stream.tree() != fresh {
        panic!(
            "seed {seed}, step {step}\nbefore {before:?}\nafter  {:?}\nfresh       {}\nincremental {}",
            stream.slice(0..stream.text().len()),
            describe(&fresh),
            describe(stream.tree()),
        );
    }
}

/// Edits documents at random places, at times before the last parse ended.
fn edit(seeds: std::ops::Range<u64>, pieces: usize, edits: usize, syntax: &Syntax) {
    let parser = Parser::new(syntax.clone());
    for seed in seeds {
        let mut random = Random(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let mut stream = MarkdownStream::new(parser.clone());
        stream.append(&document(&mut random, pieces));
        stream.finish();
        check(&stream, &parser, seed, 0, "");
        for step in 1..=edits {
            let before = stream.slice(0..stream.text().len());
            let length = stream.text().len();
            let from = random.below(length + 1);
            let removed = if random.below(2) == 0 {
                0
            } else {
                random.below(12)
            };
            let count = random.below(4);
            let inserted = document(&mut random, count);
            stream.replace(from..(from + removed).min(length), &inserted);
            if random.below(3) == 0 {
                // Leaves a partly finished parse for the next edit to keep.
                stream.advance(Duration::ZERO);
                continue;
            }
            stream.finish();
            check(&stream, &parser, seed, step, &before);
        }
    }
}

#[test]
fn small_documents_edited_anywhere() {
    edit(0..400, 24, 12, &Syntax::extended());
}

#[test]
fn long_documents_edited_anywhere() {
    edit(1000..1030, 900, 30, &Syntax::extended());
}

#[test]
fn documents_without_extensions_edited_anywhere() {
    edit(2000..2100, 40, 12, &Syntax::commonmark());
    edit(2100..2200, 40, 12, &Syntax::github());
}

/// Adds text in pieces of random size, as an answer arrives.
#[test]
fn text_arriving_in_pieces() {
    let parser = Parser::default();
    let samples = include_str!("data/samples.md");
    let mut documents: Vec<String> = samples
        .split("<!-- sample: ")
        .filter_map(|part| part.split_once("-->\n"))
        .map(|(_, text)| text.to_owned())
        .collect();
    for seed in 1..60 {
        documents.push(document(&mut Random(seed * 7919), 80));
    }
    for (seed, text) in documents.iter().enumerate() {
        let characters: Vec<char> = text.chars().collect();
        let mut random = Random(seed as u64 + 1);
        let mut stream = MarkdownStream::new(parser.clone());
        let mut at = 0;
        let mut step = 0;
        while at < characters.len() {
            let end = (at + 1 + random.below(9)).min(characters.len());
            stream.append(&characters[at..end].iter().collect::<String>());
            at = end;
            step += 1;
            if random.below(4) == 0 {
                stream.advance(Duration::ZERO);
                continue;
            }
            stream.finish();
            check(&stream, &parser, seed as u64, step, "");
        }
        stream.finish();
        assert_eq!(*stream.tree(), parser.parse(&units(text), &[]));
    }
}

#[test]
fn line_breaks_split_between_pieces() {
    let mut stream = MarkdownStream::default();
    for chunk in ["a\r", "\nb\r", "", "\n\rc\r\n", "\n", "d"] {
        stream.append(chunk);
    }
    assert_eq!(stream.slice(0..stream.text().len()), "a\nb\n\n\nc\n\nd");
    let mut whole = MarkdownStream::default();
    whole.update("a\r\nb\r\n\rc\r\n\nd");
    assert_eq!(whole.slice(0..whole.text().len()), "a\nb\n\nc\n\nd");
}

/// An edit keeps the blocks around it, so their ids stay equal.
#[test]
fn unchanged_blocks_keep_their_identity() {
    let text: String = (0..3000)
        .map(|n| format!("段落 {n}\n\n- a\n- b\n\n"))
        .collect();
    let mut stream = MarkdownStream::default();
    stream.append(&text);
    let ids = |stream: &MarkdownStream| -> Vec<_> {
        let root = stream.tree().root();
        root.children().map(|node| node.block_id()).collect()
    };
    stream.finish();
    let before = ids(&stream);
    stream.replace(20_000..20_000, "x");
    stream.finish();
    let after = ids(&stream);
    let same = before.iter().filter(|id| after.contains(id)).count();
    assert!(before.len() - same <= 4, "{} of {}", same, before.len());
}

/// A definition that arrives last turns earlier brackets into links, and only
/// the blocks that mention it are parsed again.
#[test]
fn late_definitions() {
    let mut stream = MarkdownStream::default();
    stream.append(&format!(
        "[late]\n\n{0}[other]\n\n{0}",
        "text\n\n".repeat(500)
    ));
    stream.finish();
    let other = |stream: &MarkdownStream| {
        let root = stream.tree().root();
        root.children().nth(501).and_then(|node| node.block_id())
    };
    let before = other(&stream);
    assert!(before.is_some());
    stream.append("[Late]: /x");
    stream.finish();
    let first = stream.tree().root().children().next();
    let link = first.and_then(|node| node.children().next());
    assert_eq!(link.map(|node| node.kind().name()), Some("Link"));
    assert_eq!(other(&stream), before);
}

/// Deeply nested input neither overflows the stack nor takes forever.
#[test]
fn hostile_input() {
    let many = 20_000;
    for text in [
        ">".repeat(many),
        "- ".repeat(many),
        "[".repeat(many),
        "![".repeat(many) + &"](a)".repeat(many),
        "*a ".repeat(many),
        "*a **a ".repeat(many / 2),
        "a* ".repeat(many),
        "*a ".repeat(many / 2) + &"b* ".repeat(many / 2),
        "`".repeat(many),
        " ".repeat(many),
        "^[".repeat(many / 2) + &"]".repeat(many / 2),
        "::: tip\n".repeat(many / 4),
        "|".repeat(many) + "\n" + &"-|".repeat(many),
    ] {
        let mut stream = MarkdownStream::default();
        stream.append(&text);
        assert_eq!(stream.finish().len(), text.len());
    }
}
