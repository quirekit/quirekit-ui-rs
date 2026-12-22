//! A full-width comma or stop can lend the blank half of its cell to the
//! rest of the line. Only the advance changes, never the painted glyph.

use parley::Layout;

use super::runs::Paint;

/// Fit plain horizontal text using measured bearings. Character indices
/// address layout advances, while byte offsets locate the receiving lines.
pub(super) fn fit(layout: &mut Layout<Paint>, text: &str, width: f32) {
    if layout.len() < 2
        || layout.is_rtl()
        || !width.is_finite()
        || text.contains('\t')
        || !text.contains(['，', '。', '、'])
    {
        return;
    }
    let mut chars = text.char_indices().enumerate().peekable();
    let mut bearings = Vec::new();
    for line in layout.lines() {
        for run in line.runs() {
            if run.is_rtl() {
                return;
            }
            for cluster in run.clusters() {
                let range = cluster.text_range();
                while chars.next_if(|(_, (at, _))| *at < range.start).is_some() {}
                if !matches!(&text[range.clone()], "，" | "。" | "、") {
                    continue;
                }
                let Some(&(index, (at, _))) = chars.peek() else {
                    return;
                };
                let advance: f32 = cluster.glyphs().map(|g| g.advance).sum();
                if at == range.start
                    && advance > 0.
                    && (advance - run.font_size()).abs() <= 1. / 64.
                {
                    bearings.push((index, at, advance * 0.5));
                }
            }
        }
    }
    let Some(&(last, _, _)) = bearings.last() else {
        return;
    };
    // An initial pass at full capacity selects legal line breaks, including
    // any punctuation that must stay with its preceding character.
    let mut scales = vec![1.; last + 1];
    for &(index, _, _) in &bearings {
        scales[index] = 0.5;
    }
    layout.set_char_scales(scales.clone());
    layout.break_all_lines(Some(width));

    // Restore unused bearings. Line advances exclude justification, so this
    // also leaves short final lines and explicit newlines at natural width.
    let mut remaining = bearings.as_slice();
    for line in layout.lines() {
        let range = line.text_range();
        let count = remaining.partition_point(|&(_, at, _)| at < range.end);
        let (here, rest) = remaining.split_at(count);
        remaining = rest;
        if here.is_empty() {
            continue;
        }
        let capacity: f32 = here.iter().map(|item| item.2).sum();
        let metrics = line.metrics();
        let used = metrics.advance - metrics.hanging_advance + metrics.indent;
        let excess = used + capacity - width;
        // Round inside the available width when adding the advances back.
        let scale = if excess <= 0. {
            1.
        } else {
            1. - 0.5 * ((excess + 0.001) / capacity).min(1.)
        };
        for &(index, _, _) in here {
            scales[index] = scale;
        }
    }
    layout.set_char_scales(scales);
    layout.break_all_lines(Some(width));
}
