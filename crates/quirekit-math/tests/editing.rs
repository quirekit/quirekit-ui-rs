//! 在公式上编辑的各种情形，移植自网页版 `packages/math` 的 `visual`、`templates`、
//! `commands`、`authoring`、`editor` 与 `geometry` 的测试。

use quirekit_math::{
    commands::{FEATURED, commands, next_choice},
    editor::{Feedback, MathEditor, Typed},
    geometry::{Area, SlotArea, drag, fit_font_size, hit, layout_editable, overlay, project},
    latex::model::{DiagnosticCode, Document},
    parse_math_latex,
    templates::{Template, matrix_template, template, templates},
    visual::{
        Caret, Direction, Selection, delete, insert_template, insert_text, move_selection, slots,
    },
};

fn doc(source: &str) -> Document {
    parse_math_latex(source).expect("测试用的公式可以解析")
}

fn at(slot: &str, index: usize) -> Selection {
    Selection::at(slot, index)
}

fn end(source: &str) -> Selection {
    at("root", doc(source).root.children.len())
}

fn named(id: &str) -> &'static Template {
    template(id).expect("有这个模板")
}

/// 在末尾插入后的源码。
fn typed(source: &str, text: &str) -> Option<String> {
    Some(insert_text(&doc(source), &end(source), text)?.latex)
}

fn moved(source: &str, selection: &Selection, direction: Direction) -> Selection {
    move_selection(&slots(&doc(source)), selection, direction, false)
}

#[test]
fn fills_a_fraction_without_source_syntax() {
    let fraction = insert_template(&doc(""), &at("root", 0), named("fraction")).unwrap();
    assert_eq!(fraction.latex, r"\frac{}{}");
    assert_eq!(fraction.selection, at("root/0/numerator", 0));
    let numerator = insert_text(&doc(&fraction.latex), &fraction.selection, "x+1").unwrap();
    let lower = moved(&numerator.latex, &numerator.selection, Direction::Down);
    assert_eq!(lower.focus.slot, "root/0/denominator");
    let done = insert_text(&doc(&numerator.latex), &lower, "2").unwrap();
    assert_eq!(done.latex, r"\frac{x+1}{2}");
}

#[test]
fn edits_stay_inside_unbraced_scripts() {
    let document = doc(" x^2 + y ");
    let all = slots(&document);
    let script = all.iter().find(|slot| slot.role == "superscript").unwrap();
    let changed = insert_text(&document, &at(&script.id, 1), "3").unwrap();
    assert_eq!(changed.latex, " x^{23} + y ");
    assert_eq!(changed.selection, at(&script.id, 2));
}

#[test]
fn replaces_the_selection_and_keeps_other_commands() {
    let source = r"\alpha+x";
    let changed = insert_text(&doc(source), &Selection::span("root", 2, 3), "y").unwrap();
    assert_eq!(changed.latex, r"\alpha+y");
    assert_eq!(typed(r"\alpha", "x").unwrap(), r"\alpha x");
    let joined = delete(&doc(source), &at("root", 2), false).unwrap();
    assert_eq!(joined.latex, r"\alpha x");
}

#[test]
fn selects_structures_before_removing_them() {
    let source = r"\frac{x}{y}";
    let selected = delete(&doc(source), &at("root", 1), false).unwrap();
    assert_eq!(selected.latex, source);
    assert!(!selected.selection.is_empty());
    let removed = delete(&doc(source), &selected.selection, false).unwrap();
    assert_eq!(removed.latex, "");
    let astral = delete(&doc("𝑥"), &at("root", 1), false).unwrap();
    assert_eq!(astral.latex, "");
}

#[test]
fn moves_through_nested_arguments() {
    let source = r"\frac{}{}";
    let entered = moved(source, &at("root", 0), Direction::Right);
    assert_eq!(entered, at("root/0/numerator", 0));
    let below = at("root/0/denominator", 0);
    assert_eq!(moved(source, &entered, Direction::Next), below);
    assert_eq!(moved(source, &entered, Direction::Right), below);
    assert_eq!(moved(source, &entered, Direction::Left), at("root", 0));
}

#[test]
fn moves_between_cells_and_scripts() {
    let matrix = r"\begin{pmatrix}a&b\\c&d\end{pmatrix}";
    let cell = at("root/0/cell-0-1", 0);
    assert_eq!(
        moved(matrix, &cell, Direction::Down),
        at("root/0/cell-1-1", 0)
    );
    let up = moved(matrix, &at("root/0/cell-1-0", 1), Direction::Up);
    assert_eq!(up, at("root/0/cell-0-0", 1));
    let scripts = "{x}_{1}^{2}";
    let above = moved(scripts, &at("root/0/base", 1), Direction::Up);
    assert_eq!(above, at("root/0/superscript", 1));
    let down = moved(scripts, &above, Direction::Down);
    assert_eq!(down, at("root/0/base", 1));
    let root = r"\sqrt[3]{x}";
    let degree = moved(root, &at("root/0/radicand", 0), Direction::Up);
    assert_eq!(degree, at("root/0/degree", 0));
}

#[test]
fn powers_keep_an_empty_base_or_return_after_the_atom() {
    for (id, power) in [("square", 2), ("cube", 3)] {
        let empty = insert_template(&doc(""), &at("root", 0), named(id)).unwrap();
        assert_eq!(empty.selection.focus.slot, "root/0/base");
        let done = insert_template(&doc("x+y"), &at("root", 3), named(id)).unwrap();
        assert_eq!(done.selection, at("root", 3));
        let next = insert_text(&doc(&done.latex), &done.selection, "+1").unwrap();
        assert_eq!(next.latex, format!("x+{{y}}^{{{power}}}+1"));
    }
}

#[test]
fn escapes_syntax_characters() {
    assert_eq!(typed("x", "{").unwrap(), r"x\{");
    assert_eq!(typed("x", "[").unwrap(), "x[");
    assert_eq!(typed("x", "%").unwrap(), r"x\%");
    assert_eq!(typed("x", "/").unwrap(), "x/");
    let degree = at("root/0/degree", 1);
    let bracket = insert_text(&doc(r"\sqrt[3]{x}"), &degree, "]").unwrap();
    assert_eq!(bracket.latex, r"\sqrt[3{]}]{x}");
}

#[test]
fn ignores_spaces_between_symbols() {
    let blank = insert_text(&doc("x"), &end("x"), "  ").unwrap();
    assert_eq!((blank.latex.as_str(), blank.selection), ("x", end("x")));
    assert_eq!(typed("x", "a b").unwrap(), "xab");
}

#[test]
fn types_chinese_as_text() {
    let first = insert_text(&doc("x="), &end("x="), "速度").unwrap();
    assert_eq!(first.latex, r"x=\text{速度}");
    let more = insert_text(&doc(&first.latex), &first.selection, "和").unwrap();
    assert_eq!(more.latex, r"x=\text{速度和}");
    assert_eq!(typed("", "v是速度").unwrap(), r"v\text{是速度}");
}

#[test]
fn deletes_text_one_character_at_a_time() {
    let source = r"\text{速度}";
    let once = delete(&doc(source), &end(source), false).unwrap();
    assert_eq!(once.latex, r"\text{速}");
    let twice = delete(&doc(&once.latex), &once.selection, false).unwrap();
    assert_eq!(twice.latex, "");
    let space = delete(&doc(r"a\,b"), &at("root", 2), false).unwrap();
    assert_eq!(space.latex, "ab");
}

#[test]
fn pastes_latex_as_structure() {
    assert_eq!(typed("y=", r"\frac{a}{b}").unwrap(), r"y=\frac{a}{b}");
    assert_eq!(typed("y=", r"\frac{a}{"), None);
    assert_eq!(typed("x", r"\bad"), None);
    // 加在最后一个成分之后，而不是注释里。
    assert_eq!(typed("x %note", "y").unwrap(), "xy %note");
}

#[test]
fn script_templates_extend_existing_scripts() {
    let insert = |source: &str, id| insert_template(&doc(source), &end(source), named(id)).unwrap();
    let sub = insert("x", "subscript");
    let filled = insert_text(&doc(&sub.latex), &sub.selection, "1").unwrap();
    let both = insert(&filled.latex, "superscript");
    assert_eq!(both.latex, "{x}_{1}^{}");
    assert_eq!(both.selection.focus.slot, "root/0/superscript");
    let entered = insert("x^{2}", "superscript");
    assert_eq!(entered.latex, "x^{2}");
    assert_eq!(entered.selection, at("root/0/superscript", 1));
    let sine = insert(r"\sin", "square");
    assert_eq!(
        (sine.latex.as_str(), sine.selection),
        (r"\sin^{2}", end(r"\sin"))
    );
    assert_eq!(
        insert(r"\sum", "subscript").selection.focus.slot,
        "root/0/lower"
    );
    assert_eq!(insert("x_1", "cube").latex, "x_1^{3}");
}

#[test]
fn templates_wrap_the_selection() {
    let all = Selection::span("root", 0, 3);
    let fraction = insert_template(&doc("x+1"), &all, named("fraction")).unwrap();
    assert_eq!(fraction.latex, r"\frac{x+1}{}");
    assert_eq!(fraction.selection, at("root/0/denominator", 0));
    let integral = insert_template(&doc("x+1"), &all, named("definite-integral")).unwrap();
    assert_eq!(integral.latex, r"\int_{}^{}{x+1}");
    assert_eq!(integral.selection, at("root/0/lower", 0));
}

#[test]
fn every_template_can_be_inserted_shown_and_edited() {
    for template in templates() {
        let id = &template.id;
        let edit = insert_template(&doc(""), &at("root", 0), template).expect(id);
        let document = doc(&edit.latex);
        assert!(layout_editable(&document).is_ok(), "{id}");
        let changed = insert_text(&document, &edit.selection, "x").expect(id);
        assert!(parse_math_latex(&changed.latex).is_ok(), "{id}");
    }
}

#[test]
fn matrices_have_every_cell_within_limits() {
    assert!(matrix_template("bmatrix", 0, 2).is_none());
    assert!(matrix_template("bmatrix", 2, 9).is_none());
    assert!(matrix_template("cases", 2, 3).is_none());
    let matrix = matrix_template("pmatrix", 3, 4).unwrap();
    let edit = insert_template(&doc(""), &at("root", 0), &matrix).unwrap();
    let document = doc(&edit.latex);
    let cells = slots(&document)
        .into_iter()
        .filter(|slot| slot.id.contains("/cell-"));
    assert_eq!(cells.count(), 12);
}

#[test]
fn commands_are_found_in_both_languages() {
    let found = |query: &str, value: &str| {
        commands()
            .iter()
            .any(|command| command.matches(query) && command.value == value)
    };
    assert!(found("积分", "definite-integral"));
    assert!(found("alpha", "symbol:α"));
    assert!(found("matrix", "matrix-bmatrix"));
    for value in FEATURED {
        assert!(found("", value), "{value}");
    }
}

#[test]
fn choices_move_by_where_the_tiles_are() {
    let tile = |left, top, width| Area {
        left,
        top,
        width,
        height: 30.,
    };
    let tiles = [
        tile(0., 0., 30.),
        tile(40., 0., 30.),
        tile(0., 40., 70.),
        tile(80., 40., 30.),
    ];
    assert_eq!(next_choice(&tiles, 1, Direction::Down), 2);
    assert_eq!(next_choice(&tiles, 2, Direction::Right), 3);
    assert_eq!(next_choice(&tiles, 3, Direction::Right), 3);
}

#[test]
fn history_restores_source_and_selection() {
    let mut editor = MathEditor::new(r"  \sqrt{x} ");
    assert!(editor.select(at("root/0/radicand", 1)));
    editor.insert_text("y");
    let shown = editor.document().clone();
    editor.set_latex(r"\unknown");
    assert_eq!(editor.document(), &shown);
    assert!(!editor.can_edit());
    editor.undo();
    assert_eq!(editor.selection(), &at("root/0/radicand", 2));
    editor.undo();
    assert_eq!(editor.draft(), r"  \sqrt{x} ");
    assert_eq!(editor.selection(), &at("root/0/radicand", 1));
    assert!(!editor.is_dirty());
    editor.redo();
    editor.insert_text("z");
    assert!(!editor.can_redo());
    assert!(!editor.select(at("missing", 99)));
    let across = Selection {
        focus: Caret::new("root", 0),
        anchor: Some(Caret::new("root/0/radicand", 0)),
    };
    assert!(!editor.select(across));
}

#[test]
fn history_is_bounded() {
    let mut editor = MathEditor::new("");
    for _ in 0..150 {
        editor.insert_text("x");
    }
    while editor.can_undo() {
        editor.undo();
    }
    assert_eq!(editor.draft().len(), 51);
}

#[test]
fn rejects_malformed_text_without_changing_anything() {
    let mut editor = MathEditor::new("{x}^{2}");
    editor.select_all();
    let selection = editor.selection().clone();
    assert!(!editor.insert_text(r"\bad"));
    assert_eq!(editor.selection(), &selection);
    assert_eq!(editor.draft(), "{x}^{2}");
    assert_eq!(editor.feedback(), Some(Feedback::UnsupportedInput));
    editor.insert_text("y");
    assert_eq!(editor.feedback(), None);
}

#[test]
fn typed_characters_have_a_structural_meaning() {
    let mut editor = MathEditor::new("x");
    editor.type_text("_");
    editor.type_text("1");
    editor.move_to(Direction::Right, false);
    editor.type_text("^");
    editor.type_text("2");
    assert_eq!(editor.draft(), "{x}_{1}^{2}");
    assert_eq!(editor.type_text("\\"), Typed::Commands);
    assert_eq!(editor.draft(), "{x}_{1}^{2}");
}

#[test]
fn an_unsupported_formula_opens_for_repair() {
    let source = r"x+\unknown{y}";
    let mut editor = MathEditor::new(source);
    assert_eq!((editor.draft(), editor.is_dirty()), (source, false));
    assert_eq!(editor.feedback(), Some(Feedback::UnsupportedHost));
    let diagnostic = editor.diagnostic().unwrap();
    assert_eq!(diagnostic.code, DiagnosticCode::UnsupportedCommand);
    assert_eq!(diagnostic.offset, 2);
    editor.set_latex("x+y");
    assert!(editor.can_edit() && editor.is_dirty());
    assert_eq!(editor.feedback(), None);
}

#[test]
fn a_selection_can_be_cut_and_pasted_back() {
    for source in [
        r"x+\frac{a}{b}",
        r"{x}^{2}+\text{速度}",
        r"\sin^{2}{x}\le 1",
        r"\begin{cases}a&b\\c&d\end{cases}",
    ] {
        let mut editor = MathEditor::new(source);
        editor.select_all();
        let copied = editor.selected_latex().unwrap();
        assert_eq!(copied, source);
        editor.delete(false);
        assert_eq!(editor.draft(), "");
        editor.insert_text(&copied);
        assert_eq!(editor.draft(), source);
    }
    let mut editor = MathEditor::new(r"{x}^{2}+1");
    assert_eq!(editor.selected_latex(), None);
    editor.select(Selection::span("root", 0, 1));
    assert_eq!(editor.selected_latex().unwrap(), "{x}^{2}");
}

fn area(left: f64, top: f64, width: f64, height: f64) -> Area {
    Area {
        left,
        top,
        width,
        height,
    }
}

fn sample() -> Vec<SlotArea> {
    let slot = |id: &str, own, children, boundaries, empty_center, parent| SlotArea {
        id: id.into(),
        area: own,
        children,
        boundaries,
        empty_center,
        parent,
    };
    let root = Some(Caret::new("root", 0));
    vec![
        slot(
            "root",
            area(0., 0., 4., 3.),
            vec![area(0., 0., 2., 3.), area(2., 1., 2., 1.)],
            vec![0., 2., 4.],
            None,
            None,
        ),
        slot(
            "root/0/numerator",
            area(0., 0., 2., 1.),
            vec![area(0., 0., 1., 1.), area(1., 0., 1., 1.)],
            vec![0., 1., 2.],
            None,
            root.clone(),
        ),
        slot(
            "root/0/denominator",
            area(0.5, 2., 1., 1.),
            vec![],
            vec![0.5],
            Some(1.),
            root,
        ),
    ]
}

#[test]
fn points_and_selections_follow_the_surface() {
    let areas = project(&sample(), 17., 23., 20.);
    let caret = hit(&areas, 38., 30.);
    assert_eq!(caret, Caret::new("root/0/numerator", 1));
    let all = overlay(&areas, &Selection::span("root/0/numerator", 0, 2)).unwrap();
    assert_eq!(all.active, area(17., 23., 40., 20.));
    assert_eq!(all.selected.len(), 2);
    assert_eq!(all.caret, area(57., 23., 1., 20.));
    let empty = overlay(&areas, &at("root/0/denominator", 0)).unwrap();
    assert_eq!(empty.caret.left, 37.);
}

#[test]
fn dragging_across_slots_selects_whole_structures() {
    let areas = project(&sample(), 0., 0., 20.);
    let from = Caret::new("root/0/numerator", 1);
    let to = Caret::new("root/0/denominator", 0);
    assert_eq!(drag(&areas, &from, &to), Selection::span("root", 0, 1));
    assert_eq!(overlay(&[], &at("root", 0)), None);
}

#[test]
fn hits_the_nearest_of_equally_deep_slots() {
    let mut areas = sample();
    areas[0].area = area(0., 0., 20., 22.);
    areas[1].area = area(0., 0., 20., 10.);
    areas[2].area = area(0., 12., 20., 10.);
    assert_eq!(hit(&areas, 10., 11.5).slot, "root/0/denominator");
    assert_eq!(hit(&areas, 10., 10.4).slot, "root/0/numerator");
}

#[test]
fn wide_formulas_shrink_to_a_readable_size() {
    assert_eq!(fit_font_size(10., 200., 28.), 20.);
    assert_eq!(fit_font_size(2., 200., 28.), 28.);
    assert_eq!(fit_font_size(40., 200., 28.), 12.);
    assert_eq!(fit_font_size(0., 200., 28.), 28.);
}
