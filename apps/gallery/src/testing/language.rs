//! Finds text that the English guide would still show in Chinese.
use super::{open_gallery, open_page};
use crate::words;
use gpui_kit::{
    TestAppContext,
    prelude::*,
    test::{TestQueryExt as _, TestWindowExt as _},
};
use std::{fs, path::Path};

pub fn is_chinese(text: &str) -> bool {
    text.chars()
        .any(|it| matches!(it, '\u{3000}'..='\u{9fff}' | '\u{ff00}'..='\u{ffef}'))
}

/// Chinese text in the code below `dir` that has no English.
pub fn untranslated(dir: &Path) -> Vec<String> {
    let mut missing = Vec::new();
    let mut entries = fs::read_dir(dir).unwrap().flatten().collect::<Vec<_>>();
    entries.sort_by_key(|entry| entry.path());
    for path in entries.iter().map(|entry| entry.path()) {
        let name = path.file_stem().unwrap().to_string_lossy();
        if matches!(&*name, "tests" | "testing" | "words") {
            continue;
        }
        if path.is_dir() {
            missing.extend(untranslated(&path));
            continue;
        }
        // Git may have written the lines for Windows; the compiler reads them alike.
        let code = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        for text in literals(&code) {
            let code = words::english_snippet(&text);
            // The header names the language in that language.
            if is_chinese(&code) && code != "中文" && words::english(&text).is_none() {
                missing.push(format!("{}: {text}", path.display()));
            }
        }
    }
    missing
}

/// The text between quotes, without comments and characters.
fn literals(code: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = code;
    while let Some(at) = rest.find(['"', '/', '\'']) {
        let raw = rest[..at].ends_with("r#");
        let from = &rest[at..];
        let length = if raw {
            let end = from.find("\"#").unwrap();
            found.push(from[1..end].to_owned());
            end + 2
        } else if from.starts_with("//") {
            from.find('\n').unwrap_or(from.len())
        } else if from.starts_with("'\"'") {
            3
        } else if let Some(text) = from.strip_prefix('"') {
            let mut escaped = false;
            let end = text.find(|it| {
                let ends = it == '"' && !escaped;
                escaped = it == '\\' && !escaped;
                ends
            });
            let end = end.unwrap();
            found.push(unescaped(&text[..end]));
            end + 2
        } else {
            1
        };
        rest = &from[length..];
    }
    found
}

fn unescaped(text: &str) -> String {
    let mut plain = String::new();
    let mut letters = text.chars().peekable();
    while let Some(letter) = letters.next() {
        match (letter, letters.peek()) {
            ('\\', Some('\n')) => while letters.next_if(|it| it.is_whitespace()).is_some() {},
            ('\\', Some('n')) => {
                letters.next();
                plain.push('\n');
            }
            ('\\', Some(_)) => plain.extend(letters.next()),
            _ => plain.push(letter),
        }
    }
    plain
}

/// What assistive technology still reads in Chinese on each tab of the pages that `of` picks.
pub fn chinese_labels(
    cx: &mut TestAppContext,
    width: f32,
    of: impl Fn(&str) -> bool,
) -> Vec<String> {
    let (handle, _) = open_gallery(cx, width, 1200.);
    let mut found = Vec::new();
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        w.click("docs", cx);
        let pages = crate::docs::pages(cx);
        for page in pages.into_iter().filter(|page| of(page)) {
            if width < 700. {
                w.click("directory", cx);
            }
            open_page(w, page, cx);
            for tab in ["tab-examples", "tab-api", "tab-interaction"] {
                w.click(tab, cx);
                for element in w.elements() {
                    let said = [element.label(), element.value(), element.placeholder()];
                    for text in said
                        .into_iter()
                        .flatten()
                        .filter(|it| is_chinese(it) && *it != "中文")
                    {
                        found.push(format!("{page} {tab}: {text}"));
                    }
                }
            }
        }
    })
    .unwrap();
    found.sort();
    found.dedup();
    found
}
