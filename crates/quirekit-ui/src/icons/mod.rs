//! QuireKit's own icons, logo and progress marks, embedded in the binary.
mod accent;
mod file;
mod generated;
mod logo;
mod math;
mod spinner;

pub use accent::AccentIcon;
pub use file::{FileIcon, FileKind};
pub use generated::IconName;
pub use logo::Logo;
pub use math::MathIcon;
pub use spinner::{Spinner, SpinnerSize};

use crate::locale::{Named, NamedKind, locale};
use gpui_kit::{AssetSource, Result, SharedString, assets::IconNamed};
use std::borrow::Cow;

const BUTTON_SPINNER: &str = "quirekit/progress/button.svg";

const MARKS: &[(&str, &[u8])] = &[
    (
        "quirekit/brand/mark.svg",
        include_bytes!("../../assets/brand/mark.svg"),
    ),
    (
        "quirekit/files/fold.svg",
        include_bytes!("../../assets/files/fold.svg"),
    ),
    (
        "quirekit/files/sheet.svg",
        include_bytes!("../../assets/files/sheet.svg"),
    ),
    (
        "quirekit/progress/arc.svg",
        include_bytes!("../../assets/progress/arc.svg"),
    ),
    (
        BUTTON_SPINNER,
        include_bytes!("../../assets/progress/button.svg"),
    ),
    (
        "quirekit/progress/track.svg",
        include_bytes!("../../assets/progress/track.svg"),
    ),
];

/// Added to the path of an outline icon to draw its filled form.
const SOLID: &str = "#solid";

/// The same shape with its inside filled, for a score or a pinned state.
pub(crate) fn solid(icon: IconName) -> gpui_kit::component::Icon {
    gpui_kit::component::Icon::empty().path(format!("{}{SOLID}", icon.path()))
}

#[cfg(not(target_family = "wasm"))]
use gpui_kit::assets::Assets as KitAssets;

// In a browser GPUI Kit would fetch its icons one by one, and draw them late.
#[cfg(target_family = "wasm")]
gpui_kit::assets::icon_assets!(
    KitAssets,
    [
        ArrowDown,
        ArrowLeft,
        ArrowRight,
        ArrowUp,
        Calendar,
        Check,
        ChevronDown,
        ChevronLeft,
        ChevronRight,
        ChevronUp,
        ChevronsUpDown,
        CircleCheck,
        CircleX,
        Close,
        Copy,
        Ellipsis,
        Eye,
        EyeOff,
        Info,
        Loader,
        LoaderCircle,
        Minus,
        Plus,
        Search,
        SortAscending,
        SortDescending,
        TriangleAlert
    ]
);

/// Serves QuireKit artwork, then the few icons GPUI Kit draws inside its own controls.
#[derive(Clone, Copy, Debug, Default)]
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if !path.starts_with("quirekit/") {
            return KitAssets.load(path);
        }
        if let Some(outline) = path.strip_suffix(SOLID) {
            let image = self.load(outline)?;
            return Ok(image.map(|bytes| {
                let text = String::from_utf8_lossy(&bytes);
                Cow::Owned(
                    text.replacen("fill=\"none\"", "fill=\"currentColor\"", 1)
                        .into_bytes(),
                )
            }));
        }
        let find = |files: &[(&str, &'static [u8])]| {
            files
                .iter()
                .find(|(name, _)| *name == path)
                .map(|(_, bytes)| Cow::Borrowed(*bytes))
        };
        Ok(find(MARKS)
            .or_else(|| find(math::FILES))
            .or_else(|| find(generated::FILES)))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut names = KitAssets.list(path)?;
        names.extend(
            MARKS
                .iter()
                .chain(math::FILES)
                .chain(generated::FILES)
                .filter(|(name, _)| name.starts_with(path))
                .map(|(name, _)| SharedString::from(*name)),
        );
        Ok(names)
    }
}

/// Icons that belong together, in catalog order.
#[derive(Clone, Copy)]
pub struct IconGroup {
    /// The name in the current language.
    pub label: &'static str,
    /// The icons in it, in order.
    pub icons: &'static [IconName],
}

impl IconName {
    /// Every icon, group by group.
    pub const ALL: &'static [IconName] = generated::ALL;

    /// Groups of the QuireKit icon catalog.
    pub fn groups() -> impl ExactSizeIterator<Item = IconGroup> {
        generated::GROUPS
            .iter()
            .map(|&(key, chinese, english, start, end)| IconGroup {
                label: (locale().name)(&Named {
                    kind: NamedKind::IconGroup,
                    key,
                    chinese,
                    english,
                }),
                icons: &generated::ALL[start..end],
            })
    }

    /// Name used by the web packages, such as `lineSpacing`.
    pub fn web_name(self) -> &'static str {
        generated::ENTRIES[self as usize].0
    }

    /// Its names in the QuireKit catalog.
    pub fn named(self) -> Named {
        let (key, chinese, english, ..) = generated::ENTRIES[self as usize];
        Named {
            kind: NamedKind::Icon,
            key,
            chinese,
            english,
        }
    }

    /// Label in the language in use.
    pub fn label(self) -> &'static str {
        (locale().name)(&self.named())
    }

    /// Whether a search finds it, by its names in any language and by related
    /// words. The case is ignored.
    pub fn matches(self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        let Named {
            key,
            chinese,
            english,
            ..
        } = self.named();
        let more = generated::ENTRIES[self as usize].3;
        [key, chinese, english, more, self.label()]
            .iter()
            .any(|text| text.to_lowercase().contains(&query))
    }

    /// Whether the icon has a layer that can show the current color.
    pub(crate) fn has_accent(self) -> bool {
        generated::LAYERED.contains(&self)
    }

    fn asset(self) -> &'static str {
        generated::ENTRIES[self as usize].4
    }

    /// `layer` is `glyph` or `accent`, stored beside the complete icon.
    fn layer(self, layer: &str) -> SharedString {
        format!("{}.{layer}.svg", self.asset().trim_end_matches(".svg")).into()
    }
}

impl IconNamed for IconName {
    fn path(self) -> SharedString {
        SharedString::new_static(self.asset())
    }
}

/// The two arcs QuireKit shows in place of a button icon. The native button would render the page
/// on every frame to turn its own spinner, so an invisible ring holds arcs the window turns.
pub(crate) fn button_spinner(
    color: gpui_kit::Hsla,
) -> gpui_kit::component::progress::ProgressCircle {
    use gpui_kit::{TimedTransformation, Transformation, prelude::*, svg};
    gpui_kit::component::progress::ProgressCircle::new("loading")
        .color(gpui_kit::transparent_black())
        .child(
            svg()
                .path(BUTTON_SPINNER)
                .absolute()
                .inset_0()
                .size_full()
                .text_color(color)
                .with_timed_transformation(TimedTransformation::rotation(
                    std::time::Duration::from_millis(800),
                    Transformation::default(),
                )),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_and_layer_is_embedded() {
        for icon in IconName::ALL {
            assert!(Assets.load(icon.asset()).unwrap().is_some(), "{icon:?}");
            if icon.has_accent() {
                for layer in ["glyph", "accent"] {
                    assert!(
                        Assets.load(&icon.layer(layer)).unwrap().is_some(),
                        "{icon:?} {layer}"
                    );
                }
            }
        }
    }

    #[test]
    fn groups_cover_the_enum_in_order() {
        let grouped: Vec<_> = IconName::groups().flat_map(|group| group.icons).collect();
        assert!(grouped.into_iter().eq(IconName::ALL));
        assert!(
            IconName::ALL
                .iter()
                .enumerate()
                .all(|(index, icon)| *icon as usize == index)
        );
    }

    #[test]
    fn kit_controls_still_find_their_own_icons() {
        assert!(Assets.load("icons/chevron-down.svg").unwrap().is_some());
    }
}
