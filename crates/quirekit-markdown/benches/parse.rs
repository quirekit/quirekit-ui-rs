//! Times the parser on the same documents as the web parser is timed on. Run with `cargo bench -p quirekit-markdown`.

use std::{hint::black_box, time::Instant};

use quirekit_markdown::{MarkdownStream, Parser};

const SECTION: &str = include_str!("section.md");

/// The median time of `rounds` runs, in microseconds.
fn median(rounds: usize, mut run: impl FnMut()) -> f64 {
    let mut times: Vec<f64> = (0..rounds)
        .map(|_| {
            let start = Instant::now();
            run();
            start.elapsed().as_secs_f64() * 1e6
        })
        .collect();
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

fn main() {
    let parser = Parser::default();
    for sections in [10, 100, 1000] {
        let source = SECTION.repeat(sections);
        let text: Vec<u16> = source.encode_utf16().collect();
        println!("{} units", text.len());
        let whole = median(20, || {
            black_box(parser.parse(&text, &[]));
        });
        println!("  whole   {whole:>10.1} µs");

        let mut stream = MarkdownStream::new(parser.clone());
        stream.append(&source);
        stream.finish();
        let middle = text.len() / 2;
        let mut round = 0;
        let edit = median(200, || {
            if round % 2 == 0 {
                stream.replace(middle..middle, "x");
            } else {
                stream.replace(middle..middle + 1, "");
            }
            round += 1;
            black_box(stream.finish());
        });
        println!("  edit    {edit:>10.1} µs");

        let end = stream.text().len();
        let mut round = 0;
        let append = median(200, || {
            if round % 2 == 0 {
                stream.append("one more piece ");
            } else {
                stream.replace(end..end + 15, "");
            }
            round += 1;
            black_box(stream.finish());
        });
        println!("  append  {append:>10.1} µs");
    }

    let source = SECTION.repeat(40);
    let units: Vec<char> = source.chars().collect();
    let answer = median(5, || {
        let mut stream = MarkdownStream::new(parser.clone());
        for piece in units.chunks(12) {
            stream.append(&piece.iter().collect::<String>());
            stream.finish();
        }
        black_box(stream.tree());
    });
    println!(
        "answer of {} units in pieces of 12",
        source.encode_utf16().count()
    );
    println!("  in all  {answer:>10.1} µs");
}
