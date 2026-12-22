//! 公式排版，移植自网页版所用的 MathJax 4 的 `output/common` 与 `output/svg`，
//! 结果与网页版逐字形一致。
//!
//! 分三步：`tree` 决定每个部分的属性与间距类；`build` 自外向内建立排版状态，内容齐了
//! 就决定可伸长字符的大小；`draw` 按算出的尺寸写出字形与线条。

mod bbox;
mod build;
mod draw;
mod font;
mod scripts;
mod stretch;
mod table;
mod tree;

pub use font::{GlyphId, Segment};

use crate::{geometry::SlotArea, mathml::Element};

/// 排好的公式。长度以 em 计；图形的坐标以基线左端为原点，向右、向上为正。
#[derive(Debug, Clone, PartialEq)]
pub struct Formula {
    pub width: f64,
    pub height: f64,
    /// 上边缘到基线的距离。
    pub baseline: f64,
    pub shapes: Vec<Shape>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    /// 数学字体的字形，轮廓以千分之一 em 计，先缩放再平移。
    Glyph {
        glyph: GlyphId,
        at: [f64; 2],
        scale: [f64; 2],
        /// 拼接长括号的部件只露出这个矩形里的部分。
        clip: Option<Rect>,
    },
    Rect(Rect),
    Line {
        from: [f64; 2],
        to: [f64; 2],
        thickness: f64,
    },
    /// 数学字体没有的文字，例如汉字，由系统字体显示。
    Text {
        text: String,
        at: [f64; 2],
        size: f64,
        /// 排版时留出的宽度。
        width: f64,
        bold: bool,
        italic: bool,
    },
}

/// 矩形，`x`、`y` 是左下角。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// 公式用到数学字体没有的符号，或写法无法显示。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unsupported;

/// 排版一个公式。
pub fn layout(math: &Element) -> Result<Formula, Unsupported> {
    Ok(build::Layout::new(math).finish()?.0)
}

/// 排版一个带位置记号的公式，同时给出各个槽位的位置。
pub(crate) fn layout_slots(math: &Element) -> Result<(Formula, Vec<SlotArea>), Unsupported> {
    build::Layout::new(math).finish()
}
