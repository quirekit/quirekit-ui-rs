use crate::{Controls, Tone};
use gpui_kit::{
    App, FontWeight, ImageSource, ObjectFit, Role, SharedString, Window, div, img, prelude::*, px,
};

/// Whether a person is available, drawn at the corner of the portrait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    /// There.
    Online,
    /// Not at the screen.
    Away,
    /// Not to be disturbed.
    Busy,
    /// Not connected.
    Offline,
}

/// A portrait, or up to two characters of a name.
#[derive(IntoElement, Clone)]
pub struct Avatar {
    ui: Controls,
    name: SharedString,
    image: Option<ImageSource>,
    presence: Option<Presence>,
    side: f32,
    square: bool,
}

/// Overlapping portraits. People beyond the limit are counted in the last circle.
#[derive(IntoElement)]
pub struct AvatarGroup {
    ui: Controls,
    people: Vec<Avatar>,
    limit: usize,
}

impl Controls {
    /// A round picture of someone, or the first letters of `name`.
    pub fn avatar(self, name: impl Into<SharedString>) -> Avatar {
        Avatar {
            ui: self,
            name: name.into(),
            image: None,
            presence: None,
            side: 32.,
            square: false,
        }
    }

    /// Several people in one row, with a count for those beyond the most.
    pub fn avatar_group(
        self,
        people: impl IntoIterator<Item = Avatar>,
        limit: usize,
    ) -> AvatarGroup {
        AvatarGroup {
            ui: self,
            people: people.into_iter().collect(),
            limit: limit.max(1),
        }
    }
}

impl Avatar {
    setters! {
        /// The picture. The letters stay until it is loaded.
        maybe image: ImageSource;
        /// A dot that tells whether the person is there.
        some presence: Presence;
        /// Side in logical pixels, 32 by default.
        value side: f32;
        /// Use a rounded square for a team or a workspace.
        flag square;
    }
}

/// What stands for a name: the initials of its first two words, the last two
/// characters of a Chinese, Japanese or Korean name, else the first letter.
fn initials(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let short: String = match words[..] {
        [] => return "?".into(),
        [first, second, ..] => [first, second]
            .iter()
            .filter_map(|word| word.chars().next())
            .collect(),
        [name] if name.chars().any(is_cjk) => {
            let count = name.chars().count();
            name.chars().skip(count.saturating_sub(2)).collect()
        }
        // An account such as `Legal-03` is not told by the end of its number.
        [name] => name
            .chars()
            .find(|c| c.is_alphanumeric())
            .or(name.chars().next())
            .into_iter()
            .collect(),
    };
    short.to_uppercase()
}

fn is_cjk(c: char) -> bool {
    matches!(c,
        '\u{1100}'..='\u{11ff}'
        | '\u{3005}'..='\u{3007}'
        | '\u{3041}'..='\u{30ff}'
        | '\u{3130}'..='\u{318f}'
        | '\u{31f0}'..='\u{31ff}'
        | '\u{3400}'..='\u{4dbf}'
        | '\u{4e00}'..='\u{9fff}'
        | '\u{ac00}'..='\u{d7af}'
        | '\u{f900}'..='\u{faff}'
        | '\u{20000}'..='\u{3ffff}')
}

/// Type size of two characters in a circle of this side.
fn type_size(side: f32) -> f32 {
    const SIZES: [(f32, f32); 5] = [(20., 9.), (24., 10.), (32., 12.), (40., 13.), (56., 16.)];
    let (first, last) = (SIZES[0], SIZES[4]);
    if side <= first.0 {
        return side * first.1 / first.0;
    }
    SIZES
        .windows(2)
        .find(|pair| side <= pair[1].0)
        .map_or(side * last.1 / last.0, |pair| {
            let [(from, small), (to, large)] = [pair[0], pair[1]];
            small + (large - small) * (side - from) / (to - from)
        })
}

impl RenderOnce for Avatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let side = px(self.side);
        let colors = self.ui.colors;
        let radius = px(if self.square { 4. } else { 999. });
        let short = initials(&self.name);
        // One character is drawn larger to fill the circle.
        let single = if short.chars().count() == 1 { 1.4 } else { 1. };
        let face = div()
            .size(side)
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .rounded(radius)
            .bg(colors.selected)
            .text_color(colors.accent)
            .text_size(px(type_size(self.side) * single))
            .line_height(side)
            .font_weight(FontWeight::SEMIBOLD)
            .map(|s| match self.image {
                Some(image) => s.child(
                    img(image)
                        .size(side)
                        .rounded(radius)
                        .object_fit(ObjectFit::Cover),
                ),
                None => s.child(short),
            });
        let state = match self.presence {
            Some(Presence::Online) => crate::locale().display.online,
            Some(Presence::Away) => crate::locale().display.away,
            Some(Presence::Busy) => crate::locale().display.busy,
            Some(Presence::Offline) => crate::locale().display.offline,
            None => "",
        };
        div()
            .id(self.name.clone())
            .role(Role::Image)
            .aria_label(format!("{}{state}", self.name))
            .relative()
            .flex_none()
            .size(side)
            .child(face)
            .when_some(self.presence, |s, presence| {
                let dot = (side * 0.3).max(px(8.));
                let color = match presence {
                    Presence::Online => colors.tone(Tone::Success).solid,
                    Presence::Away => colors.tone(Tone::Warning).solid,
                    Presence::Busy => colors.tone(Tone::Danger).solid,
                    Presence::Offline => colors.choice.disabled_text,
                };
                s.child(
                    div()
                        .absolute()
                        .right_0()
                        .bottom_0()
                        .size(dot)
                        .rounded_full()
                        .map(|s| {
                            if self.side < 32. {
                                s.border_1()
                            } else {
                                s.border_2()
                            }
                        })
                        .border_color(colors.surface)
                        .bg(color),
                )
            })
    }
}

impl RenderOnce for AvatarGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let colors = self.ui.colors;
        let side = self.people.first().map_or(32., |person| person.side);
        let hidden = self.people.len().saturating_sub(self.limit);
        // The ring lies inside the side, so a group is as tall as one portrait.
        let small = side < 32.;
        let ring = if small { 1. } else { 2. };
        let side = side - ring * 2.;
        let place = move |at: usize| {
            div()
                .flex_none()
                .p(px(ring))
                .rounded_full()
                .bg(colors.surface)
                .when(at > 0, |s| s.ml(px(if small { -4. } else { -8. })))
        };
        let shown = self.people.len() - hidden;
        div()
            .flex()
            .items_center()
            .children(
                self.people
                    .into_iter()
                    .take(self.limit)
                    .enumerate()
                    .map(|(at, person)| place(at).child(person.side(side))),
            )
            .when(hidden > 0, |s| {
                s.child(
                    place(shown).child(
                        div()
                            .size(px(side))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(colors.rule())
                            .text_color(colors.menu_ink())
                            .text_size(px(side * 0.36))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("+{hidden}")),
                    ),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_told_by_its_initials_or_its_end() {
        let pairs = [
            ("陈思", "陈思"),
            ("欧阳小林", "小林"),
            ("Ada Lovelace", "AL"),
            ("ada king lovelace", "AK"),
            ("mia", "M"),
            ("@legal-03", "L"),
            ("さくら", "くら"),
            ("  ", "?"),
        ];
        for (name, short) in pairs {
            assert_eq!(initials(name), short);
        }
    }

    #[test]
    fn type_grows_with_the_circle() {
        assert_eq!(type_size(20.), 9.);
        assert_eq!(type_size(36.), 12.5);
        assert_eq!(type_size(56.), 16.);
    }
}
