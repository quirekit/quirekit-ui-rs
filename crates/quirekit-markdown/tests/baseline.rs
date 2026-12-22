//! Compares every node with what the web parser gave for the same samples.

use quirekit_markdown::{Parser, Syntax, Tree};
use serde::Deserialize;

#[derive(Deserialize)]
struct Baseline {
    names: Vec<String>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    syntax: String,
    source: String,
    nodes: Vec<usize>,
}

type Nodes = Vec<(String, usize, usize)>;

fn nodes(tree: &Tree) -> Nodes {
    let mut nodes = Vec::new();
    tree.walk(|node| {
        nodes.push((node.kind().name().to_owned(), node.from(), node.to()));
        true
    });
    nodes
}

fn parse(syntax: &str, source: &str) -> Nodes {
    let syntax = match syntax {
        "commonmark" => Syntax::commonmark(),
        "github" => Syntax::github(),
        _ => Syntax::extended(),
    };
    let text: Vec<u16> = source.encode_utf16().collect();
    nodes(&Parser::new(syntax).parse(&text, &[]))
}

fn difference(case: &str, syntax: &str, source: &str, expected: &Nodes) -> Option<String> {
    let actual = parse(syntax, source);
    let at =
        (0..actual.len().max(expected.len())).find(|&at| actual.get(at) != expected.get(at))?;
    let around = |nodes: &Nodes| {
        let nodes = nodes.iter().skip(at.saturating_sub(2)).take(6);
        nodes
            .map(|(name, from, to)| format!("{name}[{from}..{to}]"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let short: String = source.chars().take(160).collect();
    Some(format!(
        "{case} ({syntax})\n  {short:?}\n  web:    {}\n  native: {}",
        around(expected),
        around(&actual)
    ))
}

#[test]
fn equals_the_web_parser() {
    let data = include_bytes!("data/baseline.json.deflate");
    let json = miniz_oxide::inflate::decompress_to_vec(data).expect("a deflated file");
    let baseline: Baseline = serde_json::from_slice(&json).expect("a baseline");
    let mut differences = Vec::new();
    for case in &baseline.cases {
        let (nodes, _) = case.nodes.as_chunks::<3>();
        let expected = nodes
            .iter()
            .map(|&[name, from, length]| (baseline.names[name].clone(), from, from + length))
            .collect();
        differences.extend(difference(
            &case.name,
            &case.syntax,
            &case.source,
            &expected,
        ));
    }
    assert!(
        differences.is_empty(),
        "{} of {} differ:\n{}",
        differences.len(),
        baseline.cases.len(),
        differences.join("\n")
    );
}

/// With the extended syntax, the web parser keeps `[text]` in a task as a link
/// when nothing defines the label, and as text everywhere else. The native parser does the latter.
fn without_undefined_links(source: &str, nodes: &Nodes) -> Nodes {
    let text: Vec<u16> = source.encode_utf16().collect();
    let tasks: Vec<_> = nodes.iter().filter(|node| node.0 == "Task").collect();
    let undefined: Vec<_> = nodes
        .iter()
        .filter(|(name, from, to)| {
            let marks = nodes.iter().filter(|mark| {
                mark.0.starts_with("Link") && mark.0 != "Link" && mark.1 >= *from && mark.2 <= *to
            });
            name == "Link"
                && marks.count() == 2
                && tasks.iter().any(|task| task.1 <= *from && *to <= task.2)
                && !source.contains(&format!("{}:", String::from_utf16_lossy(&text[*from..*to])))
        })
        .collect();
    let kept = nodes.iter().filter(|(name, from, to)| {
        !name.starts_with("Link")
            || !undefined
                .iter()
                .any(|link| link.1 <= *from && *to <= link.2)
    });
    kept.cloned().collect()
}

/// Compares every Markdown file of the web repository, once the web parser
/// has exported its trees for all of them.
#[test]
#[ignore = "needs an export that is not kept"]
fn equals_the_web_parser_on_every_document() {
    #[derive(Deserialize)]
    struct Document {
        name: String,
        syntax: String,
        source: String,
        nodes: Nodes,
    }
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../target/markdown-baseline.json"
    );
    let json = std::fs::read(path).expect("an export");
    let documents: Vec<Document> = serde_json::from_slice(&json).expect("a baseline");
    let differences: Vec<String> = documents
        .iter()
        .filter_map(|case| {
            let expected = match case.syntax.as_str() {
                "extended" => without_undefined_links(&case.source, &case.nodes),
                _ => case.nodes.clone(),
            };
            difference(&case.name, &case.syntax, &case.source, &expected)
        })
        .collect();
    assert!(
        differences.is_empty(),
        "{} of {} differ:\n{}",
        differences.len(),
        documents.len(),
        differences.join("\n")
    );
}
