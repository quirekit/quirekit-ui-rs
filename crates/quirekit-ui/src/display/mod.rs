//! Information without a value of its own. Every piece follows the density of `Controls`.
mod avatar;
mod card;
mod collapsible;
mod descriptions;
mod empty;
mod label;
mod notice;
mod path;
mod progress;
mod shimmer;
mod statistic;
mod steps;

pub use avatar::{Avatar, AvatarGroup, Presence};
pub use card::{Card, CardLook};
pub use collapsible::Collapsible;
pub use descriptions::Descriptions;
pub use empty::Empty;
pub use label::{Badge, Tag};
pub use notice::Alert;
pub use path::Breadcrumb;
pub use progress::{Progress, Skeleton};
pub use shimmer::Shimmer;
pub use statistic::Statistic;
pub use steps::{Step, Steps, TimelineItem};

use crate::Controls;
use gpui_kit::{AnyElement, Div, Role, SharedString, TestSupportExt, div, prelude::*, px};

use crate::handler::Run;

impl Controls {
    /// Supporting text below a label or a value.
    pub fn note(self, text: impl Into<SharedString>) -> Div {
        self.note_around(text.into())
    }

    /// Something other than text in the style of a note.
    pub(crate) fn note_around(self, content: impl IntoElement) -> Div {
        div()
            .text_size(px(12.))
            .line_height(px(20.))
            .text_color(self.colors.aside())
            .child(content)
    }

    /// What went wrong, below the control it is about.
    #[doc(hidden)]
    pub fn alert_note(self, text: impl Into<SharedString>) -> AnyElement {
        let text = text.into();
        self.note(text.clone())
            .id(text.clone())
            .test_support()
            .role(Role::Alert)
            .aria_label(text)
            .text_color(self.colors.error)
            .into_any_element()
    }
}
