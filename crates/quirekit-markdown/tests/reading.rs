use std::{sync::Arc, time::Duration};

use quirekit_markdown::reading::{Inline, Marks, ReadBlock, Reader, Text};

const ALWAYS: Duration = Duration::from_secs(60);

fn read(source: &str) -> Vec<Arc<ReadBlock>> {
    let mut reader = Reader::default();
    reader.update(source);
    assert!(reader.advance(ALWAYS));
    reader.blocks().to_vec()
}

/// What an unfinished answer shows.
fn partial(source: &str) -> Vec<Arc<ReadBlock>> {
    let mut reader = Reader::default();
    reader.set_open(true);
    reader.update(source);
    reader.advance(ALWAYS);
    reader.blocks().to_vec()
}

/// Text with its styles in letters: `b[bold]`.
fn show(text: &Text) -> String {
    let pieces = text.0.iter().map(|piece| {
        let content = match &piece.content {
            Inline::Text(text) => text.clone(),
            Inline::Code(code) => format!("`{code}`"),
            Inline::Math(latex) => format!("${latex}$"),
            Inline::Image { url, alt } => format!("!{alt}({url})"),
            Inline::Footnote(number) => format!("^{number}"),
            Inline::Break => "/".to_owned(),
        };
        let names = [
            (Marks::BOLD, "b"),
            (Marks::ITALIC, "i"),
            (Marks::STRIKE, "s"),
            (Marks::UNDERLINE, "u"),
            (Marks::HIGHLIGHT, "h"),
            (Marks::SUBSCRIPT, "sub"),
            (Marks::SUPERSCRIPT, "sup"),
        ];
        let set = names.iter().filter(|(mark, _)| piece.marks.contains(*mark));
        let names: String = set.map(|(_, name)| *name).collect();
        let shown = match names.is_empty() {
            true => content,
            false => format!("{names}[{content}]"),
        };
        match &piece.link {
            Some(link) => format!("<{shown}|{}>", link.url),
            None => shown,
        }
    });
    pieces.collect()
}

fn paragraph(blocks: &[Arc<ReadBlock>]) -> String {
    match blocks.last().map(|block| &**block) {
        Some(ReadBlock::Paragraph(text) | ReadBlock::Heading { text, .. }) => show(text),
        other => panic!("not a paragraph: {other:?}"),
    }
}

#[test]
fn inline_styles() {
    for (source, shown) in [
        ("**粗** *斜* ***both*** ~~s~~", "b[粗] i[斜] bi[both] s[s]"),
        ("==h== ++u++ H~2~O x^2^", "h[h] u[u] Hsub[2]O xsup[2]"),
        ("`` a`b `` &amp; \\*", "`a`b` & *"),
        ("中文\n换行 and\nEnglish  text", "中文换行 and English text"),
        ("a  \nb<br>c", "a/b/c"),
        ("H<sub>2</sub>O <b>x</b> <u>y", "Hsub[2]O b[x] <u>y"),
        (
            "$a+b$ 与 ![图](https://a.co/x.png)",
            "$a+b$ 与 !图(https://a.co/x.png)",
        ),
        ("> a\n> **b**", "a b[b]"),
    ] {
        let blocks = read(source);
        let shown_now = match &*blocks[0] {
            ReadBlock::Quote(inner) => paragraph(&[Arc::new(inner[0].clone())]),
            _ => paragraph(&blocks),
        };
        assert_eq!(shown_now, shown, "{source}");
    }
}

#[test]
fn links_lead_only_to_known_schemes() {
    for (source, shown) in [
        (
            "[a **b**](https://x.co/中 \"t\")",
            "<a |https://x.co/%E4%B8%AD><b[b]|https://x.co/%E4%B8%AD>",
        ),
        ("[a](javascript:alert(1))", "[a](javascript:alert(1))"),
        ("[a](file:///etc/passwd)", "[a](file:///etc/passwd)"),
        ("[a](docs/a.md)", "a"),
        (
            "www.a.co x@y.co",
            "<www.a.co|http://www.a.co> <x@y.co|mailto:x@y.co>",
        ),
        (
            "[A b]\n\n[a  B]: https://x.co\n\n[a b]",
            "<a b|https://x.co>",
        ),
    ] {
        assert_eq!(paragraph(&read(source)), shown, "{source}");
    }
}

#[test]
fn footnotes_are_numbered_by_use() {
    let blocks = read("x[^b] y[^a] z[^none]\n\n[^a]: first\n\n[^b]: second\n\n[^c]: unused");
    let ReadBlock::Paragraph(text) = &*blocks[0] else {
        panic!("{blocks:?}");
    };
    assert_eq!(show(text), "x^1 y^2 z[^none]");
    let numbers: Vec<_> = blocks[1..]
        .iter()
        .map(|block| match &**block {
            ReadBlock::Footnote { number, .. } => *number,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(numbers, [2, 1]);
}

#[test]
fn callouts_and_containers() {
    for (source, kind, title, count) in [
        ("> [!WARNING]\n> text\n>\n> more", "warning", None, 2),
        ("::: tip 标题\ntext\n:::", "tip", Some("标题"), 1),
        ("::: info\ntext", "info", None, 1),
    ] {
        let blocks = read(source);
        let ReadBlock::Callout {
            kind: k,
            title: t,
            blocks,
        } = &*blocks[0]
        else {
            panic!("{blocks:?}");
        };
        assert_eq!(
            (k.as_str(), t.as_deref(), blocks.len()),
            (kind, title, count)
        );
    }
}

#[test]
fn unfinished_text_already_looks_as_it_will() {
    for (source, shown) in [
        ("**粗", "b[粗]"),
        ("**粗*", "b[粗]"),
        ("a **b *c", "a b[b ]bi[c]"),
        ("***x", "bi[x]"),
        ("看 `co", "看 `co`"),
        ("~~s", "s[s]"),
        ("**a [标", "b[a]"),
        ("[标题](https://exa", "<标题|>"),
        ("图 ![a](http", "图"),
        ("公式 $\\frac{a}", "公式"),
        ("价格 $5 起", "价格 $5 起"),
        ("2 * 3", "2 * 3"),
        ("2*3", "2*3"),
        ("a_b", "a_b"),
        ("i++ 与 a == b", "i++ 与 a == b"),
        ("text\n-", "text"),
        ("**a\n-", "b[a]"),
        ("text\n\n#", "text"),
        ("text\n\n1", "text"),
        ("text\n\n```", "text"),
        ("text\n\n| a | b", "text"),
        ("## 标 **题", "标 b[题]"),
    ] {
        assert_eq!(paragraph(&partial(source)), shown, "{source}");
    }
    for source in ["| a | b |\n", "| a | b |\n|", "| a | b |\n| --- | -"] {
        let blocks = partial(source);
        let ReadBlock::Table { aligns, rows, .. } = &*blocks[0] else {
            panic!("{source}: {blocks:?}");
        };
        assert_eq!((aligns.len(), rows.len()), (2, 0));
    }
    let blocks = partial("```rust\nlet a;\n``");
    let code = ReadBlock::Code {
        language: Some("rust".to_owned()),
        code: "let a;".to_owned(),
        closed: false,
    };
    assert_eq!(*blocks[0], code);
}

/// Every step of an arriving answer equals reading it at once, and finished
/// blocks stay the same objects.
#[test]
fn an_arriving_answer() {
    let source = include_str!("../benches/section.md").repeat(2);
    let characters: Vec<char> = source.chars().collect();
    let mut reader = Reader::default();
    reader.set_open(true);
    let mut arrived = String::new();
    let mut kept = 0;
    for piece in characters.chunks(5) {
        let piece: String = piece.iter().collect();
        arrived.push_str(&piece);
        reader.append(&piece);
        let before = reader.blocks().to_vec();
        assert!(reader.advance(ALWAYS));
        assert_eq!(reader.blocks(), partial(&arrived), "{arrived:?}");
        let same = before.iter().zip(reader.blocks());
        let same = same.filter(|(a, b)| Arc::ptr_eq(a, b)).count();
        kept += usize::from(same + 3 >= before.len());
    }
    // A late definition or footnote may change earlier blocks, rarely.
    assert!(kept * 100 >= characters.len() / 5 * 98, "{kept}");
    reader.set_open(false);
    reader.advance(ALWAYS);
    assert_eq!(reader.blocks(), read(&source));
}
