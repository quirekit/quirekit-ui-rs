use super::*;
use crate::testing::language::{is_chinese, untranslated};
use std::{collections::HashSet, path::Path};

#[test]
fn every_text_has_english() {
    let missing = untranslated(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
    assert!(missing.is_empty(), "{missing:#?}");
}

#[test]
fn english_is_complete() {
    let mut seen = HashSet::new();
    for &(chinese, english) in OWN.into_iter().flatten() {
        assert!(seen.insert(chinese), "twice: {chinese}");
        assert!(!english.is_empty(), "{chinese}");
        // A sample of Chinese numbering stays as it is.
        assert!(!is_chinese(english) || chinese == english, "{english}");
        let places = |text: &str| text.matches("{}").count();
        assert_eq!(places(chinese), places(english), "{chinese}");
    }
}

#[test]
fn values_fill_their_places_in_order() {
    assert_eq!(fill("{} of {}", &[&2, &"five"]), "2 of five");
    assert_eq!(fill("none", &[&1]), "none");
}

#[test]
fn code_keeps_its_shape_in_english() {
    let code = "ui.button(\"save\", \"保存\")\n// 渲染时复用同一个输入状态。\na / b";
    assert_eq!(
        english_snippet(code),
        "ui.button(\"save\", \"Save\")\n// Reuse the same input state on every render.\na / b"
    );
}
