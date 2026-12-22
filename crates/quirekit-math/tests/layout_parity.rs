//! 公式的 MathML、尺寸与每个字形、线条的位置都与网页版比较。期望值是用网页版
//! 排同一批公式得到的，长度以千分之一 em 计。

use quirekit_math::{
    Element, Formula, OmmlElement, Shape, latex_to_mathml, layout, omml_to_mathml, parse_math_latex,
};
use serde_json::Value;

/// 网页版的坐标保留一位小数，缩小的部分还会把倍数舍入到千分位。
const TOLERANCE: f64 = 1.5;

type Part = (&'static str, String, Vec<f64>);

/// 排出来的图形，y 向下。
fn actual_parts(formula: &Formula) -> Vec<Part> {
    let mut parts = Vec::new();
    for shape in &formula.shapes {
        let rect = |rect: &quirekit_math::Rect| vec![rect.x, -rect.y, rect.width, -rect.height];
        let (name, text, numbers) = match shape {
            Shape::Glyph {
                at, scale, clip, ..
            } => {
                if let Some(clip) = clip {
                    parts.push(("c", String::new(), rect(clip)));
                }
                ("g", "", vec![at[0], -at[1], scale[0], -scale[1]])
            }
            Shape::Rect(own) => ("r", "", rect(own)),
            Shape::Line { from, to, .. } => ("l", "", vec![from[0], -from[1], to[0], -to[1]]),
            Shape::Text { text, at, .. } => ("t", text.as_str(), vec![at[0], -at[1]]),
        };
        parts.push((name, text.to_owned(), numbers));
    }
    for (.., numbers) in &mut parts {
        numbers.iter_mut().for_each(|number| *number *= 1000.0);
    }
    parts
}

fn expected_parts(drawing: &Value) -> Vec<Part> {
    let mut parts = Vec::new();
    for item in drawing.as_array().expect("图形列表") {
        let item = item.as_array().expect("一个图形");
        let numbers: Vec<f64> = item.iter().filter_map(Value::as_f64).collect();
        let name = match item[0].as_str() {
            None => "g",
            Some("c") => "c",
            Some("r") => "r",
            Some("l") => "l",
            Some("t") => {
                let text = item[1].as_str().expect("有文字").to_owned();
                parts.push(("t", text, numbers));
                continue;
            }
            // 方框的四条边，线画在边的中央。
            _ => {
                let [x, y, w, h] = numbers[..] else {
                    panic!("方框有四个数")
                };
                let t = 33.5;
                let (right, top) = (x + w, y + h);
                for line in [
                    vec![x - t, top, right + t, top],
                    vec![right, y + t, right, top - t],
                    vec![x - t, y, right + t, y],
                    vec![x, y + t, x, top - t],
                ] {
                    parts.push(("l", String::new(), line));
                }
                continue;
            }
        };
        parts.push((name, String::new(), numbers));
    }
    parts
}

/// 找不到对应图形时说明差别。
fn difference(actual: &[Part], expected: &[Part]) -> Option<String> {
    let close = |a: &Part, b: &Part| {
        a.0 == b.0
            && a.1 == b.1
            && a.2
                .iter()
                .zip(&b.2)
                .all(|(a, b)| (a - b).abs() <= TOLERANCE.max(b.abs() * 1.5e-3))
    };
    let mut rest = actual.to_vec();
    for part in expected {
        match rest.iter().position(|own| close(own, part)) {
            Some(index) => drop(rest.remove(index)),
            None => return Some(format!("缺少 {part:?}，多出 {:?}", rest.first())),
        }
    }
    rest.first().map(|part| format!("多出 {part:?}"))
}

fn check(math: &Element, expected: &Value) -> Result<(), String> {
    let markup = math.to_markup();
    // 这几个符号算不算表情因 Unicode 版本而异，两种写法的字形相同。
    let same_symbols = ["♭", "♮", "♯", "♢", "♡"].iter().fold(
        expected["mathml"].as_str().expect("有 MathML").to_owned(),
        |markup, symbol| {
            markup.replace(
                &format!("<mtext>{symbol}</mtext>"),
                &format!("<mi mathvariant=\"normal\">{symbol}</mi>"),
            )
        },
    );
    if markup != same_symbols {
        return Err(format!("MathML {markup}\n  期望 {}", expected["mathml"]));
    }
    let Some(size) = expected["size"].as_array() else {
        return match layout(math) {
            Ok(_) => Err("网页版不能显示".to_owned()),
            Err(_) => Ok(()),
        };
    };
    let formula = layout(math).map_err(|_| format!("不能显示 {markup}"))?;
    let own = [formula.width, formula.height, formula.baseline];
    let same = own.iter().zip(size).all(|(own, size)| {
        let size = size.as_f64().expect("尺寸是数");
        (own - size).abs() < 2e-4
    });
    if !same {
        return Err(format!("尺寸 {own:?}，期望 {size:?}\n  {markup}"));
    }
    match difference(
        &actual_parts(&formula),
        &expected_parts(&expected["drawing"]),
    ) {
        Some(difference) => Err(format!("{difference}\n  {markup}")),
        None => Ok(()),
    }
}

#[test]
fn layout_matches_the_web() {
    let mut failures = Vec::new();
    let mut count = 0;
    for line in include_str!("fixtures/layout.jsonl").lines() {
        let case: Value = serde_json::from_str(line).expect("每行一个 JSON");
        for (display, name) in [(false, "inline"), (true, "block")] {
            let (source, math) = if let Some(latex) = case["latex"].as_str() {
                let document = parse_math_latex(latex).expect("网页版能解析");
                (latex, latex_to_mathml(&document, display))
            } else {
                let omml = case["omml"].as_str().expect("有来源");
                let element = OmmlElement::from_json(omml).expect("合法的元素");
                (omml, omml_to_mathml(&element, display))
            };
            count += 1;
            if let Err(reason) = check(&math, &case[name]) {
                let source: String = source.chars().take(200).collect();
                failures.push(format!("{name} {source}\n  {reason}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{count} 个里有 {} 个不同：\n{}",
        failures.len(),
        failures[..failures.len().min(12)].join("\n")
    );
}
