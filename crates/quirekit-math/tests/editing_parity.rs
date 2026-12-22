//! 编辑公式的每一步都与网页版比较：目录、随机的编辑过程、槽位与点击的位置。期望值是在网页版里
//! 重放同样的编辑过程得到的。

use quirekit_math::{
    commands::{Command, commands},
    editable_mathml,
    editor::{Feedback, MathEditor, Typed},
    geometry::{Area, drag, hit, layout_editable, overlay, project},
    latex::model::DiagnosticCode,
    parse_math_latex,
    templates::{Group, matrix_template, template, templates},
    visual::{Caret, Direction, Selection, slot_label, slots},
};
use serde_json::{Value, json};

fn rows(text: &str) -> Vec<Value> {
    let parse = |line| serde_json::from_str(line).expect("每行一个 JSON");
    text.lines().map(parse).collect()
}

fn report(failures: Vec<String>, count: usize) {
    let shown = failures[..failures.len().min(10)].join("\n");
    let failed = failures.len();
    assert!(
        failures.is_empty(),
        "{count} 项里有 {failed} 项不同：\n{shown}"
    );
}

#[test]
fn catalog_matches_the_web() {
    let mut own = Vec::new();
    for template in templates() {
        own.push(json!({
            "template": template.id,
            "label": template.label,
            "english": template.english,
            "group": template.group.id(),
            "pattern": template.pattern,
            "keywords": template.keywords,
            "preview": template.preview,
            "capture": template.capture_previous,
            "completes": template.completes,
            "scripts": template.scripts.map(|[lower, upper]| {
                let given = [("subscript", lower), ("superscript", upper)];
                let given = given.into_iter().filter_map(|(role, value)| Some((role.to_owned(), json!(value?))));
                Value::Object(given.collect())
            }),
        }));
    }
    for command in commands() {
        own.push(json!({
            "command": command.value,
            "label": command.label,
            "english": command.english,
            "keywords": command.keywords,
            "group": command.group.id(),
            "latex": command.document.latex,
        }));
    }
    let expected = rows(include_str!("fixtures/editing-catalog.jsonl"));
    let mut failures = Vec::new();
    for (index, expected) in expected.iter().enumerate() {
        let own = if let Some(query) = expected["query"].as_str() {
            let found = commands().iter().filter(|command| command.matches(query));
            let found: Vec<_> = found.map(|command: &Command| &*command.value).collect();
            json!({ "query": query, "found": found })
        } else if expected["categories"].is_array() {
            json!({ "categories": Group::ALL.map(|group| [group.id(), group.label()]) })
        } else {
            own.get(index).cloned().unwrap_or_default()
        };
        if own != *expected {
            failures.push(format!("{own}\n  期望 {expected}"));
        }
    }
    report(failures, expected.len());
}

fn direction(name: &str) -> Direction {
    match name {
        "left" => Direction::Left,
        "right" => Direction::Right,
        "up" => Direction::Up,
        "down" => Direction::Down,
        "next" => Direction::Next,
        "previous" => Direction::Previous,
        "home" => Direction::Home,
        _ => Direction::End,
    }
}

fn caret(value: &Value) -> Caret {
    serde_json::from_value(value.clone()).expect("光标")
}

/// 执行一步，返回是否要打开命令搜索。
fn run(editor: &mut MathEditor, step: &Value) -> bool {
    let text = |index: usize| step[index].as_str().expect("有文字");
    let flag = |index: usize| step[index].as_bool().expect("有开关");
    match text(0) {
        "text" => drop(editor.insert_text(text(1))),
        "type" => return editor.type_text(text(1)) == Typed::Commands,
        "template" => drop(editor.insert_template(template(text(1)).expect("有这个模板"))),
        "choose" => drop(editor.choose(text(1))),
        "matrix" => {
            let count = |index: usize| step[index].as_u64().expect("有行列数") as usize;
            if let Some(template) = matrix_template(text(1), count(2), count(3)) {
                editor.insert_template(&template);
            }
        }
        "move" => editor.move_to(direction(text(1)), flag(2)),
        "delete" => editor.delete(flag(1)),
        "undo" => editor.undo(),
        "redo" => editor.redo(),
        "all" => editor.select_all(),
        "latex" => editor.set_latex(text(1)),
        "select" => {
            let anchor = Some(&step[2]).filter(|anchor| !anchor.is_null()).map(caret);
            editor.select(Selection {
                focus: caret(&step[1]),
                anchor,
            });
        }
        name => panic!("不认识的步骤 {name}"),
    }
    false
}

/// 选区、状态、诊断与提示。
fn state(editor: &MathEditor, commands: bool) -> Value {
    let code = |code| match code {
        DiagnosticCode::UnsupportedCommand => "unsupported-command",
        DiagnosticCode::UnexpectedToken => "unexpected-token",
        DiagnosticCode::MissingArgument => "missing-argument",
        DiagnosticCode::DuplicateScript => "duplicate-script",
        DiagnosticCode::LimitExceeded => "limit-exceeded",
    };
    json!([
        editor.selection(),
        [
            editor.is_dirty(),
            editor.can_undo(),
            editor.can_redo(),
            editor.can_edit(),
            commands
        ],
        editor
            .diagnostic()
            .map(|found| json!([code(found.code), found.offset])),
        editor.feedback().map(|feedback| match feedback {
            Feedback::UnsupportedInput => "unsupported-input",
            Feedback::UnsupportedHost => "unsupported-host",
            Feedback::HostRejected => "host-rejected",
        }),
    ])
}

#[test]
fn editing_matches_the_web() {
    let sessions = rows(include_str!("fixtures/editing-sessions.jsonl"));
    let mut failures = Vec::new();
    for session in &sessions {
        let latex = session["latex"].as_str().expect("有来源");
        let mut editor = MathEditor::new(latex);
        let mut draft = latex;
        for step in session["steps"].as_array().expect("有步骤") {
            let before = format!("{} {:?}", editor.draft(), editor.selection());
            let commands = run(&mut editor, &step[0]);
            draft = step[1].as_str().unwrap_or(draft);
            let own = state(&editor, commands);
            let expected = Value::Array(step.as_array().expect("一步")[2..].to_vec());
            if editor.draft() != draft || own != expected {
                failures.push(format!(
                    "{before}\n  {}\n  得到 {} {own}\n  期望 {draft} {expected}",
                    step[0],
                    editor.draft()
                ));
                break;
            }
        }
    }
    report(failures, sessions.len());
}

/// 两组数是否逐个接近；结构不同时不算。
fn close(own: &Value, expected: &Value) -> bool {
    match (own, expected) {
        (Value::Number(own), Value::Number(expected)) => {
            let [own, expected] = [own, expected].map(|value| value.as_f64().expect("是数"));
            (own - expected).abs() <= TOLERANCE.max(expected.abs() * 1.5e-3)
        }
        (Value::Array(own), Value::Array(expected)) => {
            own.len() == expected.len() && own.iter().zip(expected).all(|(a, b)| close(a, b))
        }
        _ => own == expected,
    }
}

/// 网页版把缩放倍数舍入到千分位，位置以 em 计会差这么多。
const TOLERANCE: f64 = 2e-3;
/// 测试里一个 em 的长度。
const SCALE: f64 = 28.;

fn list(area: &Area) -> Value {
    json!([area.left, area.top, area.width, area.height])
}

fn lists(areas: &[Area]) -> Vec<Value> {
    areas.iter().map(list).collect()
}

fn compare_layout(expected: &Value) -> Result<(), String> {
    let document = parse_math_latex(expected["latex"].as_str().expect("有来源"))
        .map_err(|error| error.message)?;
    let own: Vec<_> = slots(&document).iter().map(slot_label).collect();
    if json!(own) != expected["labels"] {
        return Err(format!("名称 {own:?}，期望 {}", expected["labels"]));
    }
    // 这几个符号算不算表情因 Unicode 版本而异，两种写法的字形相同。
    let markup = expected["mathml"].as_str().expect("有 MathML").to_owned();
    let markup = ["♭", "♮", "♯", "♢", "♡"]
        .iter()
        .fold(markup, |markup, symbol| {
            markup.replace(
                &format!("<mtext>{symbol}</mtext>"),
                &format!("<mi mathvariant=\"normal\">{symbol}</mi>"),
            )
        })
        .replace(" />", "/>");
    let own = editable_mathml(&document).to_markup();
    if own != markup {
        return Err(format!("MathML {own}\n  期望 {markup}"));
    }
    let laid_out = layout_editable(&document);
    if expected["error"].is_string() {
        return match laid_out {
            Ok(_) => Err(format!("网页版不能显示：{}", expected["error"])),
            Err(_) => Ok(()),
        };
    }
    let (formula, areas) = laid_out.map_err(|_| "不能显示")?;
    let own = json!([formula.width, formula.height, formula.baseline]);
    if !close(&own, &expected["size"]) {
        return Err(format!("尺寸 {own}，期望 {}", expected["size"]));
    }
    let wanted = expected["slots"].as_array().expect("有槽位");
    if areas.len() != wanted.len() {
        return Err(format!("{} 个槽位，期望 {}", areas.len(), wanted.len()));
    }
    for (slot, expected) in areas.iter().zip(wanted) {
        let own = json!([
            slot.id,
            list(&slot.area),
            lists(&slot.children),
            slot.boundaries,
            slot.empty_center
        ]);
        if !close(&own, expected) {
            return Err(format!("槽位 {own}\n  期望 {expected}"));
        }
    }
    let areas = project(&areas, 10., 20., SCALE);
    let mut hits = Vec::new();
    for pair in expected["hits"].as_array().expect("有点击") {
        let at = |index: usize| pair[0][index].as_f64().expect("坐标");
        let own = hit(&areas, at(0), at(1));
        if json!(own) != pair[1] {
            return Err(format!("点 {} 得到 {own:?}，期望 {}", pair[0], pair[1]));
        }
        hits.push(own);
    }
    let drags = expected["drags"].as_array().expect("有拖选");
    for (index, expected) in drags.iter().enumerate() {
        let own = drag(&areas, &hits[index], &hits[index + 1]);
        if json!(own) != *expected {
            return Err(format!("拖选得到 {own:?}，期望 {expected}"));
        }
    }
    let overlays = expected["overlays"].as_array().expect("有光标");
    for (selection, expected) in drags.iter().zip(overlays) {
        let selection: Selection = serde_json::from_value(selection.clone()).expect("选区");
        let own = overlay(&areas, &selection).ok_or("没有光标")?;
        let own = json!([list(&own.active), list(&own.caret), lists(&own.selected)]);
        // 换算到屏幕后误差也放大同样的倍数，只比较到十分之一像素。
        let coarse = |value: &Value| scaled(value, 0.1 / TOLERANCE);
        if !close(&coarse(&own), &coarse(expected)) {
            return Err(format!("光标与选区 {own}\n  期望 {expected}"));
        }
    }
    Ok(())
}

fn scaled(value: &Value, by: f64) -> Value {
    match value {
        Value::Array(values) => values.iter().map(|value| scaled(value, by)).collect(),
        value => json!(value.as_f64().expect("是数") / by),
    }
}

#[test]
fn slots_are_where_the_web_puts_them() {
    let layouts = rows(include_str!("fixtures/editing-layout.jsonl"));
    let check = |expected: &Value| {
        let failed = compare_layout(expected).err()?;
        Some(format!("{}\n  {failed}", expected["latex"]))
    };
    report(layouts.iter().filter_map(check).collect(), layouts.len());
}
