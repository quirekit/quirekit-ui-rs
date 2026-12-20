//! Keeps the text of every control in the language files, and the languages whole.
use super::*;
use crate::IconName;
use std::{fs, path::Path};

/// Chinese characters and the punctuation that goes with them.
fn is_chinese(c: char) -> bool {
    matches!(c, '\u{2e80}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{ff00}'..='\u{ffef}')
}

/// Files that hold the names and words of a language.
const LANGUAGES: [&str; 3] = ["locale/zh.rs", "icons/generated.rs", "emoji/catalog.rs"];

/// Reads file names, which is not text that shows.
const VERSIONS: &str = "for (open, close) in [('第', '版'), ('(', ')'), ('（', '）')] {";

/// Lines of code with Chinese, outside comments and tests.
fn chinese_lines(source: &str) -> Vec<(usize, &str)> {
    let mut found = Vec::new();
    // The indentation of a test item being skipped, and whether it has begun.
    let mut skipped: Option<(&str, bool)> = None;
    for (at, line) in source.lines().enumerate() {
        let code = line.trim_start();
        let indent = &line[..line.len() - code.len()];
        if let Some((outer, begun)) = skipped {
            let ends = match begun {
                false => code.ends_with(';') && !code.starts_with("#["),
                true => indent == outer && code.starts_with('}'),
            };
            let opens = begun || code.ends_with('{');
            skipped = (!ends).then_some((outer, opens));
            continue;
        }
        if code == "#[cfg(test)]" {
            skipped = Some((indent, false));
            continue;
        }
        let code = match code.split_once("// ") {
            Some((before, _)) => before,
            None => code,
        };
        if !code.starts_with("//") && code.contains(is_chinese) {
            found.push((at + 1, line.trim()));
        }
    }
    found
}

fn scan(folder: &Path, root: &Path, found: &mut Vec<String>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let name = path.strip_prefix(root).unwrap().to_string_lossy();
        let name = name.replace('\\', "/");
        if path.is_dir() {
            scan(&path, root, found);
        } else if name.ends_with(".rs")
            && !name.ends_with("tests.rs")
            && !LANGUAGES.contains(&name.as_str())
        {
            let source = fs::read_to_string(&path).unwrap();
            let lines = chinese_lines(&source).into_iter();
            found.extend(
                lines
                    .filter(|(_, line)| *line != VERSIONS)
                    .map(|(at, line)| format!("{name}:{at}: {line}")),
            );
        }
    }
}

#[test]
fn controls_keep_their_text_in_the_language_files() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = Vec::new();
    scan(&root, &root, &mut found);
    assert!(
        found.is_empty(),
        "add these to `Locale` instead:\n{}",
        found.join("\n")
    );
}

#[test]
fn chinese_is_found_in_code_only() {
    let source = "/// 注释\nlet a = \"甲\"; // 乙\n#[cfg(test)]\nmod tests {\n    \"丙\"\n}\nlet b = \"：\";";
    let lines: Vec<_> = chinese_lines(source).iter().map(|(at, _)| *at).collect();
    assert_eq!(lines, [2, 7]);
}

#[test]
fn english_is_whole() {
    let source = include_str!("en.rs");
    let left = chinese_lines(source);
    assert!(left.is_empty(), "{left:?}");
    assert!(!source.contains("\"\""), "a text is empty");
    assert!(!include_str!("zh.rs").contains("\"\""), "a text is empty");
    for icon in IconName::ALL {
        let named = icon.named();
        assert!(
            !named.english.is_empty() && !named.english.contains(is_chinese),
            "{named:?}"
        );
    }
}

#[test]
fn english_counts_and_fits_labels_into_sentences() {
    let words = Locale::english();
    assert_eq!((words.comment.replies)(1), "1 reply");
    assert_eq!((words.comment.replies)(3), "3 replies");
    assert_eq!((words.common.and_more)("Red", 4), "Red and 3 more");
    assert_eq!((words.value.edit)("Title"), "Edit title");
    assert_eq!((words.value.edit)("URL"), "Edit URL");
    assert_eq!((words.date.year_month)(2026, 12), "December 2026");
    assert_eq!((words.date.month)(5), "May");
    assert_eq!((words.date.day)(2, 3), "February 3");
}

#[test]
fn a_tag_finds_its_language() {
    let code = |tag| Locale::find(tag).map(|locale| locale.code);
    assert_eq!(code("en-US"), Some("en"));
    assert_eq!(code("zh_TW"), Some("zh-CN"));
    assert_eq!(code("fr"), None);
}

#[test]
fn icons_are_found_in_both_languages() {
    let found = |query: &str| IconName::Close.matches(query);
    assert!(found("关闭") && found("close") && found("CLEAR"));
    assert!(!found("打开"));
}
