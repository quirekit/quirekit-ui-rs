use crate::{Controls, overlay::measure};
use gpui_kit::{
    AnyElement, App, ElementId, SharedString, TestSupportExt, Window, div, prelude::*, px,
};
use std::collections::HashMap;

/// Cards beside the text they are about. One that would cover the one before
/// is pushed down.
#[derive(IntoElement)]
pub struct CommentRail {
    id: ElementId,
    height: f32,
    gap: f32,
    items: Vec<(SharedString, f32, AnyElement)>,
}

impl Controls {
    /// A column of cards beside a document.
    pub fn comment_rail(self, id: impl Into<ElementId>) -> CommentRail {
        CommentRail {
            id: id.into(),
            height: 0.,
            gap: 12.,
            items: Vec::new(),
        }
    }
}

impl CommentRail {
    setters! {
        /// The height of the document beside it. Cards can need more.
        value height: f32;
        /// The least space between two cards.
        value gap: f32;
    }

    /// Add a card whose text is `top` below the start of the rail. Cards come
    /// in the order of the text.
    pub fn item(mut self, id: impl Into<SharedString>, top: f32, card: impl IntoElement) -> Self {
        self.items.push((id.into(), top, card.into_any_element()));
        self
    }
}

/// Where each card goes, from where it wants to be and its height, and where
/// the last one ends.
fn stack(cards: &[(f32, f32)], gap: f32) -> (Vec<f32>, f32) {
    let mut bottom = None::<f32>;
    let tops = cards.iter().map(|&(anchor, height)| {
        let top = anchor.max(bottom.map_or(0., |bottom| bottom + gap));
        bottom = Some(top + height.max(0.));
        top
    });
    let tops = tops.collect();
    (tops, bottom.unwrap_or_default())
}

impl RenderOnce for CommentRail {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let heights = window.use_keyed_state((self.id.clone(), "heights"), cx, |_, _| {
            HashMap::<SharedString, f32>::new()
        });
        let known = heights.read(cx);
        let cards: Vec<_> = self
            .items
            .iter()
            .map(|(id, top, _)| (*top, known.get(id).copied().unwrap_or_default()))
            .collect();
        let measured: Vec<_> = self
            .items
            .iter()
            .map(|(id, ..)| known.contains_key(id))
            .collect();
        let (tops, bottom) = stack(&cards, self.gap);
        let placed = self.items.into_iter().zip(tops).zip(measured);
        div()
            .id(self.id)
            .test_support()
            .relative()
            .w_full()
            .h(px(self.height.max(bottom)))
            .children(placed.map(|(((id, _, card), top), measured)| {
                let heights = heights.clone();
                let key = id.clone();
                div()
                    .id(id)
                    .test_support()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(top))
                    // Its place is only known with its height. It stays in the
                    // layout, where it can take the keyboard.
                    .when(!measured, |s| s.opacity(0.))
                    .child(card)
                    .child(measure(move |bounds, cx| {
                        let height = f32::from(bounds.size.height);
                        if heights.read(cx).get(&key) != Some(&height) {
                            heights.update(cx, |heights, cx| {
                                heights.insert(key.clone(), height);
                                cx.notify();
                            });
                        }
                    }))
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::stack;

    #[test]
    fn a_card_stands_at_its_text_or_below_the_one_before() {
        let (tops, bottom) = stack(&[(0., 100.), (40., 50.), (400., 80.)], 12.);
        assert_eq!(tops, [0., 112., 400.]);
        assert_eq!(bottom, 480.);
        assert_eq!(stack(&[], 12.), (vec![], 0.));
        assert_eq!(stack(&[(-8., 10.)], 12.).0, [0.]);
    }
}
