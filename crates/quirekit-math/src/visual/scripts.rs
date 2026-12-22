//! 给已有上下标的成分补上下标，对应 `visual/scripts.ts`。

use super::{Edit, Selection, Slot, caret_at_source, slots, text_of, units};
use crate::{
    latex::{
        model::{Document, Expression},
        parse_math_latex,
    },
    templates::{Template, focus},
};

/// 成分已有的下标与上标，以及它们的槽位名；不能就地补上下标的成分是 `None`。
fn target(expression: &Expression) -> Option<[(bool, &'static str); 2]> {
    let scripts = |lower: bool, upper: bool| [(lower, "subscript"), (upper, "superscript")];
    Some(match expression {
        Expression::Scripts(node) => scripts(node.subscript.is_some(), node.superscript.is_some()),
        Expression::Function(node) if node.argument.is_none() => {
            scripts(node.subscript.is_some(), node.superscript.is_some())
        }
        Expression::Operator(node) if node.body.is_none() => [
            (node.lower.is_some(), "lower"),
            (node.upper.is_some(), "upper"),
        ],
        _ => return None,
    })
}

/// 把模板的上下标加到光标前的成分上；要整个套住那个成分时是 `None`。
pub fn merge(
    document: &Document,
    slot: &Slot,
    selection: &Selection,
    template: &Template,
) -> Option<Edit> {
    let wanted = template.scripts?;
    let index = selection.focus.index;
    let before = index.checked_sub(1)?;
    if selection.anchor.is_some() || slot.wrap {
        return None;
    }
    let previous = slot.children.get(before)?;
    let target = target(previous)?;
    let occupied = (0..2).any(|at| wanted[at].is_some() && target[at].0);
    if occupied {
        // TeX 不允许两个上标，光标改为进入已有的那个。
        let role = match wanted {
            [Some(""), None] => target[0].1,
            [None, Some("")] => target[1].1,
            _ => return None,
        };
        let id = format!("{}/{before}/{role}", slot.id);
        let slots = slots(document);
        let existing = slots.iter().find(|slot| slot.id == id)?;
        return Some(Edit {
            latex: document.latex.clone(),
            selection: Selection::at(id, existing.children.len()),
        });
    }
    let mut inserted = String::new();
    for (mark, content) in ["_", "^"].into_iter().zip(wanted) {
        if let Some(content) = content {
            inserted += &format!("{mark}{{{content}}}");
        }
    }
    let at = previous.source().end;
    let mut source = units(&document.latex);
    source.splice(at..at, inserted.encode_utf16());
    let latex = text_of(&source);
    let next = parse_math_latex(&latex).ok()?;
    let selection = if template.completes {
        Selection::at(&*slot.id, index)
    } else {
        let end = at + inserted.len();
        let caret = focus(&next, at, inserted.len(), end);
        Selection {
            focus: caret_at_source(&next, caret),
            anchor: None,
        }
    };
    Some(Edit { latex, selection })
}
