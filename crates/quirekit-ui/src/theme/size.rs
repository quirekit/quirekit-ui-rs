use gpui_kit::{Pixels, px};

/// Five densities shared by every control, from a dense toolbar to a roomy form.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum ControlSize {
    /// 24 pixels high.
    Xs,
    /// 26 pixels high.
    Sm,
    /// 28 pixels high.
    #[default]
    Md,
    /// 32 pixels high.
    Lg,
    /// 36 pixels high.
    Xl,
}

impl ControlSize {
    /// Every size, from small to large.
    pub const ALL: [Self; 5] = [Self::Xs, Self::Sm, Self::Md, Self::Lg, Self::Xl];

    fn pick(self, values: [f32; 5]) -> Pixels {
        px(values[self as usize])
    }

    /// Height of a control with a pointer.
    pub fn height(self) -> Pixels {
        self.pick([24., 26., 28., 32., 36.])
    }

    pub(crate) fn font(self) -> Pixels {
        self.pick([13., 13., 13., 14., 14.])
    }

    pub(crate) fn radius(self) -> Pixels {
        self.pick([4., 4., 4., 6., 6.])
    }

    pub(crate) fn padding(self) -> Pixels {
        self.pick([6., 6., 12., 12., 16.])
    }

    /// Space between the edge of a field and its value.
    pub(crate) fn inset(self) -> Pixels {
        self.pick([6., 8., 8., 12., 12.])
    }

    pub(crate) fn icon(self) -> Pixels {
        self.pick([16., 16., 16., 16., 20.])
    }
}
