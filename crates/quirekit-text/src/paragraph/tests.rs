use std::sync::Arc;

use parley::Affinity;

use super::offsets::Offsets;
use super::{
    Align, Bar, Caps, Caret, CjkSpacing, Direction, Effects, Exclusion, GroupForm, Grouped,
    GuideAlign, Ink, LineHeight, LineMove, LineScale, Marker, MarkerGap, Markup, MarkupLine,
    ParagraphStyle, ScriptFace, Span, SpanStyle, Strike, TabAlign, TabDefault, TabStop, Tabs,
    TextEngine, Underline, UnderlinePattern, WrapSide,
};

use crate::testing::{bundled as engine, system};

fn base() -> SpanStyle {
    SpanStyle {
        family: Arc::from("Noto Sans SC"),
        line_scale: Default::default(),
        face_weight: None,
        scripts: Default::default(),
        size: 16.,
        weight: 400.,
        italic: false,
        ink: Ink(0x1f2329ff),
        effects: Default::default(),
    }
}

fn style(width: f32) -> ParagraphStyle {
    ParagraphStyle {
        base: base(),
        line_height: LineHeight::FontSize(1.6),
        end: None,
        line_grid: None,
        width,
        align: Align::Start,
        first_line: 0.,
        marker: None,
        tabs: None,
        cjk_spacing: CjkSpacing::default(),
        exclusions: Vec::new(),
        direction: Default::default(),
        upright: false,
    }
}

fn lay(engine: &mut TextEngine, text: &str, width: f32) -> super::Paragraph {
    engine.paragraph(
        &[Span {
            text,
            style: base(),
        }],
        &style(width),
    )
}

#[test]
fn hit_testing_finds_the_caret_it_draws() {
    let mut engine = engine();
    let text = "轻书远行 QuireKit 原生编辑器 mixes 中文 and English，标点“引号”。";
    let paragraph = lay(&mut engine, text, 160.);
    assert!(paragraph.line_count() > 2);
    for offset in 0..=paragraph.len() {
        let caret = Caret::new(offset);
        let rect = paragraph.caret_rect(caret, 1.);
        let hit = paragraph.hit(rect.x, rect.y + rect.height / 2.);
        assert_eq!(hit.offset, offset, "offset {offset} at {rect:?}");
    }
}

#[test]
fn a_soft_break_draws_the_caret_on_either_line() {
    let mut engine = engine();
    let paragraph = lay(&mut engine, &"字".repeat(30), 160.);
    let end_of_first = paragraph.line_end(Caret::new(0));
    assert!(end_of_first.offset > 0 && end_of_first.offset < 30);
    let up = paragraph.caret_rect(
        Caret {
            offset: end_of_first.offset,
            affinity: Affinity::Upstream,
        },
        1.,
    );
    let down = paragraph.caret_rect(
        Caret {
            offset: end_of_first.offset,
            affinity: Affinity::Downstream,
        },
        1.,
    );
    assert!(down.y > up.y, "{up:?} {down:?}");
    assert!(up.x > down.x);
}

#[test]
fn an_empty_paragraph_has_a_line_and_a_caret() {
    let mut engine = engine();
    let empty = lay(&mut engine, "", 300.);
    let one = lay(&mut engine, "字", 300.);
    assert_eq!(empty.len(), 0);
    assert!(empty.is_empty());
    assert_eq!(empty.line_count(), 1);
    assert!((empty.height() - one.height()).abs() < 0.01);
    assert_eq!(empty.hit(100., 5.).offset, 0);
    assert!(empty.caret_rect(Caret::new(0), 1.).height > 10.);
    assert_eq!(empty.next_visual(Caret::new(0)), None);
}

#[test]
fn offsets_count_utf16_units() {
    let mut engine = engine();
    let paragraph = lay(&mut engine, "a😀\u{fffc}b", 300.);
    assert_eq!(paragraph.len(), 5);
    let mut offsets = vec![0];
    let mut caret = Caret::new(0);
    while let Some(next) = paragraph.next_visual(caret) {
        offsets.push(next.offset);
        caret = next;
    }
    assert_eq!(offsets, [0, 1, 3, 4, 5]);
}

#[test]
fn moving_by_lines_keeps_the_column_and_leaves_at_the_edges() {
    let mut engine = engine();
    let paragraph = lay(&mut engine, &"字".repeat(30), 160.);
    let lines = paragraph.line_count();
    let start = Caret::new(3);
    let x = paragraph.caret_rect(start, 0.).x;
    assert_eq!(
        paragraph.move_line(start, -1, None),
        LineMove::Out { goal_x: x }
    );
    let LineMove::Moved(down) = paragraph.move_line(start, 1, None) else {
        panic!("second line");
    };
    assert!((paragraph.caret_rect(down, 0.).x - x).abs() < 1.);
    let last = paragraph.enter_line(true, x);
    assert!(matches!(
        paragraph.move_line(last, 1, Some(x)),
        LineMove::Out { .. }
    ));
    assert!(lines >= 3);
}

#[test]
fn selection_covers_each_line_it_touches() {
    let mut engine = engine();
    let paragraph = lay(&mut engine, &"字".repeat(30), 160.);
    let rects = paragraph.selection_rects(2..paragraph.len() - 2);
    assert_eq!(rects.len(), paragraph.line_count());
    assert!(paragraph.selection_rects(4..4).is_empty());
}

#[test]
fn styled_spans_pick_their_faces() {
    let mut engine = engine();
    let bold = SpanStyle {
        weight: 700.,
        ..base()
    };
    let paragraph = engine.paragraph(
        &[
            Span {
                text: "常规",
                style: base(),
            },
            Span {
                text: "加粗",
                style: bold,
            },
        ],
        &style(300.),
    );
    let weights: Vec<u16> = paragraph.runs().iter().map(|r| r.face.weight).collect();
    assert!(
        weights.contains(&400) && weights.iter().any(|&w| w >= 600),
        "{weights:?}"
    );
}

#[test]
fn underlines_sit_under_the_baseline_not_the_line_box() {
    let mut engine = engine();
    let paragraph = engine.paragraph(
        &[Span {
            text: "你好 typing",
            style: base(),
        }],
        &ParagraphStyle {
            base: base(),
            line_height: LineHeight::FontSize(2.),
            ..style(400.)
        },
    );
    let [box_rect] = paragraph.selection_rects(0..2)[..] else {
        panic!("one line");
    };
    let [line] = paragraph.underline_rects(0..2)[..] else {
        panic!("one line");
    };
    assert_eq!((line.x, line.width), (box_rect.x, box_rect.width));
    // With a tall line height the line box reaches far below the text; the
    // underline stays a few pixels under the baseline.
    let bottom = box_rect.y + box_rect.height;
    assert!(
        line.y < bottom - 6.,
        "underline at {} in a box ending at {bottom}",
        line.y
    );
    assert!(line.y > box_rect.y + box_rect.height / 2.);
}

#[test]
fn line_extents_tile_the_paragraph() {
    let mut engine = engine();
    let text = "轻书远行的编辑器在原生窗口里排版中文与 English 混合的段落，".repeat(6);
    let paragraph = lay(&mut engine, &text, 240.);
    let extents: Vec<_> = paragraph.line_extents().collect();
    assert_eq!(extents.len(), paragraph.line_count());
    assert!(extents.len() > 2);
    assert_eq!(extents[0].0, 0.);
    for pair in extents.windows(2) {
        assert_eq!(pair[0].1, pair[1].0);
    }
    assert_eq!(extents.last().unwrap().1, paragraph.height());
}

#[test]
fn a_word_longer_than_the_line_breaks_inside_itself() {
    let mut engine = engine();
    let text = "the longdocumentdocumentdocument runs to pages";
    let width = 120.;
    let paragraph = lay(&mut engine, text, width);
    for rect in paragraph.selection_rects(0..paragraph.len()) {
        assert!(rect.x + rect.width <= width + 0.5, "{rect:?} past {width}");
    }
    // Words that fit are not broken: "the" and "runs" start their lines
    // or follow a space.
    assert!(paragraph.line_count() >= 3);
}

#[test]
fn the_caret_is_as_tall_as_the_text_beside_it_not_the_line() {
    let mut engine = engine();
    let big = SpanStyle {
        size: 32.,
        ..base()
    };
    let paragraph = engine.paragraph(
        &[
            Span {
                text: "小字",
                style: base(),
            },
            Span {
                text: "大字",
                style: big,
            },
        ],
        &style(400.),
    );
    let em = super::CARET_ASCENT_EM + super::CARET_DESCENT_EM;
    let small = paragraph.caret_rect(Caret::new(1), 1.);
    let large = paragraph.caret_rect(Caret::new(3), 1.);
    assert!((small.height - 16. * em).abs() < 0.01, "{small:?}");
    assert!((large.height - 32. * em).abs() < 0.01, "{large:?}");
    // Both stand on the line's one baseline.
    let baseline =
        |rect: super::Rect| rect.y + rect.height - rect.height / em * super::CARET_DESCENT_EM;
    assert!((baseline(small) - baseline(large)).abs() < 0.01);
    // A caret starting the line takes the size of the text after it.
    assert!((paragraph.caret_rect(Caret::new(0), 1.).height - 16. * em).abs() < 0.01);
    let empty = lay(&mut engine, "", 300.);
    assert!((empty.caret_rect(Caret::new(0), 1.).height - 16. * em).abs() < 0.01);
}

/// `text` set by `style`.
fn set(engine: &mut TextEngine, text: &str, style: &ParagraphStyle) -> super::Paragraph {
    engine.paragraph(
        &[Span {
            text,
            style: base(),
        }],
        style,
    )
}

/// A height inside line `index`.
fn line_y(paragraph: &super::Paragraph, index: usize) -> f32 {
    let (top, bottom) = paragraph.line_extents().nth(index).unwrap();
    (top + bottom) / 2.
}

/// Where the caret before `offset` is drawn, from the paragraph's left.
fn caret_x(paragraph: &super::Paragraph, offset: usize) -> f32 {
    paragraph.caret_rect(Caret::new(offset), 1.).x
}

#[test]
fn line_heights_follow_their_rule() {
    let mut engine = engine();
    let text = "行高 line height";
    let natural = set(
        &mut engine,
        text,
        &ParagraphStyle {
            line_height: LineHeight::Metrics(1.),
            ..style(400.)
        },
    )
    .height();
    let double = set(
        &mut engine,
        text,
        &ParagraphStyle {
            line_height: LineHeight::Metrics(2.),
            ..style(400.)
        },
    )
    .height();
    assert!(
        (double - natural * 2.).abs() < 0.5,
        "{double} is twice {natural}"
    );
    let exact = set(
        &mut engine,
        text,
        &ParagraphStyle {
            line_height: LineHeight::Exact(37.),
            ..style(400.)
        },
    );
    assert!((exact.height() - 37.).abs() < 0.01);
    // A minimum below the font's line height changes nothing; one above it
    // sets every line at the minimum.
    let low = set(
        &mut engine,
        text,
        &ParagraphStyle {
            line_height: LineHeight::AtLeast(natural / 2.),
            ..style(400.)
        },
    );
    assert!((low.height() - natural).abs() < 0.01);
    let high = set(
        &mut engine,
        "很长的一段文字会折成好几行很长的一段文字会折成好几行",
        &ParagraphStyle {
            line_height: LineHeight::AtLeast(natural * 1.5),
            ..style(120.)
        },
    );
    let lines = high.line_count() as f32;
    assert!(lines > 1.);
    assert!((high.height() - lines * natural * 1.5).abs() < 0.5);
}

#[test]
fn first_lines_indent_and_hang() {
    let mut engine = engine();
    let text = "首行缩进两个字符，后面的行从边上开始排，所以要写得足够长才能折行";
    let indented = set(
        &mut engine,
        text,
        &ParagraphStyle {
            first_line: 32.,
            ..style(160.)
        },
    );
    assert!(indented.line_count() > 1);
    assert!((caret_x(&indented, 0) - 32.).abs() < 0.01);
    let second = line_y(&indented, 1);
    let start = indented.line_start(indented.hit(80., second));
    assert!(indented.caret_rect(start, 1.).x.abs() < 0.01);

    let hanging = set(
        &mut engine,
        text,
        &ParagraphStyle {
            first_line: -16.,
            ..style(160.)
        },
    );
    assert!((caret_x(&hanging, 0) + 16.).abs() < 0.01);
}

#[test]
fn a_marker_hangs_and_the_text_starts_at_the_tab() {
    let mut engine = engine();
    let marker = |gap| {
        Some(Arc::new(Marker {
            text: "1.".into(),
            style: base(),
            offset: 0.,
            align: Align::Start,
            gap,
        }))
    };
    let with = |engine: &mut TextEngine, gap| {
        set(
            engine,
            "列表项",
            &ParagraphStyle {
                first_line: -24.,
                marker: marker(gap),
                ..style(300.)
            },
        )
    };
    let tab = MarkerGap::Tab {
        stops: vec![0.],
        default: TabDefault::Space,
    };
    let tabbed = with(&mut engine, tab);
    assert!(caret_x(&tabbed, 0).abs() < 0.01);
    // The marker's glyphs sit at the hanging edge, on the text's baseline.
    let text_baseline = tabbed.runs()[0].glyphs[0].2;
    let mark = tabbed.runs().last().unwrap();
    assert!((mark.glyphs[0].1 + 24.).abs() < 0.01);
    assert!((mark.glyphs[0].2 - text_baseline).abs() < 0.01);

    let tight = with(&mut engine, MarkerGap::Nothing);
    let spaced = with(&mut engine, MarkerGap::Space);
    let after = caret_x(&tight, 0);
    assert!(after > -24. && after < 0.);
    assert!(caret_x(&spaced, 0) > after);
}

#[test]
fn an_atom_shows_its_text_as_one_character() {
    let mut engine = engine();
    let base = style(400.);
    let atom = SpanStyle {
        effects: Effects {
            atom: Some("123".into()),
            ..Effects::default()
        },
        ..base.base.clone()
    };
    let spans = [
        Span {
            text: "A",
            style: base.base.clone(),
        },
        Span {
            text: "\u{fffc}",
            style: atom,
        },
        Span {
            text: "B",
            style: base.base.clone(),
        },
    ];
    let paragraph = engine.paragraph(&spans, &base);
    let plain = set(&mut engine, "A123B", &base);
    // The atom takes the width of its text, and the caret steps over it.
    assert!((caret_x(&paragraph, 2) - caret_x(&plain, 4)).abs() < 0.01);
    assert!((caret_x(&paragraph, 3) - caret_x(&plain, 5)).abs() < 0.01);
    let glyphs: usize = paragraph.runs().iter().map(|run| run.glyphs.len()).sum();
    assert_eq!(glyphs, 5);
    // Its run's box is where its glyphs are.
    let mut runs = paragraph.runs().iter();
    assert!(runs.all(|run| (run.rect.x - run.glyphs[0].1).abs() < 0.01));
}

#[test]
fn tabs_take_text_to_their_stops() {
    let mut engine = engine();
    let stop = |position, align, leader| TabStop {
        position,
        align,
        leader,
    };
    let tabs = Tabs {
        stops: vec![
            stop(100., TabAlign::Start, None),
            stop(300., TabAlign::End, Some('.')),
        ],
        ..Tabs::default()
    };
    let paragraph = set(
        &mut engine,
        "A\tB\tC",
        &ParagraphStyle {
            tabs: Some(Arc::new(tabs)),
            ..style(400.)
        },
    );
    // "B" starts at the first stop; "C" ends at the second.
    assert!((caret_x(&paragraph, 2) - 100.).abs() < 0.01);
    assert!((caret_x(&paragraph, 5) - 300.).abs() < 0.5);
    assert_eq!(paragraph.line_count(), 1);
    // The leader's dots fill the space before "C" and stop at it.
    let dots = paragraph.runs().last().unwrap();
    let c = caret_x(&paragraph, 4);
    assert!(dots.glyphs.len() > 10);
    assert!(
        dots.glyphs
            .iter()
            .all(|g| g.1 < c && g.1 > caret_x(&paragraph, 3))
    );

    // Without stops, tabs go to the next half inch.
    let plain = set(&mut engine, "A\tB", &style(400.));
    assert!((caret_x(&plain, 2) - 48.).abs() < 0.01);
}

#[test]
fn a_stop_past_the_line_stands_at_its_end() {
    let mut engine = engine();
    let stop = TabStop {
        position: 549.,
        align: TabAlign::End,
        leader: Some('.'),
    };
    let tabs = Arc::new(Tabs {
        stops: vec![stop],
        ..Tabs::default()
    });
    for width in [200., 233.7, 301.3, 452.4] {
        let tabbed = ParagraphStyle {
            tabs: Some(tabs.clone()),
            ..style(width)
        };
        let paragraph = set(&mut engine, "Contents\t12", &tabbed);
        assert_eq!(paragraph.line_count(), 1, "{width}");
        assert!((caret_x(&paragraph, 11) - width).abs() < 0.1, "{width}");
    }
}

#[test]
fn lines_align_between_the_edges() {
    let mut engine = engine();
    let text = "对齐";
    let x = |engine: &mut TextEngine, align| {
        caret_x(
            &set(
                engine,
                text,
                &ParagraphStyle {
                    align,
                    ..style(200.)
                },
            ),
            0,
        )
    };
    let start = x(&mut engine, Align::Start);
    let center = x(&mut engine, Align::Center);
    let end = x(&mut engine, Align::End);
    assert!(start.abs() < 0.01);
    assert!((center - (200. - 32.) / 2.).abs() < 0.5, "{center}");
    assert!((end - (200. - 32.)).abs() < 0.5, "{end}");

    // Justified text stretches every line but the last; distributed text
    // stretches the last too. Parley stretches only word separators, so
    // ideographs without spaces are not stretched yet.
    let long = "justified lines stretch to both edges but the last a b";
    let last_end = |engine: &mut TextEngine, align| {
        let paragraph = set(
            engine,
            long,
            &ParagraphStyle {
                align,
                ..style(120.)
            },
        );
        let last = line_y(&paragraph, paragraph.line_count() - 1);
        let end = paragraph.line_end(paragraph.hit(10., last));
        paragraph.caret_rect(end, 1.).x
    };
    assert!(last_end(&mut engine, Align::Justify) < 119.);
    let distributed = last_end(&mut engine, Align::Distribute);
    assert!((distributed - 120.).abs() < 0.5);
}

#[test]
fn script_families_set_their_own_scripts() {
    let mut engine = engine();
    let text = "Latin 中文 Latin";
    let mut style = style(600.);
    style.base.family = Arc::from("DejaVu Sans Mono");
    style.base.scripts.east_asian = Some(ScriptFace {
        family: Arc::from("Noto Sans SC"),
        line_scale: Default::default(),
        face_weight: None,
    });
    let paragraph = engine.paragraph(
        &[Span {
            text,
            style: style.base.clone(),
        }],
        &style,
    );
    let mut families: Vec<&str> = paragraph
        .runs()
        .iter()
        .map(|run| run.face.family.as_str())
        .collect();
    families.dedup();
    assert_eq!(
        families,
        ["DejaVu Sans Mono", "Noto Sans SC", "DejaVu Sans Mono"]
    );
}

#[test]
fn a_script_can_set_its_lines_taller() {
    let mut engine = engine();
    let mut style = style(600.);
    style.line_height = LineHeight::Metrics(1.);
    let height = |engine: &mut TextEngine, style: &ParagraphStyle, text: &str| {
        engine
            .paragraph(
                &[Span {
                    text,
                    style: style.base.clone(),
                }],
                style,
            )
            .height()
    };
    let plain = height(&mut engine, &style, "Latin");
    let east_asian = |engine: &mut TextEngine, scale: f32| {
        let mut style = style.clone();
        style.base.scripts.east_asian = Some(ScriptFace {
            family: style.base.family.clone(),
            line_scale: LineScale::Face(scale),
            face_weight: None,
        });
        (
            height(engine, &style, "Latin 中文"),
            height(engine, &style, "Latin"),
        )
    };
    let (tall, latin) = east_asian(&mut engine, 1.3);
    assert!((tall / east_asian(&mut engine, 2.6).0 - 0.5).abs() < 0.02);
    // Latin text alone keeps its own line height.
    assert_eq!(latin, plain);
}

/// Text and how its style differs from the base style.
type Styled<'a> = (&'a str, fn(&mut SpanStyle));

/// `texts`, each with its own changes to the base style, laid out at 600px.
fn lay_spans(engine: &mut TextEngine, texts: &[Styled<'_>]) -> super::Paragraph {
    let spans: Vec<Span<'_>> = texts
        .iter()
        .map(|(text, change)| {
            let mut style = base();
            change(&mut style);
            Span { text, style }
        })
        .collect();
    engine.paragraph(&spans, &style(600.))
}

fn x_at(paragraph: &super::Paragraph, offset: usize) -> f32 {
    paragraph
        .caret_rect(
            Caret {
                offset,
                affinity: Affinity::Downstream,
            },
            1.,
        )
        .x
}

#[test]
fn hidden_text_takes_no_space_and_keeps_its_positions() {
    let mut engine = engine();
    let paragraph = lay_spans(
        &mut engine,
        &[
            ("ab", |_| {}),
            ("隐藏😀", |s| s.effects.hidden = true),
            ("cd", |_| {}),
        ],
    );
    // "隐藏😀" is four UTF-16 units.
    assert_eq!(paragraph.len(), 8);
    assert!((x_at(&paragraph, 6) - x_at(&paragraph, 2)).abs() < 0.01);
}

#[test]
fn caps_change_letters_but_not_positions() {
    let mut engine = engine();
    let plain = lay_spans(&mut engine, &[("Caps", |_| {})]);
    let all = lay_spans(&mut engine, &[("Caps", |s| s.effects.caps = Caps::All)]);
    let small = lay_spans(&mut engine, &[("Caps", |s| s.effects.caps = Caps::Small)]);
    assert_eq!((all.len(), small.len()), (4, 4));
    let width = |p: &super::Paragraph| x_at(p, 4);
    assert!(width(&all) > width(&plain));
    assert!(width(&all) > width(&plain) && width(&small) < width(&all));
    // Small capitals: "C" at full size, "APS" smaller.
    let sizes: Vec<f32> = small.runs().iter().map(|run| run.size).collect();
    assert_eq!(sizes, [16., 16. * 0.7]);
}

#[test]
fn strikes_fills_and_raising_follow_their_spans() {
    let mut engine = engine();
    let paragraph = lay_spans(
        &mut engine,
        &[
            ("plain ", |_| {}),
            ("struck ", |s| s.effects.strike = Strike::Double),
            ("filled ", |s| s.effects.background = Some(Ink(0xffff00ff))),
            ("up", |s| s.effects.shift = 4.),
        ],
    );
    let runs = paragraph.runs();
    let strikes: Vec<usize> = runs.iter().map(|run| run.strikes.len()).collect();
    assert_eq!(strikes, [0, 2, 0, 0]);
    assert!(
        runs[2]
            .background
            .is_some_and(|(rect, ink)| rect.height > 0. && ink == Ink(0xffff00ff))
    );
    let baseline = |run: &super::GlyphRun| run.glyphs[0].2;
    assert!((baseline(&runs[0]) - baseline(&runs[3]) - 4.).abs() < 0.01);
}

#[test]
fn atoms_and_markers_are_raised_too() {
    let mut engine = engine();
    let raised = SpanStyle {
        effects: Effects {
            shift: 4.,
            ..Effects::default()
        },
        ..base()
    };
    let atom = SpanStyle {
        effects: Effects {
            atom: Some("1".into()),
            ..raised.effects.clone()
        },
        ..base()
    };
    let spans = [("a", base()), ("\u{fffc}", atom)].map(|(text, style)| Span { text, style });
    let marker = Marker {
        text: "1".into(),
        style: raised,
        offset: 0.,
        align: Align::Start,
        gap: MarkerGap::Space,
    };
    let style = ParagraphStyle {
        marker: Some(Arc::new(marker)),
        ..style(400.)
    };
    let paragraph = engine.paragraph(&spans, &style);
    let mut baselines: Vec<f32> = paragraph.runs().iter().map(|r| r.glyphs[0].2).collect();
    baselines.sort_by(f32::total_cmp);
    assert_eq!(baselines.len(), 3);
    assert!((baselines[0] - baselines[1]).abs() < 0.01);
    assert!((baselines[2] - baselines[1] - 4.).abs() < 0.01);
}

/// The x of the caret before each character of `text` laid out at
/// `width`, with `align` and Word's automatic spacing.
fn xs(text: &str, width: f32, align: Align) -> (super::Paragraph, Vec<f32>) {
    let mut engine = engine();
    let paragraph = engine.paragraph(
        &[Span {
            text,
            style: base(),
        }],
        &ParagraphStyle {
            align,
            cjk_spacing: CjkSpacing {
                latin: 0.25,
                numeric: 0.25,
                ..Default::default()
            },
            ..style(width)
        },
    );
    let xs = (0..=text.chars().count())
        .map(|offset| paragraph.caret_rect(Caret::new(offset), 1.).x)
        .collect();
    (paragraph, xs)
}

#[test]
fn ideographs_and_latin_letters_or_digits_get_a_quarter_em_between() {
    let text = "中A文1中，B";
    let (_, spaced) = xs(text, 400., Align::Start);
    let plain = lay(&mut engine(), text, 400.);
    let plain: Vec<f32> = (0..=7)
        .map(|offset| plain.caret_rect(Caret::new(offset), 1.).x)
        .collect();
    // A quarter of 16px before each of the four characters after an
    // ideograph-letter or ideograph-digit boundary; none across the comma.
    let widened: Vec<f32> = (0..7)
        .map(|index| (spaced[index + 1] - spaced[index]) - (plain[index + 1] - plain[index]))
        .collect();
    let expected = [0., 4., 4., 4., 4., 0., 0.];
    assert!(
        widened
            .iter()
            .zip(expected)
            .all(|(got, want)| (got - want).abs() < 0.01),
        "{widened:?}"
    );
    // No gap where a line starts.
    let (paragraph, wrapped) = xs("中中中中中中中中中中AB", 165., Align::Start);
    assert_eq!(paragraph.line_count(), 2);
    assert!(wrapped[10] < 1., "{wrapped:?}");
}

#[test]
fn justified_chinese_spreads_between_its_characters() {
    let text = "字".repeat(25);
    let (paragraph, xs) = xs(&text, 170., Align::Justify);
    assert!(paragraph.line_count() > 1);
    let end = paragraph.line_end(Caret::new(0)).offset;
    let line_end = paragraph
        .caret_rect(
            Caret {
                offset: end,
                affinity: Affinity::Upstream,
            },
            1.,
        )
        .x;
    assert!((line_end - 170.).abs() < 0.5, "line ends at {line_end}");
    // The caret before a character stands before the gap that precedes it.
    let steps: Vec<f32> = (1..end - 1)
        .map(|index| xs[index + 1] - xs[index])
        .collect();
    assert!(
        steps.iter().all(|step| (step - steps[0]).abs() < 0.01),
        "{steps:?}"
    );
    // The last line keeps its natural spacing.
    let natural = lay(&mut engine(), "字字", 170.);
    let last = xs[end + 1] - xs[end];
    assert!((last - natural.caret_rect(Caret::new(1), 1.).x).abs() < 0.01);
}

#[test]
fn spaced_and_justified_lines_hit_the_carets_they_draw() {
    let text = "使用QuireKit编辑文档，第2026版支持中文排版。在页面中排版，再导出 DOCX 与 PDF。";
    for align in [Align::Start, Align::Justify] {
        let (paragraph, _) = xs(text, 150., align);
        for offset in 0..=paragraph.len() {
            let caret = Caret::new(offset);
            let rect = paragraph.caret_rect(caret, 1.);
            let hit = paragraph.hit(rect.x, rect.y + rect.height / 2.);
            assert_eq!(hit.offset, offset, "{align:?} offset {offset} at {rect:?}");
        }
    }
}

#[test]
fn emphasis_marks_sit_over_each_character_and_make_room() {
    let mut engine = engine();
    let plain = lay_spans(&mut engine, &[("前文着重 号", |_| {})]);
    let dotted = lay_spans(
        &mut engine,
        &[
            ("前文", |_| {}),
            ("着重 号", |style| {
                style.effects.emphasis = super::Emphasis::Dot
            }),
        ],
    );
    // Three marks: none over the space.
    let marks = dotted.emphasis_marks();
    assert_eq!(marks.len(), 3);
    for (index, mark) in marks.iter().enumerate() {
        let offset = [2, 3, 5][index];
        let middle = (x_at(&dotted, offset) + x_at(&dotted, offset + 1)) / 2.;
        assert!((mark.rect.x + mark.rect.width / 2. - middle).abs() < 0.5);
        assert!(mark.rect.y + mark.rect.height < mark.baseline - 10.);
    }
    // The line grows by the room over the marks, 0.22em.
    assert!((dotted.height() - plain.height() - 16. * 0.22).abs() < 0.05);
    let commas = lay_spans(
        &mut engine,
        &[("着重号", |style| {
            style.effects.emphasis = super::Emphasis::Comma
        })],
    );
    assert!((commas.height() - plain.height() - 16. * 0.31).abs() < 0.05);
    assert_eq!(commas.emphasis_marks().len(), 3);
    assert!(
        commas
            .emphasis_marks()
            .iter()
            .all(|mark| mark.kind == super::Emphasis::Comma && mark.rect.y < mark.baseline - 12.)
    );
    let under = lay_spans(
        &mut engine,
        &[("着重号", |style| {
            style.effects.emphasis = super::Emphasis::UnderDot
        })],
    );
    assert!(
        under
            .emphasis_marks()
            .iter()
            .all(|mark| mark.rect.y > mark.baseline)
    );
    assert!((under.height() - plain.height() - 16. * 0.22).abs() < 0.05);
}

#[test]
fn scaled_text_widens_its_advances_and_keeps_its_outlines() {
    let mut engine = engine();
    let plain = lay_spans(&mut engine, &[("中文Ab", |_| {}), ("后", |_| {})]);
    let wide = lay_spans(
        &mut engine,
        &[
            ("中文Ab", |style| style.effects.scale = Some(1.2)),
            ("后", |_| {}),
        ],
    );
    let narrow = lay_spans(
        &mut engine,
        &[
            ("中文Ab", |style| style.effects.scale = Some(0.8)),
            ("后", |_| {}),
        ],
    );
    // Each caret inside the scaled span moves by the scale; the unscaled
    // character after it keeps its own width.
    for offset in 1..=4 {
        assert!((x_at(&wide, offset) - x_at(&plain, offset) * 1.2).abs() < 0.05);
        assert!((x_at(&narrow, offset) - x_at(&plain, offset) * 0.8).abs() < 0.05);
    }
    let last = |p: &super::Paragraph| x_at(p, 5) - x_at(p, 4);
    assert!((last(&wide) - last(&plain)).abs() < 0.05);
    // The scaled glyphs are their own run, carrying the scale, at the
    // caret positions.
    let run = &wide.runs()[0];
    assert_eq!(run.scale, 1.2);
    assert!((run.glyphs[1].1 - x_at(&wide, 1)).abs() < 0.05);
    let outline = crate::outline::glyph_outline(&run.font, run.glyphs[0].0, run.size);
    assert!(outline.len() > 4);
    assert!(
        outline
            .iter()
            .any(|step| matches!(step, crate::outline::PathStep::Close))
    );
}

#[test]
fn faces_without_bold_or_italic_are_thickened_and_slanted() {
    let mut engine = engine();
    // DejaVu Sans Mono comes in one regular, upright face.
    let laid = lay_spans(
        &mut engine,
        &[
            ("plain", |style| style.family = "DejaVu Sans Mono".into()),
            ("bold", |style| {
                style.family = "DejaVu Sans Mono".into();
                style.weight = 700.;
            }),
            ("italic", |style| {
                style.family = "DejaVu Sans Mono".into();
                style.italic = true;
            }),
        ],
    );
    let looks: Vec<_> = laid
        .runs()
        .iter()
        .map(|run| (run.embolden, run.slant > 0.2))
        .collect();
    assert_eq!(looks, [(false, false), (true, false), (false, true)]);
}

#[test]
fn letter_spacing_adds_after_each_character() {
    let mut engine = engine();
    let plain = lay_spans(&mut engine, &[("字距Ab", |_| {}), ("后", |_| {})]);
    let spaced = lay_spans(
        &mut engine,
        &[
            ("字距Ab", |style| style.effects.letter_spacing = 2.),
            ("后", |_| {}),
        ],
    );
    for offset in 1..=5 {
        let added = x_at(&spaced, offset) - x_at(&plain, offset);
        assert!(
            (added - 2. * offset.min(4) as f32).abs() < 0.05,
            "{offset}: {added}"
        );
    }
}

#[test]
fn inline_objects_take_their_size_and_stand_on_the_baseline() {
    let mut engine = engine();
    let plain = lay_spans(&mut engine, &[("ab", |_| {})]);
    let paragraph = lay_spans(
        &mut engine,
        &[
            ("ab", |_| {}),
            ("\u{fffc}", |s| {
                s.effects.object = Some(super::InlineObject {
                    id: 7,
                    width: 120.,
                    height: 80.,
                    depth: 0.,
                })
            }),
            ("cd", |_| {}),
        ],
    );
    assert_eq!(paragraph.len(), 5);
    let [placed] = paragraph.objects() else {
        panic!("one object: {:?}", paragraph.objects());
    };
    assert_eq!((placed.id, placed.offset), (7, 2));
    assert_eq!((placed.rect.width, placed.rect.height), (120., 80.));
    // The line grows to hold it; the text after it starts past it.
    assert!(paragraph.height() >= 80. && paragraph.height() > plain.height());
    assert!((x_at(&paragraph, 3) - (x_at(&paragraph, 2) + 120.)).abs() < 0.01);
    let baseline = paragraph.runs()[0].glyphs[0].2;
    assert!((placed.rect.y + placed.rect.height - baseline).abs() < 0.01);
}

#[test]
fn inline_objects_reach_below_the_baseline_by_their_depth() {
    let mut engine = engine();
    let plain = lay_spans(&mut engine, &[("ab", |_| {})]);
    let paragraph = lay_spans(
        &mut engine,
        &[
            ("ab", |_| {}),
            ("\u{fffc}", |s| {
                s.effects.object = Some(super::InlineObject {
                    id: 0,
                    width: 20.,
                    height: 60.,
                    depth: 45.,
                })
            }),
        ],
    );
    let [placed] = paragraph.objects() else {
        panic!("one object: {:?}", paragraph.objects());
    };
    let baseline = paragraph.runs()[0].glyphs[0].2;
    assert!((placed.rect.y + 15. - baseline).abs() < 0.01);
    assert!((baseline - plain.runs()[0].glyphs[0].2).abs() < 1.);
    assert!(paragraph.height() >= placed.rect.y + 60.);
}

#[test]
fn the_mark_past_a_paragraphs_end_is_as_tall_as_its_lines_selection() {
    let mut engine = engine();
    let paragraph = lay(&mut engine, &"字".repeat(30), 160.);
    let end = paragraph.len();
    let last = *paragraph.selection_rects(0..end).last().unwrap();
    let mark = paragraph.line_mark_rect(Caret::new(end), 6.);
    assert_eq!(
        (mark.y, mark.height),
        (last.y, last.height),
        "{mark:?} {last:?}"
    );
    assert!(
        (mark.x - (last.x + last.width)).abs() < 0.5,
        "it starts where the text ends"
    );
}

#[test]
fn a_right_to_left_paragraph_starts_at_its_right_edge() {
    let mut engine = engine();
    let text = "abc";
    let lay_out = |engine: &mut TextEngine, direction| {
        engine.paragraph(
            &[Span {
                text,
                style: base(),
            }],
            &ParagraphStyle {
                direction,
                ..style(400.)
            },
        )
    };
    let ltr = lay_out(&mut engine, Direction::Auto);
    let rtl = lay_out(&mut engine, Direction::Rtl);
    let start = |paragraph: &super::Paragraph| paragraph.caret_rect(Caret::new(0), 1.).x;
    assert!(start(&ltr) < 1., "{}", start(&ltr));
    // Latin text keeps its order, the line against the right edge.
    let (first, end) = (start(&rtl), rtl.caret_rect(Caret::new(text.len()), 1.).x);
    assert!(
        first.min(end) > 350. && first.max(end) <= 400.5,
        "{first} {end}"
    );
}

#[test]
fn east_asian_characters_stand_upright_in_turned_lines() {
    let mut engine = engine();
    let text = "竖A，（";
    let set = |engine: &mut TextEngine, upright| {
        let spans = [Span {
            text,
            style: style(400.).base,
        }];
        engine.paragraph(
            &spans,
            &ParagraphStyle {
                upright,
                ..style(400.)
            },
        )
    };
    let (flat, turned) = (set(&mut engine, false), set(&mut engine, true));
    assert_eq!(flat.height(), turned.height());
    assert!(flat.runs().iter().all(|run| run.upright.is_empty()));
    // By pen position: the ideograph and the comma stand, the letter and the
    // bracket turn with the line.
    let glyphs = |paragraph: &super::Paragraph| {
        let mut all: Vec<(f32, u32, bool)> = paragraph
            .runs()
            .iter()
            .flat_map(|run| {
                run.glyphs.iter().enumerate().map(|(index, &(id, x, _))| {
                    let stands = run.upright.get(index).is_some_and(Option::is_some);
                    (x, id, stands)
                })
            })
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all
    };
    let (flat, turned) = (glyphs(&flat), glyphs(&turned));
    let stands: Vec<bool> = turned.iter().map(|glyph| glyph.2).collect();
    assert_eq!(stands, [true, false, true, false]);
    // The comma takes another glyph, its vertical form.
    assert_ne!(flat[2].1, turned[2].1);
    assert_eq!(flat[2].0, turned[2].0);
}

#[test]
fn marked_text_takes_its_markup_and_a_bar_beside_its_lines() {
    let mut engine = engine();
    let red = Ink(0xd13438ff);
    let mut marked = base();
    marked.effects.markup = Some(Arc::new(Markup {
        ink: Some(red),
        through: Some(MarkupLine {
            ink: red,
            double: true,
        }),
        bar: Some(Bar { ink: red, owner: 7 }),
        ..Markup::default()
    }));
    let words = "字".repeat(12);
    let spans = [("前面", base()), (&*words, marked), ("后面", base())];
    let spans = spans.map(|(text, style)| Span { text, style });
    let paragraph = engine.paragraph(&spans, &style(160.));

    assert_eq!(paragraph.barred(), [(2..14, 7)]);
    assert_eq!(paragraph.line_count(), 2);
    let extents: Vec<(f32, f32)> = paragraph.line_extents().collect();
    let bars: Vec<(f32, f32)> = paragraph.bars().iter().map(|b| (b.top, b.bottom)).collect();
    assert_eq!(bars, extents);
    for run in paragraph.runs() {
        let in_markup = run.ink == red;
        assert_eq!(run.markup.len(), if in_markup { 2 } else { 0 });
        for (line, ink) in &run.markup {
            assert_eq!(*ink, red);
            assert!(line.y < run.glyphs[0].2, "through the text");
        }
    }
    assert!(paragraph.runs().iter().any(|run| run.ink == red));
}

fn lay_underlined(engine: &mut TextEngine, texts: &[(&str, Effects)]) -> super::Paragraph {
    let spans: Vec<Span<'_>> = texts
        .iter()
        .map(|(text, effects)| Span {
            text,
            style: SpanStyle {
                effects: effects.clone(),
                ..base()
            },
        })
        .collect();
    engine.paragraph(&spans, &style(600.))
}

fn underlined(underline: Underline) -> Effects {
    Effects {
        underline: Some(underline),
        ..Effects::default()
    }
}

#[test]
fn an_underline_runs_on_under_fonts_tabs_and_atoms() {
    let mut engine = engine();
    let line = underlined(Underline::default());
    let field = Effects {
        atom: Some("第一".into()),
        ..line.clone()
    };
    let paragraph = lay_underlined(
        &mut engine,
        &[
            ("前", Effects::default()),
            ("文字 text\t", line),
            ("\u{fffc}", field),
        ],
    );
    let [underline] = paragraph.underlines() else {
        panic!("one underline: {:?}", paragraph.underlines());
    };
    let [stroke] = underline.lines[..] else {
        panic!("one line");
    };
    let start = paragraph.caret_rect(Caret::new(1), 0.).x;
    let end = paragraph.caret_rect(Caret::new(10), 0.).x;
    assert!((stroke.x - start).abs() < 0.01);
    assert!((stroke.x + stroke.width - end).abs() < 0.01);
    assert!(stroke.y > underline.baseline);
}

#[test]
fn word_underlines_leave_the_space_between_words() {
    let mut engine = engine();
    let words = underlined(Underline {
        words: true,
        ..Underline::default()
    });
    let paragraph = lay_underlined(&mut engine, &[("two words ", words)]);
    let lines: Vec<_> = paragraph.underlines().iter().map(|u| u.lines[0]).collect();
    assert_eq!(lines.len(), 2);
    let gap = paragraph.caret_rect(Caret::new(4), 0.).x - paragraph.caret_rect(Caret::new(3), 0.).x;
    assert!((lines[1].x - lines[0].x - lines[0].width - gap).abs() < 0.01);
}

#[test]
fn underlines_are_heavy_double_dashed_or_wavy() {
    let mut engine = engine();
    let mut set = |underline| {
        let paragraph = lay_underlined(&mut engine, &[("下划线", underlined(underline))]);
        paragraph.underlines()[0].clone()
    };
    let plain = set(Underline::default());
    let heavy = set(Underline {
        heavy: true,
        ..Underline::default()
    });
    assert_eq!(heavy.lines[0].thickness, plain.lines[0].thickness * 2.);
    let double = set(Underline {
        double: true,
        ..Underline::default()
    });
    assert_eq!(double.lines.len(), 2);
    assert!(double.lines[1].y > double.lines[0].y + double.lines[0].thickness);
    assert_eq!(plain.strokes(plain.lines[0]).count(), 1);

    let dashed = set(Underline {
        pattern: UnderlinePattern::DotDash,
        ..Underline::default()
    });
    let line = dashed.lines[0];
    let strokes: Vec<_> = dashed.strokes(line).collect();
    assert!((strokes[0].width / strokes[1].width - 6.).abs() < 0.01);
    let last = strokes.last().unwrap();
    assert!(last.x + last.width <= line.x + line.width + 0.01);

    let wave = set(Underline {
        pattern: UnderlinePattern::Wave,
        ..Underline::default()
    });
    let curves: Vec<_> = wave.wave(wave.lines[0]).collect();
    assert!(curves[0].control.1 > curves[0].to.1 && curves[1].control.1 < curves[1].to.1);
    assert!((curves.last().unwrap().to.0 - line.x - line.width).abs() < 0.01);
}

#[test]
fn offsets_map_both_ways_across_widths() {
    let text = "a字😀b";
    let offsets = Offsets::new(&[Span {
        text,
        style: base(),
    }]);
    assert_eq!(offsets.len(), 5);
    assert_eq!(
        (0..=5).map(|o| offsets.byte(o)).collect::<Vec<_>>(),
        [0, 1, 4, 4, 8, 9]
    );
    assert_eq!([0, 1, 4, 8, 9].map(|b| offsets.utf16(b)), [0, 1, 2, 4, 5]);
    // Inside a character: its start.
    assert_eq!(offsets.utf16(2), 1);
    assert_eq!(offsets.utf16(6), 2);
}

/// `text` under `guide`, which is half as tall and raised 16 pixels.
fn guided(text: &str, guide: &str, align: GuideAlign) -> Effects {
    let small = SpanStyle {
        size: base().size / 2.,
        ..base()
    };
    Effects {
        grouped: grouped(
            text,
            GroupForm::Guided {
                guide: Box::new((guide.into(), small)),
                raise: 16.,
                align,
            },
        ),
        ..Effects::default()
    }
}

fn grouped(text: &str, form: GroupForm) -> Option<Arc<Grouped>> {
    Some(Arc::new(Grouped {
        units: text.encode_utf16().count() + 2,
        text: vec![(text.into(), base())],
        style: base(),
        form,
    }))
}

#[test]
fn guided_text_is_one_unit_over_all_its_offsets() {
    let mut engine = engine();
    let paragraph = lay_underlined(
        &mut engine,
        &[
            ("前", Effects::default()),
            ("\u{fffc}", guided("汉语", "hànyǔ", GuideAlign::Center)),
            ("后", Effects::default()),
        ],
    );
    let x = |offset| x_at(&paragraph, offset);
    assert!(x(5) > x(1) && x(6) > x(5));
    for inside in 2..5 {
        assert_eq!(x(inside), x(1));
    }
    let width = x(5) - x(1);
    let y = paragraph.caret_rect(Caret::new(1), 0.).y + 5.;
    assert_eq!(paragraph.hit(x(1) + width * 0.3, y).offset, 1);
    assert_eq!(paragraph.hit(x(1) + width * 0.7, y).offset, 5);
    assert_eq!(paragraph.next_visual(Caret::new(1)).unwrap().offset, 5);
    assert_eq!(paragraph.previous_visual(Caret::new(5)).unwrap().offset, 1);
}

#[test]
fn a_guide_stands_over_its_text_and_the_line_makes_room() {
    let mut engine = engine();
    let plain = lay_underlined(&mut engine, &[("汉", Effects::default())]);
    let mut set = |align| {
        let effects = guided("汉", "zhuang", align);
        lay_underlined(&mut engine, &[("\u{fffc}", effects)])
    };
    let centered = set(GuideAlign::Center);
    let [text, guide] = centered.runs() else {
        panic!("two runs");
    };
    assert!((text.glyphs[0].2 - guide.glyphs[0].2 - 16.).abs() < 0.01);
    let middle = |run: &super::GlyphRun| run.rect.x + run.rect.width / 2.;
    assert!((middle(text) - middle(guide)).abs() < 0.01);
    assert!(guide.rect.y >= 0. && centered.height() > plain.height());

    let left = set(GuideAlign::Left);
    assert_eq!(left.runs()[0].rect.x, left.runs()[1].rect.x);
    let right = set(GuideAlign::Right);
    let end = |run: &super::GlyphRun| run.rect.x + run.rect.width;
    assert!((end(&right.runs()[0]) - end(&right.runs()[1])).abs() < 0.01);
}

/// A line with only `text` set as `form`, between two characters.
fn unit(text: &str, form: GroupForm, upright: bool) -> super::Paragraph {
    let around = Effects::default();
    let effects = Effects {
        grouped: grouped(text, form),
        ..Effects::default()
    };
    let spans = [
        ("前", around.clone()),
        ("\u{fffc}", effects),
        ("后", around),
    ];
    let spans = spans.map(|(text, effects)| Span {
        text,
        style: SpanStyle { effects, ..base() },
    });
    let style = ParagraphStyle {
        upright,
        ..style(400.)
    };
    engine().paragraph(&spans, &style)
}

/// Where the glyphs of the unit have their pens, from the unit's start and
/// its line's baseline.
fn pens(paragraph: &super::Paragraph) -> Vec<(f32, f32)> {
    let runs = paragraph.runs();
    let line = runs[0].glyphs[0];
    let around = |run: &&super::GlyphRun| run.size == 16. && run.glyphs[0].2 == line.2;
    let start = x_at(paragraph, 1);
    let own = runs
        .iter()
        .filter(|run| !around(run) || !run.upright.is_empty());
    let pens = own.flat_map(|run| &run.glyphs);
    pens.map(|&(_, x, y)| (x - start, y - line.2)).collect()
}

#[test]
fn two_lines_in_one_are_broken_at_half_their_width() {
    let set = unit("一二三四五", GroupForm::TwoLines { brackets: None }, false);
    let pens = pens(&set);
    let near = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 0.1 && (a.1 - b.1).abs() < 0.1;
    // Characters of 8 pixels, three over two spread to the same width.
    let low = 8. * 0.29;
    let expected = [(0., -8.), (8., -8.), (16., -8.), (0., low), (16., low)];
    assert_eq!(pens.len(), 5);
    for (pen, expected) in pens.iter().zip(expected) {
        assert!(near(*pen, expected), "{pens:?}");
    }
    assert!((x_at(&set, 8) - x_at(&set, 1) - 24.).abs() < 0.1);
    let plain = lay_underlined(&mut engine(), &[("前", Effects::default())]);
    assert!(
        (set.height() - plain.height()).abs() < 0.1,
        "{} {}",
        set.height(),
        plain.height()
    );

    let brackets = Some(('(', ')'));
    let framed = unit("一二三四五", GroupForm::TwoLines { brackets }, false);
    assert_eq!(
        framed.runs().iter().filter(|run| run.size == 16.).count(),
        4
    );
    assert!(x_at(&framed, 8) - x_at(&framed, 1) > 28.);
}

#[test]
fn two_lines_in_one_keep_words_whole() {
    let rows = |text| {
        let set = unit(text, GroupForm::TwoLines { brackets: None }, false);
        let pens = pens(&set);
        let upper = pens.iter().filter(|pen| pen.1 < -1.).count();
        (upper, pens.len() - upper)
    };
    assert_eq!(rows("ABCD双行"), (4, 2));
    // Nothing to break: it stays on the line of the text.
    assert_eq!(rows("ABCDEFG"), (0, 7));
}

#[test]
fn turned_text_reads_upwards_around_the_middle_of_an_ideograph() {
    let set = unit("ABCDEFG", GroupForm::Turned { compress: false }, false);
    let run = set.runs().iter().find(|run| !run.upright.is_empty());
    let run = run.expect("turned");
    let baseline = set.runs()[0].glyphs[0].2;
    let center = run.upright[0].unwrap();
    assert!((baseline - center.1 - 16. * 0.36).abs() < 0.1);
    assert!(run.upright.iter().all(|other| *other == Some(center)));
    // It is as wide as a line is high, and its line grows to its length.
    let width = x_at(&set, 10) - x_at(&set, 1);
    assert!((width - run.rect.width).abs() < 0.1 && width < 24.);
    assert!(run.rect.height > 50. && set.height() >= run.rect.height);

    let top = center.1 - run.rect.height / 2.;
    assert!((run.rect.y - top).abs() < 0.1);

    let tight = unit("ABCDEFG", GroupForm::Turned { compress: true }, false);
    let run = tight.runs().iter().find(|run| !run.upright.is_empty());
    let run = run.expect("turned");
    assert!((run.rect.height - 16.).abs() < 0.1 && run.scale < 0.5);
}

#[test]
fn units_stand_up_in_vertical_text() {
    let form = || GroupForm::TwoLines { brackets: None };
    let stand = |set: &super::Paragraph| {
        let small = set.runs().iter().filter(|run| run.size == 8.);
        small.flat_map(|run| &run.upright).flatten().count()
    };
    assert_eq!(stand(&unit("一二三四", form(), true)), 4);
    assert_eq!(stand(&unit("一二三四", form(), false)), 0);
}

#[test]
fn a_hanging_first_line_keeps_out_with_what_hangs() {
    let mut engine = engine();
    let beside = Exclusion {
        top: 0.,
        bottom: 1.,
        left: -50.,
        right: 100.,
        side: Some(WrapSide::Both),
    };
    let hanging = ParagraphStyle {
        first_line: -30.,
        exclusions: vec![beside],
        ..style(400.)
    };
    let paragraph = set(&mut engine, "text", &hanging);
    assert!((paragraph.runs()[0].rect.x - 100.).abs() < 0.01);
}

#[test]
fn word_lines_go_by_their_text_not_the_paragraphs_style() {
    let mut engine = engine();
    let small = SpanStyle {
        size: base().size / 2.,
        ..base()
    };
    let mut height = |text: &str, span: &SpanStyle, base: &SpanStyle, line_height| {
        let style = ParagraphStyle {
            base: base.clone(),
            line_height,
            ..style(400.)
        };
        let span = Span {
            text,
            style: span.clone(),
        };
        engine.paragraph(&[span], &style).height()
    };
    let word = LineHeight::Metrics(1.);
    let own = height("text", &small, &small, word);
    let tall = height("text", &base(), &base(), word);
    assert!(own < tall);
    assert_eq!(height("text", &small, &base(), word), own);
    // A line without text has only the paragraph's style.
    assert_eq!(height("", &base(), &base(), word), tall);
    assert_eq!(height("text\n", &small, &base(), word), 2. * own);
    // An exact height stays so when the text is larger than the style.
    let exact = LineHeight::Exact(40.);
    assert_eq!(height("text", &base(), &small, exact), 40.);
    // CSS counts the paragraph's style in.
    let css = LineHeight::FontSize(1.5);
    let of_base = height("text", &base(), &base(), css);
    assert!(height("text", &small, &base(), css) >= of_base);
}

/// The tops and bottoms of `text`'s lines, set as `style` says.
fn line_tops(style: &ParagraphStyle, text: &str) -> Vec<(f32, f32)> {
    let span = Span {
        text,
        style: style.base.clone(),
    };
    engine().paragraph(&[span], style).line_extents().collect()
}

#[test]
fn lines_take_whole_steps_of_the_grid() {
    let on_grid = |size: f32, line_height: LineHeight| {
        let mut style = style(600.);
        style.base.size = size;
        style.base.line_scale = LineScale::Size(1.3);
        style.line_height = line_height;
        style.line_grid = Some(21.);
        let lines = line_tops(&style, "一\n二");
        assert_eq!(lines.len(), 2);
        lines[1].1
    };
    assert_eq!(on_grid(14., LineHeight::Metrics(1.)), 42.);
    assert_eq!(on_grid(20., LineHeight::Metrics(1.)), 84.);
    assert_eq!(on_grid(14., LineHeight::Metrics(1.5)), 63.);
    assert_eq!(on_grid(14., LineHeight::AtLeast(30.)), 60.);
    assert_eq!(on_grid(14., LineHeight::Exact(30.)), 60.);
}

#[test]
fn a_font_box_leaves_out_the_line_gap_and_is_not_rounded() {
    let height = |line_scale: LineScale| {
        let mut style = style(600.);
        style.base.line_scale = line_scale;
        style.line_height = LineHeight::Metrics(1.);
        let span = Span {
            text: "宋",
            style: style.base.clone(),
        };
        engine().paragraph(&[span], &style).height()
    };
    assert!((height(LineScale::Face(2.)) - 2. * height(LineScale::Face(1.))).abs() < 0.01);
    assert!((height(LineScale::Size(1.296875)) - 20.75).abs() < 0.01);
}

#[test]
fn text_fills_both_sides_of_what_it_keeps_out_of() {
    let mut engine = engine();
    let text = "The quick brown fox jumps over the lazy dog while seven wizards quietly box up \
        their jars of liquid and go home";
    let plain = set(&mut engine, text, &style(400.));
    let line = plain.line_extents().next().unwrap().1;
    let around = ParagraphStyle {
        exclusions: vec![Exclusion {
            top: 0.,
            bottom: line * 1.5,
            left: 120.,
            right: 260.,
            side: Some(WrapSide::Both),
        }],
        ..style(400.)
    };
    let paragraph = set(&mut engine, text, &around);
    // The two lines beside it have text on both sides and none in it.
    for row in 0..2 {
        let (top, bottom) = paragraph.line_extents().nth(row).unwrap();
        let on_row = |run: &&super::GlyphRun| {
            let middle = run.rect.y + run.rect.height / 2.;
            (top..bottom).contains(&middle)
        };
        let runs: Vec<_> = paragraph.runs().iter().filter(on_row).collect();
        assert!(runs.iter().any(|run| run.rect.x < 120.));
        assert!(runs.iter().any(|run| run.rect.x >= 260.));
        for run in runs {
            // Spaces ending the text before the gap may hang into it.
            let reads = |&(start, end): &(u32, u32)| &run.text[start as usize..end as usize];
            let spaces = run
                .sources
                .iter()
                .rev()
                .take_while(|source| reads(source).trim().is_empty());
            let end = match run.glyphs.get(run.glyphs.len() - spaces.count()) {
                Some(space) => space.1,
                None => run.rect.x + run.rect.width,
            };
            assert!(end <= 120.5 || run.rect.x >= 259.5, "{row} {:?}", run.rect);
        }
    }
    let extents: Vec<_> = paragraph.line_extents().collect();
    assert_eq!(extents.len(), paragraph.line_count());
    assert!((paragraph.height() - extents.last().unwrap().1).abs() < 0.01);
    assert!((paragraph.height() - line * extents.len() as f32).abs() < 2.);
    // Each place in the text is found again where its caret stands.
    for offset in 0..text.len() {
        let caret = Caret::new(offset);
        let rect = paragraph.caret_rect(caret, 0.);
        let hit = paragraph.hit(rect.x, rect.y + rect.height / 2.);
        let found = paragraph.caret_rect(hit, 0.);
        assert!((found.x - rect.x).abs() < 0.01, "{offset}");
        assert_eq!(found.y, rect.y, "{offset}");
    }
    // Down from the right of the first line goes to the right of the second.
    let right = paragraph.hit(300., line / 2.);
    let LineMove::Moved(below) = paragraph.move_line(right, 1, None) else {
        panic!("a second line")
    };
    let rect = paragraph.caret_rect(below, 0.);
    assert!(rect.x >= 259. && rect.y > line / 2., "{rect:?}");
    // A selection across the gap covers no part of it.
    let rects = paragraph.selection_rects(0..text.len());
    for rect in rects.iter().filter(|rect| rect.y < line * 1.4) {
        assert!(rect.x + rect.width <= 125. || rect.x >= 259.5, "{rect:?}");
    }
}

#[test]
fn the_end_takes_room_in_the_last_line_only() {
    let lines = |text: &str, end: Option<f32>| {
        let mut style = style(600.);
        style.line_height = LineHeight::Metrics(1.);
        style.end = end.map(|size| Arc::new(SpanStyle { size, ..base() }));
        line_tops(&style, text)
            .iter()
            .map(|(top, bottom)| bottom - top)
            .collect::<Vec<_>>()
    };
    let plain = lines("一\n二", None);
    let ended = lines("一\n二", Some(32.));
    assert_eq!(ended[0], plain[0]);
    assert!(
        (ended[1] / plain[1] - 2.).abs() < 0.1,
        "{plain:?} {ended:?}"
    );
    // An end no taller than the text changes nothing.
    assert_eq!(lines("一\n二", Some(8.)), plain);
    // Lines of a set height stay as tall.
    let mut exact = style(600.);
    exact.line_height = LineHeight::Exact(30.);
    exact.end = Some(Arc::new(SpanStyle {
        size: 32.,
        ..base()
    }));
    let exact = line_tops(&exact, "一\n二");
    assert!(
        exact.iter().all(|(top, bottom)| bottom - top == 30.),
        "{exact:?}"
    );
    // The only line of an empty paragraph is the end's alone.
    assert!(lines("", Some(8.))[0] < plain[0]);
}

#[test]
fn font_lines_are_not_rounded_to_pixels() {
    let mut engine = engine();
    let mut height = |size: f32| {
        let mut style = style(6000.);
        style.line_height = LineHeight::Metrics(1.);
        let text = Span {
            text: "text",
            style: SpanStyle { size, ..base() },
        };
        engine.paragraph(&[text], &style).height()
    };
    let one = height(1000.) / 1000.;
    for size in [13.3, 14.7, 18.6] {
        assert!((height(size) - one * size).abs() < 0.01, "{size}");
    }
}

#[test]
fn exact_lines_mixing_fonts_stay_exact() {
    let mut style = style(600.);
    style.line_height = LineHeight::Exact(30.);
    let span = |text, family: &str| Span {
        text,
        style: SpanStyle {
            family: family.to_owned().into(),
            ..base()
        },
    };
    let spans = [
        span("text ", "Noto Sans SC"),
        span("text", "DejaVu Sans Mono"),
    ];
    let paragraph = engine().paragraph(&spans, &style);
    assert_eq!(paragraph.height(), 30.);
}

/// What each glyph of `paragraph` reads, by run.
fn read(paragraph: &super::Paragraph) -> Vec<Vec<&str>> {
    let of_run = |run: &'_ super::GlyphRun| -> Vec<(usize, usize)> {
        let range = |&(start, end): &(u32, u32)| (start as usize, end as usize);
        run.sources.iter().map(range).collect()
    };
    let runs = paragraph.runs().iter();
    runs.map(|run| {
        assert_eq!(run.glyphs.len(), run.sources.len());
        let ranges = of_run(run).into_iter();
        ranges.map(|(start, end)| &run.text[start..end]).collect()
    })
    .collect()
}

#[test]
fn glyphs_know_the_characters_they_draw() {
    let mut engine = engine();
    let paragraph = lay(&mut engine, "第一条 office，𠮷", 400.);
    let text: String = read(&paragraph).concat().concat();
    assert_eq!(text, "第一条 office，𠮷");

    let spans = [Span {
        text: "officer",
        style: base(),
    }];
    let paragraph = engine.paragraph(&spans, &style(400.));
    let read_ = read(&paragraph).concat();
    assert_eq!(read_.concat(), "officer");
    // A ligature reads all the letters it draws.
    assert!(
        read_.iter().any(|glyph| glyph.len() > 1) || read_.len() == 7,
        "{read_:?}"
    );

    // From the left, right-to-left text is read from its end.
    let paragraph = lay(&mut engine, "الكمية", 400.);
    let mut letters = read(&paragraph).concat();
    letters.reverse();
    letters.dedup();
    assert_eq!(letters.concat(), "الكمية");
}

#[test]
fn vertical_forms_read_as_the_characters_written() {
    let mut vertical = style(400.);
    vertical.upright = true;
    let families = ["PingFang SC", "Songti SC", "STKaiti"];
    let installed = system(&families).map(|engine| (engine, &families[..]));
    for (mut engine, families) in [(engine(), &["Noto Sans SC"][..])]
        .into_iter()
        .chain(installed)
    {
        for &family in families {
            let mut set = base();
            set.family = Arc::from(family);
            let spans = [Span {
                text: "你好，世界。",
                style: set,
            }];
            let paragraph = engine.paragraph(&spans, &vertical);
            let mut text: Vec<char> = read(&paragraph).concat().concat().chars().collect();
            text.sort_unstable();
            let mut written: Vec<char> = "你好，世界。".chars().collect();
            written.sort_unstable();
            assert_eq!(text, written, "{family}");
        }
    }
}

#[test]
fn symbols_are_found_whatever_the_font() {
    // The symbols come from the fonts of symbols macOS has.
    let Some(mut engine) = system(&["Helvetica Neue", "PingFang SC", "Apple Symbols"]) else {
        return;
    };
    let fonts = [
        "\"MS Gothic\", system-ui, sans-serif",
        "\"Helvetica Neue\", sans-serif",
        "\"PingFang SC\"",
    ];
    for family in fonts {
        let style = ParagraphStyle {
            base: SpanStyle {
                family: family.into(),
                ..base()
            },
            ..style(400.)
        };
        for symbol in ["☐", "☑", "☒", "✔", "✘", "→", "⇒", "■", "审批：☐ 已归档：☒"]
        {
            let span = Span {
                text: symbol,
                style: style.base.clone(),
            };
            let paragraph = engine.paragraph(&[span], &style);
            let glyphs = paragraph.runs().iter().flat_map(|run| &run.glyphs);
            assert!(
                glyphs.clone().count() > 0 && glyphs.clone().all(|glyph| glyph.0 != 0),
                "{symbol} in {family}"
            );
        }
    }
}

#[test]
fn symbols_leave_the_text_around_them_in_its_font() {
    let Some(mut engine) = system(&["PingFang SC", "Apple Symbols"]) else {
        return;
    };
    let lay = |engine: &mut TextEngine, text| {
        let style = SpanStyle {
            family: Arc::from("PingFang SC"),
            ..base()
        };
        engine.paragraph(&[Span { text, style }], &self::style(400.))
    };
    let alone = lay(&mut engine, "已归档");
    let among = lay(&mut engine, "已归档☐");
    assert_eq!(among.runs()[0].face, alone.runs()[0].face);
    assert_eq!(among.runs()[0].glyphs, alone.runs()[0].glyphs);
}

/// An engine on another thread finds the same fonts.
#[test]
fn engines_that_share_fonts_find_the_same_symbols() {
    let mut engine = engine();
    let mut other = TextEngine::with_fonts(engine.fonts());
    let faces = |engine: &mut TextEngine| -> Vec<_> {
        let paragraph = lay(engine, "☐✔", 400.);
        let runs = paragraph.runs().iter();
        runs.map(|run| run.face.clone()).collect()
    };
    assert_eq!(faces(&mut engine), faces(&mut other));
}

#[test]
fn a_fitted_string_scales_to_its_target_and_breaks_only_at_the_edges() {
    let mut engine = engine();
    let group = |text, id, width| {
        let mut style = base();
        style.effects.fit = Some(super::WidthGroup { id, width });
        Span { text, style }
    };
    let narrow = engine.paragraph(&[group("一二", 1, 24.), group("三四", 1, 24.)], &style(50.));
    assert!((x_at(&narrow, 4) - 24.).abs() < 0.1);
    assert!((x_at(&narrow, 2) - 12.).abs() < 0.1);
    let joined = engine.paragraph(
        &[
            group("一二", 1, 50.),
            group("三四", 1, 50.),
            group("五六", 2, 50.),
        ],
        &style(41.),
    );
    assert_eq!(joined.line_count(), 2);
    assert_eq!(
        joined.caret_rect(Caret::new(0), 1.).y,
        joined.caret_rect(Caret::new(3), 1.).y
    );
    assert!(joined.caret_rect(Caret::new(5), 1.).y > joined.caret_rect(Caret::new(3), 1.).y);
    let broken = engine.paragraph(&[group("一二\n三四", 1, 24.)], &style(80.));
    assert_eq!(broken.line_count(), 2);
    assert!((x_at(&broken, 2) - 24.).abs() < 0.1);
    assert!((x_at(&broken, 5) - 24.).abs() < 0.1);
}

#[test]
fn closing_punctuation_lends_only_the_space_the_line_needs() {
    let mut engine = engine();
    let mut measure = |text: &str, width, compress| {
        let mut style = style(width);
        style.cjk_spacing.compress_punctuation = compress;
        let paragraph = engine.paragraph(
            &[Span {
                text,
                style: base(),
            }],
            &style,
        );
        let end = paragraph.caret_rect(Caret::new(4), 1.).x;
        (paragraph.line_count(), end)
    };
    for text in ["中，国文", "中。国文", "中、国文"] {
        let (lines, width) = measure(text, 160., false);
        assert_eq!(lines, 1);
        assert_eq!(measure(text, 160., true), (1, width));
        assert_eq!(measure(text, width - 4., false).0, 2);
        let (lines, end) = measure(text, width - 4., true);
        assert_eq!(lines, 1);
        assert!((end - (width - 4.)).abs() < 0.02);
        assert_eq!(measure(text, width - 9., true).0, 2);
    }
    assert_eq!(measure("中文中文", 60., true).0, 2);
}
