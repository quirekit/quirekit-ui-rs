//! Formulas, set by `quirekit-math` and painted as one drawing.

use std::{fmt::Write as _, rc::Rc};

use gpui_kit::{App, Bounds, Hsla, Pixels, TransformationMatrix, Window, point, px, size};
use quirekit_math::{Formula, Rect, Segment, Shape, latex_to_mathml, layout, parse_math_latex};

use super::text::{DILATION, TextSystem};

/// Formulas kept set before they are dropped together.
const KEPT: usize = 2048;
/// How far glyphs may reach past the formula's box, in ems.
const MARGIN: f64 = 0.5;
/// The size of formulas against the text around them.
pub(super) const INLINE: f32 = 1.21;
/// The families of text the math font lacks.
const FALLBACK: &str = "Times New Roman, Songti SC, SimSun, Noto Serif CJK SC, serif";

/// A formula at one size.
pub(super) struct Figure {
    pub width: f32,
    pub height: f32,
    /// How much of its height is below the baseline.
    pub depth: f32,
    key: String,
    svg: String,
    margin: f32,
    area: (f32, f32),
}

/// FNV-1a.
pub(super) fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

impl TextSystem {
    /// The formula `latex` with ems of `em` pixels and its identifier, or
    /// `None` when it cannot be set.
    pub fn figure(&mut self, latex: &str, display: bool, em: f32) -> Option<(u64, Rc<Figure>)> {
        let id = hash(format!("{display} {em} {latex}").as_bytes());
        if self.figures.len() > KEPT {
            self.figures.clear();
        }
        let figure = self.figures.entry(id).or_insert_with(|| {
            let parsed = parse_math_latex(latex).ok()?;
            let formula = layout(&latex_to_mathml(&parsed, display)).ok()?;
            Some(Rc::new(Figure::new(&formula, em, id)))
        });
        Some((id, figure.clone()?))
    }
}

impl Figure {
    fn new(formula: &Formula, em: f32, id: u64) -> Figure {
        let em = f64::from(em);
        let (width, height) = (formula.width * em, formula.height * em);
        // Whole pixels, so that rasterizing does not stretch it.
        let margin = (MARGIN * em).ceil();
        let area = ((width + 2. * margin).ceil(), (height + 2. * margin).ceil());
        Figure {
            width: width as f32,
            height: height as f32,
            depth: ((formula.height - formula.baseline) * em) as f32,
            key: format!("prose-formula:{id:016x}"),
            svg: svg(formula, em, [-margin, -margin, area.0, area.1]),
            margin: margin as f32,
            area: (area.0 as f32, area.1 as f32),
        }
    }

    /// The height and depth a line makes room for. A formula no taller than
    /// the line's own text leaves the line as it is.
    pub fn room(&self, em: f32) -> (f32, f32) {
        let text = em / INLINE;
        match self.height - self.depth <= text * 1.14 && self.depth <= text * 0.42 {
            true => (0., 0.),
            false => (self.height, self.depth),
        }
    }

    /// Paints it with its box at `bounds`.
    pub fn paint(&self, bounds: Bounds<Pixels>, ink: Hsla, window: &mut Window, cx: &App) {
        let margin = px(self.margin);
        let area = Bounds::new(
            bounds.origin - point(margin, margin),
            size(px(self.area.0), px(self.area.1)),
        );
        let _ = window.paint_svg(
            area,
            self.key.clone().into(),
            Some(self.svg.as_bytes()),
            TransformationMatrix::unit(),
            ink,
            cx,
        );
    }
}

/// `formula` as an SVG file showing `area`, in pixels from the top left of
/// the formula's box.
fn svg(formula: &Formula, em: f64, [x, y, width, height]: [f64; 4]) -> String {
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" \
         viewBox=\"{x} {y} {width} {height}\">\
         <g transform=\"translate(0 {}) scale({em} {})\">",
        formula.baseline * em,
        -em,
    );
    let mut clips = 0;
    let rect = |out: &mut String, rect: &Rect| {
        let _ = write!(
            out,
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/>",
            rect.x, rect.y, rect.width, rect.height
        );
    };
    for shape in &formula.shapes {
        match shape {
            Shape::Glyph {
                glyph,
                at,
                scale,
                clip,
            } => {
                if let Some(clip) = clip {
                    let _ = write!(out, "<clipPath id=\"c{clips}\">");
                    rect(&mut out, clip);
                    let _ = write!(out, "</clipPath><g clip-path=\"url(#c{clips})\">");
                    clips += 1;
                }
                let _ = write!(
                    out,
                    "<path stroke=\"#000\" stroke-width=\"{}\" \
                     transform=\"translate({} {}) scale({} {})\" d=\"",
                    f64::from(DILATION) * 1000. / (em * scale[0].abs().max(1e-3)),
                    at[0],
                    at[1],
                    scale[0] / 1000.,
                    scale[1] / 1000.
                );
                for segment in glyph.outline() {
                    let _ = match segment {
                        Segment::Move([x, y]) => write!(out, "M{x} {y}"),
                        Segment::Line([x, y]) => write!(out, "L{x} {y}"),
                        Segment::Quad([a, b], [x, y]) => write!(out, "Q{a} {b} {x} {y}"),
                        Segment::Cubic([a, b], [c, d], [x, y]) => {
                            write!(out, "C{a} {b} {c} {d} {x} {y}")
                        }
                        Segment::Close => write!(out, "Z"),
                    };
                }
                out.push_str("\"/>");
                if clip.is_some() {
                    out.push_str("</g>");
                }
            }
            Shape::Rect(own) => rect(&mut out, own),
            Shape::Line {
                from,
                to,
                thickness,
            } => {
                let _ = write!(
                    out,
                    "<path d=\"M{} {}L{} {}\" stroke=\"#000\" stroke-width=\"{thickness}\"/>",
                    from[0], from[1], to[0], to[1]
                );
            }
            Shape::Text {
                text,
                at,
                size,
                width,
                bold,
                italic,
            } => {
                let text = text
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;");
                // Text is set in pixels: tiny font sizes lose precision.
                let _ = write!(
                    out,
                    "<text transform=\"translate({} {}) scale({} {})\" font-size=\"{}\" \
                     font-family=\"{FALLBACK}\" font-weight=\"{}\" font-style=\"{}\" \
                     textLength=\"{}\">{text}</text>",
                    at[0],
                    at[1],
                    1. / em,
                    -1. / em,
                    size * em,
                    if *bold { "bold" } else { "normal" },
                    if *italic { "italic" } else { "normal" },
                    width * em,
                );
            }
        }
    }
    out.push_str("</g></svg>");
    out
}
