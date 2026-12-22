//! 插入与删除，对应 `visual/edit.ts`。

use super::{
    Edit, Selection, Slot, caret_at_source, child_span, input, is_valid, scripts, slots, text,
    text_of, units,
};
use crate::{
    js::is_space,
    latex::{
        MAX_SOURCE,
        model::{Document, Expression, TextPart},
        parse_math_latex,
    },
    templates::{MARKER, Template, focus},
};

/// 换进来的内容。
enum Piece<'a> {
    Source(&'a str),
    /// 模板的写法，选中的内容放到记号处。
    Pattern(&'a str),
}

fn resolve<'a>(slots: &'a [Slot<'a>], selection: &Selection) -> Option<&'a Slot<'a>> {
    let valid = is_valid(slots, selection);
    let mut slots = slots.iter().filter(|_| valid);
    slots.find(|slot| slot.id == selection.focus.slot)
}

/// 用 `piece` 换掉选中的内容，其余源码不动。
fn replace(document: &Document, selection: &Selection, piece: Piece) -> Option<Edit> {
    let slots = slots(document);
    let slot = resolve(&slots, selection)?;
    let (low, high) = selection.bounds();
    let source = units(&document.latex);
    let span = |index: usize| child_span(&slot.children[index], &source);
    let count = slot.children.len();
    // 加在末尾时紧接最后一个成分，不放到空白或注释之后。
    let from = match (low < count, count) {
        (true, _) => span(low).0,
        (false, 0) => slot.from,
        (false, _) => span(count - 1).1,
    };
    let to = if high > low { span(high - 1).1 } else { from };
    let fragment = text_of(&source[from..to]);
    let (inserted, caret) = match piece {
        Piece::Source(source) => (source.to_owned(), None),
        Piece::Pattern(pattern) => {
            let (before, after) = pattern.split_once(MARKER)?;
            if after.contains(MARKER) {
                return None;
            }
            let filled = format!("{before}{fragment}");
            let caret = filled.encode_utf16().count();
            (filled + after, Some(caret))
        }
    };
    let prefix = text_of(&source[slot.from..from]);
    let suffix = text_of(&source[to..slot.to]);
    let space = |apart: bool| if apart { " " } else { "" };
    // 命令名与新挨着的字母之间加空格。
    let next = if inserted.is_empty() {
        &suffix
    } else {
        &inserted
    };
    let before = space(input::runs_on(&prefix, next));
    let head = format!("{prefix}{before}{inserted}");
    let after = space(input::runs_on(&head, &suffix));
    let content = format!("{head}{after}{suffix}");
    let (open, close) = if slot.wrap { ("{", "}") } else { ("", "") };
    let latex = format!(
        "{}{open}{content}{close}{}",
        text_of(&source[..slot.from]),
        text_of(&source[slot.to..])
    );
    let next = parse_math_latex(&latex).ok()?;
    let start = from + before.len() + open.len();
    let length = inserted.encode_utf16().count();
    let caret = match caret {
        Some(caret) => focus(&next, start, length, start + caret),
        None => start + length,
    };
    Some(Edit {
        latex,
        selection: Selection {
            focus: caret_at_source(&next, caret),
            anchor: None,
        },
    })
}

/// 插入键入或粘贴的字符。
///
/// 多个字符里有 LaTeX 语法时按整段公式插入，不完整就拒绝；单个语法字符转义；
/// 汉字等写进 `\text{}`；符号之间的空格忽略。
pub fn insert_text(document: &Document, selection: &Selection, value: &str) -> Option<Edit> {
    if value.encode_utf16().count() > MAX_SOURCE {
        return None;
    }
    let slots = slots(document);
    let slot = resolve(&slots, selection)?;
    let syntax = |c| matches!(c, '\\' | '^' | '_' | '{' | '}');
    if value.chars().count() > 1 && value.contains(syntax) {
        parse_math_latex(value).ok()?;
        return replace(
            document,
            selection,
            Piece::Source(value.trim_matches(is_space)),
        );
    }
    let runs = input::split(value);
    if runs.is_empty() {
        return Some(Edit {
            latex: document.latex.clone(),
            selection: selection.clone(),
        });
    }
    let (low, high) = selection.bounds();
    if let [run] = &runs[..]
        && run.text
        && low == high
        && let Some(Expression::Text(node)) = low.checked_sub(1).map(|at| &slot.children[at])
        && let Some(edit) = text::append(document, node, &run.value, selection.clone())
    {
        return Some(edit);
    }
    let mut tokens = Vec::new();
    for run in &runs {
        if run.text {
            tokens.push(format!("\\text{{{}}}", input::escape_text(&run.value)));
        } else {
            tokens.extend(input::math_tokens(&run.value, slot.boundary)?);
        }
    }
    replace(document, selection, Piece::Source(&input::join(&tokens)))
}

/// 插入模板，套住选中的内容，光标进入第一个空槽位。
pub fn insert_template(
    document: &Document,
    selection: &Selection,
    template: &Template,
) -> Option<Edit> {
    let index = selection.focus.index;
    let captures = template.capture_previous && selection.anchor.is_none() && index > 0;
    if !captures {
        return replace(document, selection, Piece::Pattern(&template.pattern));
    }
    let slots = slots(document);
    let merged = resolve(&slots, selection)
        .and_then(|slot| scripts::merge(document, slot, selection, template));
    if merged.is_some() {
        return merged;
    }
    let slot = &*selection.focus.slot;
    let previous = Selection::span(slot, index - 1, index);
    let mut edit = replace(document, &previous, Piece::Pattern(&template.pattern))?;
    if template.completes {
        edit.selection = Selection::at(slot, index);
    }
    Some(edit)
}

/// 删除选中的内容，或光标前（`forward` 时是光标后）的一个成分。
///
/// 有内部结构的成分先选中，再删一次才去掉；在槽位的边缘则选中它所属的成分。
pub fn delete(document: &Document, selection: &Selection, forward: bool) -> Option<Edit> {
    if !selection.is_empty() {
        return replace(document, selection, Piece::Source(""));
    }
    let slots = slots(document);
    let slot = slots.iter().find(|slot| slot.id == selection.focus.slot)?;
    let only = |selection| {
        Some(Edit {
            latex: document.latex.clone(),
            selection,
        })
    };
    let index = match forward {
        true => Some(selection.focus.index),
        false => selection.focus.index.checked_sub(1),
    };
    let Some((index, child)) = index.and_then(|index| Some((index, slot.children.get(index)?)))
    else {
        let parent = slot.parent.as_ref()?;
        return only(Selection {
            focus: parent.clone(),
            anchor: Some(super::Caret::new(&*parent.slot, parent.index + 1)),
        });
    };
    let mut atomic = matches!(
        child,
        Expression::Symbol(_)
            | Expression::Space(_)
            | Expression::Delimiter(_)
            | Expression::Switch(_)
            | Expression::Marker(_)
    );
    if let Expression::Text(node) = child {
        let caret = Selection {
            focus: selection.focus.clone(),
            anchor: None,
        };
        if let Some(edit) = text::delete_character(document, node, forward, caret) {
            return Some(edit);
        }
        let run = |part: &TextPart| matches!(part, TextPart::Run(_));
        atomic = node.parts.iter().all(run);
    }
    let selected = Selection {
        focus: super::Caret::new(&*slot.id, index),
        anchor: Some(super::Caret::new(&*slot.id, index + 1)),
    };
    if atomic {
        replace(document, &selected, Piece::Source(""))
    } else {
        only(selected)
    }
}
