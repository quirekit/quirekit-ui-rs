//! 排版用的尺寸框，对应 MathJax 的 `util/BBox`。

/// 空框的高与深，任何内容都会盖过它。
const EMPTY: f64 = -1e6;

/// 一个部分的尺寸，以它自己的字号为单位。
#[derive(Debug, Clone, Copy)]
pub(super) struct Bbox {
    pub h: f64,
    pub d: f64,
    pub w: f64,
    /// 左右的间距。
    pub l: f64,
    pub r: f64,
    /// 相对整个公式与相对外层的字号。
    pub scale: f64,
    pub rscale: f64,
    /// 斜体修正、重音符的对准位置与横向修正。
    pub ic: f64,
    pub sk: f64,
    pub dx: f64,
}

impl Bbox {
    pub fn zero() -> Self {
        Self {
            h: 0.0,
            d: 0.0,
            w: 0.0,
            l: 0.0,
            r: 0.0,
            scale: 1.0,
            rscale: 1.0,
            ic: 0.0,
            sk: 0.0,
            dx: 0.0,
        }
    }

    pub fn empty() -> Self {
        Self {
            h: EMPTY,
            d: EMPTY,
            ..Self::zero()
        }
    }

    /// 只取宽、高、深。
    pub fn bare(self) -> Self {
        Self {
            h: self.h,
            d: self.d,
            w: self.w,
            ..Self::zero()
        }
    }

    pub fn clear(&mut self) {
        (self.h, self.d, self.w) = (EMPTY, EMPTY, 0.0);
    }

    pub fn clean(&mut self) {
        for value in [&mut self.h, &mut self.d] {
            if *value == EMPTY {
                *value = 0.0;
            }
        }
    }

    /// 连同间距、换算到外层字号的宽度。
    pub fn full_width(&self) -> f64 {
        self.rscale * (self.l + self.w + self.r)
    }

    pub fn combine(&mut self, other: &Self, x: f64, y: f64) {
        self.w = self.w.max(x + other.full_width());
        self.h = self.h.max(y + other.rscale * other.h);
        self.d = self.d.max(other.rscale * other.d - y);
    }

    pub fn append(&mut self, other: &Self) {
        self.w += other.full_width();
        self.h = self.h.max(other.rscale * other.h);
        self.d = self.d.max(other.rscale * other.d);
    }
}
