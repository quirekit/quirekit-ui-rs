//! 与网页版逐例比较。期望值是用网页版对同一批样例逐个运行得到的，
//! 体积大的结果只记 64 位 FNV-1a 散列。

use quirekit_math::{
    OmmlElement, canonical_omml, latex_to_omml, omml_fingerprint, omml_to_latex, parse_math_latex,
    serialize_omml,
};
use serde_json::{Value, json};

fn cases(text: &str) -> impl Iterator<Item = Value> {
    text.lines()
        .map(|line| serde_json::from_str(line).expect("每行一个 JSON"))
}

fn digest(text: &str) -> String {
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)
    });
    format!("{hash:016x}")
}

/// 键排好序、整数不带小数部分的 JSON，与生成脚本的写法相同。
fn sorted(value: Value) -> Value {
    match value {
        Value::Array(items) => items.into_iter().map(sorted).collect(),
        Value::Object(object) => {
            let mut entries: Vec<_> = object.into_iter().collect();
            entries.sort_by(|(a, _), (b, _)| a.cmp(b));
            let entries = entries.into_iter().map(|(key, value)| (key, sorted(value)));
            Value::Object(entries.collect())
        }
        Value::Number(number) => match number.as_f64() {
            Some(value) if value.fract() == 0.0 => json!(value as i64),
            _ => Value::Number(number),
        },
        value => value,
    }
}

fn check(failures: &mut Vec<String>, source: &str, what: &str, actual: Value, expected: &Value) {
    if actual != *expected {
        let source: String = source.chars().take(300).collect();
        failures.push(format!("{source}\n  {what} {actual}\n  期望 {expected}"));
    }
}

fn report(failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{} 处不同：\n{}",
        failures.len(),
        failures[..failures.len().min(20)].join("\n")
    );
}

fn conversion(result: Result<String, String>) -> Value {
    match result {
        Ok(latex) => json!({ "latex": latex }),
        Err(reason) => json!({ "reason": reason }),
    }
}

#[test]
fn latex_matches_the_web() {
    let mut failures = Vec::new();
    for case in cases(include_str!("fixtures/latex.jsonl")) {
        let latex = case["latex"].as_str().expect("有源码");
        let mut check = |what: &str, actual: Value| {
            check(&mut failures, latex, what, actual, &case[what]);
        };
        let document = match parse_math_latex(latex) {
            Ok(document) => document,
            Err(diagnostic) => {
                check("diagnostic", json!(diagnostic));
                continue;
            }
        };
        let tree = sorted(serde_json::to_value(&document.root).expect("可以序列化"));
        check("tree", json!(digest(&tree.to_string())));
        let inline = latex_to_omml(latex, false).expect("已经解析过");
        let display = latex_to_omml(latex, true).expect("已经解析过");
        check("canonical", json!(canonical_omml(&inline.element)));
        check("losses", json!(inline.losses));
        check("inline", json!(digest(&inline.element.to_json())));
        check("display", json!(digest(&display.element.to_json())));
        check(
            "xml",
            json!(digest(&serialize_omml(&display.element, true))),
        );
        check("back", conversion(omml_to_latex(&inline.element)));
    }
    report(&failures);
}

#[test]
fn omml_matches_the_web() {
    let mut failures = Vec::new();
    for case in cases(include_str!("fixtures/omml.jsonl")) {
        let json = case["omml"].as_str().expect("有 OMML");
        let mut check = |what: &str, actual: Value, expected: &Value| {
            check(&mut failures, json, what, actual, expected);
        };
        let element = OmmlElement::from_json(json).expect("合法的元素");
        check("原样写回", json!(element.to_json()), &case["omml"]);
        check(
            "canonical",
            json!(canonical_omml(&element)),
            &case["canonical"],
        );
        check(
            "fingerprint",
            json!(omml_fingerprint(&element)),
            &case["fingerprint"],
        );
        let (key, value) = match omml_to_latex(&element) {
            Ok(latex) => ("latex", latex),
            Err(reason) => ("reason", reason),
        };
        check(key, json!(value), &case[key]);
    }
    report(&failures);
}

#[test]
fn prose_characters_are_not_symbols() {
    use quirekit_math::is_math_text_scalar;
    for symbol in ["x", "α", "Ж", "∑", "\u{338}", "𝒜"] {
        assert!(!is_math_text_scalar(symbol), "{symbol}");
    }
    for prose in ["中", "，", "。", "あ", "😀", "ع"] {
        assert!(is_math_text_scalar(prose), "{prose}");
    }
}
