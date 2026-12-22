use std::{collections::HashMap, time::Instant};

use super::{
    layout::{Body, Target},
    *,
};

const SAMPLE: &str = include_str!("../samples/reading.md");
const ALWAYS: Duration = Duration::from_secs(60);

/// A text laid out without a window.
struct Desk {
    reader: Reader,
    system: TextSystem,
    placed: Vec<Placed>,
}

impl Desk {
    fn new(source: &str) -> Desk {
        let mut desk = Desk {
            reader: Reader::default(),
            system: TextSystem::new(),
            placed: Vec::new(),
        };
        desk.reader.append(source);
        desk.lay_out();
        desk
    }

    fn lay_out(&mut self) {
        self.reader.advance(ALWAYS);
        let dark = false;
        let palette = Palette::new(quirekit_ui::Colors::scheme(dark));
        let old = std::mem::take(&mut self.placed);
        let mut y = 0.;
        for (index, block) in self.reader.blocks().iter().enumerate() {
            let before = old.get(index);
            let laid = match before {
                Some(placed) if Arc::ptr_eq(&placed.block, block) => placed.laid.clone(),
                _ => {
                    let setting = Setting {
                        bare: false,
                        system: &mut self.system,
                        palette,
                        folds: &HashMap::new(),
                        images: &HashMap::new(),
                    };
                    let before = before.map(|placed| &*placed.laid);
                    Rc::new(lay_out(block, 632., setting, before))
                }
            };
            let height = laid.height;
            let block = block.clone();
            let stale = false;
            self.placed.push(Placed {
                block,
                laid,
                y,
                stale,
            });
            y += height;
        }
    }

    fn copied(&self) -> String {
        let (from, to) = select::ends(&self.placed).unwrap();
        select::copied(&self.placed, from, to)
    }
}

#[test]
fn copied_text_keeps_its_structure() {
    for (source, copied) in [
        ("# A\n\nb **c** `d`中\n\ne", "A\n\nb c d中\n\ne"),
        ("- a\n- b\n  - c\n\n1. d", "a\nb\nc\n\nd"),
        ("| a | b |\n| - | - |\n| c | d |", "a\tb\nc\td"),
        ("```rust\nlet a;\n\nb\n```", "let a;\n\nb"),
        ("文字 $x^2$ 与\n\n$$\ny\n$$", "文字 $x^2$ 与\n\n$$\ny\n$$"),
        ("![图](https://a.co/x.png)", "图"),
    ] {
        assert_eq!(Desk::new(source).copied(), copied, "{source}");
    }
}

#[test]
fn a_part_of_a_leaf_is_copied() {
    let desk = Desk::new("ab `cd` $x$ 完");
    let leaf = &desk.placed[0].laid.leaves[0];
    let text = leaf.text().to_owned();
    let at = |part: &str| text[..text.find(part).unwrap()].encode_utf16().count();
    assert_eq!(leaf.copied(at("b")..at("d")), "b c");
    assert_eq!(leaf.copied(at("d")..at("完")), "d $x$ ");
}

/// Spaces between inline code and text around it decide where lines break;
/// the code itself takes the space the web gives it.
#[test]
fn inline_code_has_room_beside_it() {
    let width = |source: &str| {
        let desk = Desk::new(source);
        let mut system = TextSystem::new();
        text::natural_width(&desk.placed[0].laid.leaves[0].paragraph(&mut system))
    };
    let room = width("中`code`中") - width("中中");
    let code = width("`code`");
    assert!((room - code).abs() < 0.1, "{room} {code}");
}

#[test]
fn sizes_match_the_web() {
    // The web's sizes were measured in a browser on macOS, in its fonts.
    let fonts = quirekit_text::installed_fonts();
    if !fonts.iter().any(|font| font.family == "PingFang SC") {
        eprintln!("skipped: the system has no PingFang SC");
        return;
    }
    let desk = Desk::new(SAMPLE);
    let heights: Vec<_> = desk
        .placed
        .iter()
        .map(|placed| placed.laid.height)
        .collect();
    // Heading, paragraph, heading, bulleted list, numbered list.
    for (index, (own, web)) in heights.iter().zip([36., 66., 28., 100., 126.]).enumerate() {
        assert!((own - web).abs() < 1.5, "block {index}: {own} {web}");
    }
}

#[test]
fn links_know_where_they_lead() {
    let desk = Desk::new("[a **b**](https://x.co) [^1]\n\n[^1]: n");
    let links = &desk.placed[0].laid.leaves[0].links;
    let address = Target::Address("https://x.co".to_owned());
    assert_eq!(links[0], (0..3, address));
    assert_eq!(links[1].1, Target::Note(1));
    let back = &desk.placed[1].laid.leaves[0].links;
    assert_eq!(back[0].1, Target::NoteUse(1));
}

/// Text that has arrived keeps its layout; within the last block only what
/// changed is set again.
#[test]
fn an_arriving_answer_keeps_what_is_laid_out() {
    let mut desk = Desk::new("");
    desk.reader.set_open(true);
    let characters: Vec<char> = SAMPLE.chars().collect();
    for piece in characters.chunks(4) {
        let before: Vec<_> = desk
            .placed
            .iter()
            .map(|placed| placed.laid.clone())
            .collect();
        desk.reader.append(&piece.iter().collect::<String>());
        desk.lay_out();
        let same = before.iter().zip(&desk.placed);
        let same = same
            .filter(|(before, now)| Rc::ptr_eq(before, &now.laid))
            .count();
        assert!(same + 4 >= before.len(), "{same} of {}", before.len());
    }
    desk.reader.set_open(false);
    desk.lay_out();
    assert_eq!(desk.copied(), Desk::new(SAMPLE).copied());

    let mut desk = Desk::new("- 第一项\n- 第二");
    let paragraph = |desk: &Desk, leaf: usize| match &desk.placed[0].laid.leaves[leaf].body {
        Body::Text(_, paragraph) => paragraph.clone(),
        Body::Line(..) => panic!("not text"),
    };
    let first = paragraph(&desk, 0);
    desk.reader.append("项");
    desk.lay_out();
    assert!(Rc::ptr_eq(&first, &paragraph(&desk, 0)));
}

/// `cargo test --release -p quirekit-ui prose_speed -- --ignored --nocapture`
#[test]
#[ignore = "measures"]
fn prose_speed() {
    let section = include_str!("../../quirekit-markdown/benches/section.md");
    let mut desk = Desk::new("");
    for times in [10, 100] {
        let source = section.repeat(times);
        desk.reader.update(&source);
        desk.reader.advance(ALWAYS);
        desk.placed.clear();
        let start = Instant::now();
        desk.lay_out();
        let count = source.chars().count();
        eprintln!("{count} characters: laid out in {:?}", start.elapsed());
    }
    let code = format!(
        "```rust\n{}",
        "fn a(b: usize) -> usize { b + 1 }\n".repeat(2000)
    );
    for (name, source) in [("text", section.repeat(10)), ("code", code)] {
        let characters: Vec<char> = source.chars().collect();
        let mut desk = Desk::new("");
        desk.reader.set_open(true);
        let mut times = Vec::new();
        for piece in characters.chunks(12) {
            let start = Instant::now();
            desk.reader.append(&piece.iter().collect::<String>());
            desk.lay_out();
            if let Some(leaf) = desk
                .placed
                .last()
                .and_then(|placed| placed.laid.leaves.last())
            {
                leaf.paragraph(&mut desk.system);
            }
            times.push(start.elapsed());
        }
        let total: Duration = times.iter().sum();
        times.sort();
        let (middle, most) = (times[times.len() / 2], times[times.len() * 99 / 100]);
        eprintln!(
            "{name}, {} characters in steps of 12: {total:?}, median {middle:?}, 99% {most:?}",
            characters.len()
        );
    }
}

/// Symbols that answers are full of have glyphs.
#[cfg(target_os = "macos")]
#[test]
fn symbols_are_not_missing() {
    let symbols = "↩↵⌘→←⇒⇔✓✔✗✘★☆●○■□▶◆•…≥≤≠≈×÷∞∑√①②⑩☑☐⚠ℹ⏱✅❌😀👍🏽🇨🇳☀️";
    let mut system = TextSystem::new();
    for source in [symbols.to_owned(), format!("`{symbols}`")] {
        for symbol in symbols.chars() {
            let source = source.replace(symbols, &symbol.to_string());
            let desk = Desk::new(&source);
            let paragraph = desk.placed[0].laid.leaves[0].paragraph(&mut system);
            let mut glyphs = paragraph.runs().iter().flat_map(|run| &run.glyphs);
            assert!(glyphs.all(|glyph| glyph.0 != 0), "{source}");
        }
    }
}

/// Emoji take the room they are drawn in, however many characters they are.
#[cfg(target_os = "macos")]
#[test]
fn emoji_do_not_cover_what_follows() {
    let mut system = TextSystem::new();
    for emoji in ["✅", "😀", "👍🏽", "🇨🇳", "☀️", "👨‍👩‍👧"] {
        let desk = Desk::new(&format!("{emoji}后"));
        let paragraph = desk.placed[0].laid.leaves[0].paragraph(&mut system);
        let after = paragraph.runs().last().unwrap().glyphs[0].1;
        assert!((18. ..19.5).contains(&after), "{emoji}: {after}");
    }
}

/// Code that takes turns with a shared highlighter keeps its own colors.
#[test]
fn code_blocks_do_not_mix_their_colors() {
    let first = "let a = 1; // one\n\"two\"";
    let second = "/* a\nb */ fn c() {}\n'd'";
    let inks = |desk: &Desk, system: &mut TextSystem, block: usize, line: usize| -> Vec<u32> {
        let leaf = &desk.placed[block].laid.leaves[line];
        let paragraph = leaf.paragraph(system);
        paragraph.runs().iter().map(|run| run.ink.0).collect()
    };
    let both = Desk::new(&format!("```rust\n{first}\n```\n\n```rust\n{second}\n```"));
    let mut shared = TextSystem::new();
    for (line, block) in [(0, 1), (0, 0), (1, 1), (1, 0), (2, 1)] {
        let alone = Desk::new(&format!("```rust\n{}\n```", [first, second][block]));
        let expected = inks(&alone, &mut TextSystem::new(), 0, line);
        assert_eq!(inks(&both, &mut shared, block, line), expected);
    }
    assert_eq!(shared.colors.len(), 1);
}
