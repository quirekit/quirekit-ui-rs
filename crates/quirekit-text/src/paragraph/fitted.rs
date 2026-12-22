//! Text that occupies one advance without becoming a single editing atom.

use parley::{RangedBuilder, StyleProperty, TextWrapMode};
use unicode_segmentation::UnicodeSegmentation;

use super::{Align, Direction, ParagraphStyle, Span, TextEngine, runs::Paint, transform};

impl TextEngine {
    /// Split only the runs that have targets. Offsets in the source text
    /// are unchanged, including at explicit breaks and inline objects.
    pub(super) fn fit_groups<'a>(
        &mut self,
        spans: &[Span<'a>],
        style: &ParagraphStyle,
    ) -> Option<Vec<Span<'a>>> {
        if !spans.iter().any(|span| span.style.effects.fit.is_some()) {
            return None;
        }
        if style.upright || style.direction == Direction::Rtl {
            let mut ordinary = spans.to_vec();
            for span in &mut ordinary {
                span.style.effects.fit = None;
            }
            return Some(ordinary);
        }
        let mut parts = Vec::new();
        for span in spans {
            if span.style.effects.fit.is_none() {
                parts.push(span.clone());
                continue;
            }
            let mut start = 0;
            for (i, c) in span.text.char_indices() {
                if !matches!(c, '\n' | '\r' | transform::BOX | '\u{2060}') {
                    continue;
                }
                if i > start {
                    parts.push(Span {
                        text: &span.text[start..i],
                        ..span.clone()
                    });
                }
                start = i + c.len_utf8();
                let mut separator = Span {
                    text: &span.text[i..start],
                    ..span.clone()
                };
                separator.style.effects.fit = None;
                parts.push(separator);
            }
            if start < span.text.len() {
                parts.push(Span {
                    text: &span.text[start..],
                    ..span.clone()
                });
            }
        }
        let mut result = Vec::with_capacity(parts.len());
        let mut rest = parts.as_slice();
        while let Some(first) = rest.first() {
            let Some(group) = first.style.effects.fit else {
                result.push(first.clone());
                rest = &rest[1..];
                continue;
            };
            let count = rest
                .iter()
                .take_while(|s| s.style.effects.fit == Some(group))
                .count();
            let (members, tail) = rest.split_at(count);
            let available = style.width
                - if result.is_empty() {
                    style.first_line
                } else {
                    0.
                };
            rest = tail;
            let mut measured = members.to_vec();
            for span in &mut measured {
                span.style.effects.fit = None;
                span.style.effects.scale = None;
                span.style.effects.letter_spacing = 0.;
            }
            let text: String = members.iter().map(|s| s.text).collect();
            let mut plain = style.clone();
            plain.width = f32::INFINITY;
            plain.align = Align::Start;
            plain.cjk_spacing = Default::default();
            plain.exclusions.clear();
            let (_, effects) = transform::effects(&measured);
            let layout = self.layout(
                &text,
                &measured,
                &effects,
                &[],
                &plain,
                Default::default(),
                style.line_height,
            );
            let natural = layout.lines().map(|l| l.metrics().advance).sum::<f32>();
            if natural <= 0. || !group.width.is_finite() || group.width <= 0. {
                for mut span in members.iter().cloned() {
                    span.style.effects.fit = None;
                    result.push(span);
                }
                continue;
            }
            // A producer may have already fitted the glyphs and distributed
            // the remaining width as tracking, including a trailing blank.
            let ratio = group.width / natural;
            let saved = first.style.effects.scale.unwrap_or(1.);
            let reuse = (saved * 100.).round() == (ratio * 100. + 0.0001).floor()
                && members
                    .iter()
                    .all(|s| s.style.effects.scale.unwrap_or(1.) == saved);
            let scale = if reuse { saved } else { ratio };
            let mut advance = natural * scale;
            for mut span in members.iter().cloned() {
                let effects = &mut span.style.effects;
                effects.scale = Some(scale);
                if !reuse {
                    effects.letter_spacing = 0.;
                }
                advance += effects.letter_spacing * span.text.graphemes(true).count() as f32;
                result.push(span);
            }
            let mut last = result.pop().unwrap();
            let (index, final_text) = last.text.grapheme_indices(true).next_back().unwrap();
            if index > 0 {
                result.push(Span {
                    text: &last.text[..index],
                    ..last.clone()
                });
                last.text = final_text;
            }
            let ink = advance - last.style.effects.letter_spacing;
            let end = if ink <= available && group.width > available {
                available
            } else {
                group.width
            };
            last.style.effects.letter_spacing = (end - ink).max(0.);
            result.push(last);
        }
        Some(result)
    }
}

/// Suppress internal soft and emergency breaks across style boundaries.
pub(super) fn keep_together(builder: &mut RangedBuilder<'_, Paint>, spans: &[Span<'_>]) {
    let mut offset = 0;
    for (i, span) in spans.iter().enumerate() {
        let end = offset + span.text.len();
        if let Some(fit) = span.style.effects.fit {
            let next = spans.get(i + 1).and_then(|s| s.style.effects.fit);
            let limit = if next == Some(fit) {
                end
            } else {
                offset
                    + span
                        .text
                        .grapheme_indices(true)
                        .next_back()
                        .map_or(0, |(i, _)| i)
            };
            if offset < limit {
                builder.push(
                    StyleProperty::TextWrapMode(TextWrapMode::NoWrap),
                    offset..limit,
                );
            }
        }
        offset = end;
    }
}
