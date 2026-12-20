//! Native form controls. A host selects density once per surface and owns all values.
mod check;
mod choice;
mod field;
mod fieldset;
mod indicator;
mod inset;
mod state;
mod switch;
pub use check::Checkbox;
pub use field::Field;
pub use fieldset::Fieldset;
pub(crate) use indicator::CheckMark;
pub use state::{Form, FormFailure, FormField, FormState, ValidateOn};
pub use switch::Switch;
mod text;

use crate::{Button, ButtonLook, Colors, ControlSize, IconName, Tone};
pub use choice::{Choice, ChoiceGroup, SegmentShape};
use gpui_kit::{
    ElementId, Pixels, Role, SharedString,
    component::{Icon, Sizable, button::Button as NativeButton},
    div,
    prelude::*,
    px,
};
pub use text::{Feedback, InputLook, TextInput};

/// Shared presentation for a group of related controls.
#[derive(Clone, Copy)]
pub struct Controls {
    pub(crate) colors: Colors,
    pub(crate) touch: bool,
    pub(crate) size: ControlSize,
}

/// A button's visual priority within a form.
#[derive(Clone, Copy)]
pub enum ButtonKind {
    /// The main action. Use one in a place.
    Primary,
    /// Any other action.
    Neutral,
    /// An action without a face of its own.
    Ghost,
    /// An action that deletes or cannot be undone.
    Danger,
}

impl Controls {
    /// Compact desktop surfaces use a 28 pixel row.
    pub fn desktop(colors: Colors) -> Self {
        Self {
            colors,
            touch: false,
            size: ControlSize::Md,
        }
    }

    /// Touch rows reserve a 44 pixel target while keeping the marks compact.
    pub fn touch(colors: Colors) -> Self {
        Self {
            colors,
            touch: true,
            size: ControlSize::Md,
        }
    }

    /// Build the following controls at another density. Touch rows never drop below 44 pixels.
    pub fn sized(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// The palette that every control from this value uses.
    pub fn colors(self) -> Colors {
        self.colors
    }

    /// Height of one row, for content placed beside a control.
    pub fn height(self) -> Pixels {
        if self.touch {
            px(44.)
        } else {
            self.size.height()
        }
    }

    pub(crate) fn font_size(self) -> Pixels {
        if self.touch {
            px(14.)
        } else {
            self.size.font()
        }
    }

    pub(crate) fn radius(self) -> Pixels {
        if self.touch {
            px(6.)
        } else {
            self.size.radius()
        }
    }

    pub(crate) fn padding(self) -> Pixels {
        if self.touch {
            px(16.)
        } else {
            self.size.padding()
        }
    }

    /// Space between the edge of a field and its value.
    pub(crate) fn inset(self) -> Pixels {
        if self.touch {
            px(12.)
        } else {
            self.size.inset()
        }
    }

    /// Keep GPUI Kit's icon slots, keyboard activation, loading and disabled behavior.
    pub fn button(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        kind: ButtonKind,
    ) -> Button {
        let label = label.into();
        let button = NativeButton::new(id)
            .accessibility_label(label.clone())
            .tab_stop(true)
            .rounded(self.radius())
            .h(self.height())
            .px(self.padding())
            .text_size(self.font_size());
        let (tone, look) = kind.face();
        Button::faced(button, self.colors, tone, look, self.font_size()).label(label)
    }

    /// A square button with a tone. Add `.rounded_full()` for a circle.
    pub fn icon_button(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        icon: IconName,
        kind: ButtonKind,
    ) -> Button {
        let label = label.into();
        let button = NativeButton::new(id)
            .accessibility_label(label.clone())
            .tab_stop(true)
            .rounded(self.radius())
            .size(self.height())
            .px_0()
            .child(Icon::new(icon).with_size(self.size.icon()));
        let (tone, look) = kind.face();
        Button::faced(button, self.colors, tone, look, self.font_size()).tooltip(label)
    }

    /// Related actions side by side, without a gap between their faces.
    pub fn button_group(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        buttons: impl IntoIterator<Item = Button>,
    ) -> impl IntoElement + Styled + ParentElement {
        let buttons: Vec<_> = buttons.into_iter().collect();
        let last = buttons.len().saturating_sub(1);
        div()
            .id(id)
            .role(Role::Group)
            .aria_label(label.into())
            .flex()
            .flex_none()
            .children(
                buttons
                    .into_iter()
                    .enumerate()
                    .map(move |(at, button)| button.joined(at == 0, at == last)),
            )
    }
}

impl ButtonKind {
    pub(crate) fn face(self) -> (Tone, ButtonLook) {
        match self {
            Self::Primary => (Tone::Primary, ButtonLook::Solid),
            Self::Neutral => (Tone::Neutral, ButtonLook::Soft),
            Self::Ghost => (Tone::Neutral, ButtonLook::Ghost),
            Self::Danger => (Tone::Danger, ButtonLook::Solid),
        }
    }
}
