//! What the guide says, as data for pages outside the window.
use super::{Guide, Layout, catalog::groups};
use crate::testing::language::is_chinese;
use crate::words::{english, english_snippet};
use gpui_kit::{App, Entity};
use quirekit_ui::Colors;
use serde_json::{Value, json};

/// The English is null where a Chinese text has none.
fn both(text: &str) -> Value {
    json!({ "zh": text, "en": english(text).or((!is_chinese(text)).then_some(text)) })
}

/// Every page of the directory, by group, with its text in both languages.
pub(crate) fn record(guide: &Entity<Guide>, cx: &mut App) -> Value {
    let layout = Layout::new(Colors::scheme(false), false);
    let groups: Vec<_> = groups(cx).collect();
    let groups: Vec<Value> = groups
        .into_iter()
        .map(|(title, parts)| {
            let pages: Vec<Value> = parts
                .iter()
                .copied()
                .flatten()
                .map(|entry| {
                    let stories = guide.update(cx, |guide, cx| {
                        guide.current = entry;
                        guide.stories(layout, cx)
                    });
                    let setup = entry.setup(false);
                    let examples: Vec<_> = stories
                        .into_iter()
                        .map(|story| {
                            let code = |text: &dyn Fn(&str) -> String| {
                                let lines = [text(setup), text(story.code)];
                                lines.iter().filter(|it| !it.is_empty()).cloned().collect::<Vec<_>>().join("\n")
                            };
                            json!({
                                "title": both(story.title),
                                "tip": both(story.tip),
                                "code": { "zh": code(&str::to_owned), "en": code(&english_snippet) },
                            })
                        })
                        .collect();
                    let sheet = entry.sheet;
                    json!({
                        "name": entry.name,
                        "label": both(entry.label),
                        "summary": both(entry.summary),
                        "signature": both(sheet.signature),
                        "usage": both(sheet.usage),
                        "pointer": both(sheet.pointer),
                        "sizes": both(sheet.sizes),
                        "keyboard": sheet.keyboard.iter().map(|(key, does)| json!([both(key), both(does)])).collect::<Vec<_>>(),
                        "parameters": sheet.parameters.iter().map(|(name, kind, default, help)| {
                            json!({ "name": name, "type": both(kind), "default": both(default), "help": both(help) })
                        }).collect::<Vec<_>>(),
                        "examples": examples,
                    })
                })
                .collect();
            json!({ "title": both(title), "pages": pages })
        })
        .collect();
    json!({ "groups": groups })
}

#[cfg(test)]
mod tests {
    use crate::testing::guide_data;
    use serde_json::Value;
    use std::collections::HashSet;

    /// Empty text, text without English and English that is still Chinese.
    fn gaps(at: &str, value: &Value, found: &mut Vec<String>) {
        match value {
            Value::Null => found.push(format!("{at}: no English")),
            Value::String(text) if text.trim().is_empty() => found.push(format!("{at}: empty")),
            Value::String(text) if at.ends_with("/en") && super::is_chinese(text) => {
                found.push(format!("{at}: {text}"));
            }
            Value::Array(items) if items.is_empty() => found.push(format!("{at}: nothing")),
            Value::Array(items) => {
                for (index, item) in items.iter().enumerate() {
                    gaps(&format!("{at}/{index}"), item, found);
                }
            }
            Value::Object(fields) => {
                for (name, field) in fields {
                    gaps(&format!("{at}/{name}"), field, found);
                }
            }
            _ => {}
        }
    }

    #[test]
    fn every_page_is_complete_in_both_languages() {
        let data = guide_data(None);
        let mut found = Vec::new();
        let mut names = HashSet::new();
        for page in data["groups"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|group| group["pages"].as_array().unwrap())
        {
            let name = page["name"].as_str().unwrap();
            gaps(name, page, &mut found);
            // Addresses ignore case.
            assert!(names.insert(name.to_lowercase()), "twice: {name}");
            let mut titles = HashSet::new();
            for example in page["examples"].as_array().unwrap() {
                let title = example["title"]["zh"].as_str().unwrap();
                assert!(titles.insert(title), "{name}: twice: {title}");
            }
        }
        assert!(found.is_empty(), "{found:#?}");
    }
}
