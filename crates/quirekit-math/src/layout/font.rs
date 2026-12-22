//! 数学字体与运算符表，数据从网页版所用的字体包转换而来，
//! 来源与许可证见 `NOTICE.md`。首次排公式时解压，之后全程共用。

use std::{collections::HashMap, sync::OnceLock};

use serde::Deserialize;

/// 轮廓的一段，坐标以千分之一 em 计，向上为正。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Segment {
    Move([f32; 2]),
    Line([f32; 2]),
    Quad([f32; 2], [f32; 2]),
    Cubic([f32; 2], [f32; 2], [f32; 2]),
    Close,
}

/// 字体里的一个轮廓，可以作为缓存的键。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GlyphId(u32);

impl GlyphId {
    pub fn outline(self) -> Vec<Segment> {
        Reader {
            bytes: &Font::get().bytes,
            at: self.0 as usize,
        }
        .outline()
    }
}

pub(super) struct Font {
    bytes: Vec<u8>,
    pub params: Params,
    variants: Vec<Variant>,
    size_variants: Vec<usize>,
    stretch_variants: Vec<usize>,
    delimiters: HashMap<u32, Delimiter>,
    accents: HashMap<u32, String>,
    operators: [HashMap<String, Definition>; 3],
    ranges: Vec<(u32, u32, i8)>,
    spacing: Vec<(f64, f64)>,
}

#[derive(Deserialize)]
pub(super) struct Params {
    pub x_height: f64,
    pub num1: f64,
    pub num2: f64,
    pub num3: f64,
    pub denom1: f64,
    pub denom2: f64,
    pub sup1: f64,
    pub sup2: f64,
    pub sup3: f64,
    pub sub1: f64,
    pub sub2: f64,
    pub sup_drop: f64,
    pub sub_drop: f64,
    pub axis_height: f64,
    pub rule_thickness: f64,
    pub big_op_spacing1: f64,
    pub big_op_spacing2: f64,
    pub big_op_spacing3: f64,
    pub big_op_spacing4: f64,
    pub big_op_spacing5: f64,
    pub surd_height: f64,
    pub scriptspace: f64,
    pub nulldelimiterspace: f64,
    pub delimiterfactor: f64,
    pub delimitershortfall: f64,
    pub separation_factor: f64,
    pub extra_ic: f64,
    pub extender_factor: f64,
}

struct Variant {
    name: String,
    parent: Option<usize>,
    chars: Vec<u32>,
    glyphs: Vec<Glyph>,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Glyph {
    pub height: f64,
    pub depth: f64,
    pub width: f64,
    /// 斜体修正。
    pub italic: f64,
    /// 重音符对准的位置偏移。
    pub skew: f64,
    /// 后面不再接同字体文字时使用的斜体修正。
    pub outer: f64,
    /// 作为重音符时的横向修正。
    pub shift: f64,
    pub shape: Shape,
}

#[derive(Debug, Clone, Default)]
pub(super) enum Shape {
    #[default]
    Blank,
    /// 换成另一个字符。
    Remap(u32),
    /// 由几个字符拼成。
    Characters(Vec<u32>),
    Outline(GlyphId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub(super) enum Direction {
    #[serde(rename = "v")]
    Vertical,
    #[serde(rename = "h")]
    Horizontal,
}

/// 可伸长字符：先从几个现成的大小里选，都不够时用部件拼接。
#[derive(Debug, Clone, Deserialize)]
pub(super) struct Delimiter {
    pub dir: Direction,
    pub c: Option<u32>,
    #[serde(default)]
    pub sizes: Vec<f64>,
    #[serde(default)]
    variants: Option<Vec<usize>>,
    #[serde(default)]
    pub schar: Vec<u32>,
    /// 起始、重复、结尾与中间的部件，0 表示没有。
    #[serde(default)]
    pub stretch: Vec<u32>,
    #[serde(default)]
    stretchv: Vec<usize>,
    #[serde(rename = "HDW", default)]
    pub extent: [f64; 3],
    pub hd: Option<[f64; 2]>,
    /// 重复部件与其余部件的高度，按重复部件的整数倍伸长。
    #[serde(rename = "fullExt")]
    pub full: Option<[f64; 2]>,
}

/// 运算符的默认属性：左右间距（1/18 em）、TeX 类别与开关。
#[derive(Debug, Clone, Default, Deserialize)]
pub(super) struct Definition(pub f64, pub f64, pub i8, pub Option<OperatorFlags>);

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(default)]
pub(super) struct OperatorFlags {
    pub stretchy: bool,
    pub symmetric: bool,
    pub fence: bool,
    pub largeop: bool,
    pub movablelimits: bool,
    pub accent: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Form {
    Prefix,
    Infix,
    Postfix,
}

#[derive(Deserialize)]
struct Operators {
    prefix: HashMap<String, Definition>,
    infix: HashMap<String, Definition>,
    postfix: HashMap<String, Definition>,
}

#[derive(Deserialize)]
struct Header {
    params: Params,
    variants: Vec<VariantHeader>,
    size_variants: Vec<usize>,
    stretch_variants: Vec<usize>,
    delimiters: HashMap<u32, Delimiter>,
    accents: HashMap<u32, String>,
    operators: Operators,
    ranges: Vec<(u32, u32, i8)>,
    spacing: Vec<(f64, f64)>,
}

#[derive(Deserialize)]
struct VariantHeader {
    name: String,
    parent: Option<usize>,
    count: usize,
}

impl Font {
    pub fn get() -> &'static Self {
        static FONT: OnceLock<Font> = OnceLock::new();
        FONT.get_or_init(|| {
            let bytes =
                miniz_oxide::inflate::decompress_to_vec(include_bytes!("../../data/newcm.bin"))
                    .expect("内置的数学字体数据完整");
            Self::read(bytes)
        })
    }

    fn read(bytes: Vec<u8>) -> Self {
        let length = u32::from_le_bytes(bytes[..4].try_into().expect("四个字节")) as usize;
        let header: Header =
            serde_json::from_slice(&bytes[4..4 + length]).expect("内置的数学字体数据完整");
        let mut reader = Reader {
            bytes: &bytes,
            at: 4 + length,
        };
        let variants = header
            .variants
            .into_iter()
            .map(|variant| {
                let mut last = 0;
                let (chars, glyphs) = (0..variant.count)
                    .map(|_| {
                        last += reader.varint();
                        (last, reader.glyph())
                    })
                    .unzip();
                Variant {
                    name: variant.name,
                    parent: variant.parent,
                    chars,
                    glyphs,
                }
            })
            .collect();
        let Operators {
            prefix,
            infix,
            postfix,
        } = header.operators;
        Self {
            params: header.params,
            variants,
            size_variants: header.size_variants,
            stretch_variants: header.stretch_variants,
            delimiters: header.delimiters,
            accents: header.accents,
            operators: [prefix, infix, postfix],
            ranges: header.ranges,
            spacing: header.spacing,
            bytes,
        }
    }

    pub fn variant(&self, name: &str) -> Option<usize> {
        self.variants
            .iter()
            .position(|variant| variant.name == name)
    }

    /// 字体没有的字符返回 `None`。
    pub fn glyph(&self, variant: usize, c: u32) -> Option<&Glyph> {
        let mut variant = Some(variant);
        while let Some(index) = variant {
            let found = &self.variants[index];
            if let Ok(at) = found.chars.binary_search(&c) {
                return Some(&found.glyphs[at]);
            }
            variant = found.parent;
        }
        None
    }

    /// 变体字体里，字母换成数学字母区的字符。
    pub fn remapped(&self, variant: usize, c: u32) -> u32 {
        match self.glyph(variant, c).map(|glyph| &glyph.shape) {
            Some(Shape::Remap(to)) => *to,
            _ => c,
        }
    }

    /// 没有单独字形可用的字体，替代文字是否加粗、倾斜。
    pub fn fallback_style(&self, variant: usize) -> (bool, bool) {
        let name = &self.variants[variant].name;
        (name.contains("bold"), name.contains("italic"))
    }

    pub fn delimiter(&self, c: u32) -> Option<&Delimiter> {
        self.delimiters.get(&c)
    }

    pub fn size_variant(&self, c: u32, size: usize) -> usize {
        let size = self
            .delimiter(c)
            .and_then(|delimiter| delimiter.variants.as_ref()?.get(size).copied())
            .unwrap_or(size);
        self.size_variants[size]
    }

    pub fn stretch_variant(&self, c: u32, part: usize) -> usize {
        let index = self
            .delimiter(c)
            .and_then(|delimiter| delimiter.stretchv.get(part).copied())
            .unwrap_or(0);
        self.stretch_variants[index]
    }

    pub fn accent(&self, c: u32) -> Option<&str> {
        self.accents.get(&c).map(String::as_str)
    }

    /// 按书写位置查运算符；表里没有时按字符所在的区段取默认值，第二项为 `false`。
    pub fn operator(&self, text: &str, forms: [Form; 3]) -> (Definition, bool) {
        let find = |form: Form| self.operators[form as usize].get(text);
        if let Some(operator) = forms.into_iter().find_map(find) {
            return (operator.clone(), true);
        }
        if text.len() > 1 && text.bytes().all(|byte| byte.is_ascii_alphabetic()) {
            return (Definition(1.0, 2.0, 1, None), false);
        }
        let c = text.chars().next().map_or(0, u32::from);
        let class = self
            .ranges
            .iter()
            .find(|(_, last, _)| c <= *last)
            .filter(|(first, ..)| c >= *first)
            .map_or(3, |(_, _, class)| *class);
        let (left, right) = self.spacing[class as usize];
        (Definition(left, right, class, None), false)
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn byte(&mut self) -> u8 {
        self.at += 1;
        self.bytes[self.at - 1]
    }

    fn varint(&mut self) -> u32 {
        let (mut value, mut shift) = (0, 0);
        loop {
            let byte = self.byte();
            value |= u32::from(byte & 127) << shift;
            if byte < 128 {
                return value;
            }
            shift += 7;
        }
    }

    fn signed(&mut self) -> i32 {
        let value = self.varint();
        (value >> 1) as i32 ^ -((value & 1) as i32)
    }

    fn milli(&mut self) -> f64 {
        f64::from(self.signed()) / 1000.0
    }

    fn glyph(&mut self) -> Glyph {
        let flags = self.byte();
        if flags & 3 == 1 {
            return Glyph {
                shape: Shape::Remap(self.varint()),
                ..Glyph::default()
            };
        }
        let (height, depth, width) = (self.milli(), self.milli(), self.milli());
        let mut optional = |bit| if flags & bit != 0 { self.milli() } else { 0.0 };
        let (italic, skew, outer, shift) = (optional(4), optional(8), optional(16), optional(32));
        let shape = match flags & 3 {
            2 => Shape::Characters((0..self.varint()).map(|_| self.varint()).collect()),
            3 => {
                let id = GlyphId(self.at as u32);
                let mut points = 0;
                self.segments(|_| points += 1);
                if points == 0 {
                    Shape::Blank
                } else {
                    Shape::Outline(id)
                }
            }
            _ => Shape::Blank,
        };
        Glyph {
            height,
            depth,
            width,
            italic,
            skew,
            outer,
            shift,
            shape,
        }
    }

    fn outline(&mut self) -> Vec<Segment> {
        let mut segments = Vec::new();
        self.segments(|segment| segments.push(segment));
        if !segments.is_empty() {
            segments.push(Segment::Close);
        }
        segments
    }

    /// 命令依次为 M、L、H、V、Q、T、C、S、Z，点写成与上一点的差。
    fn segments(&mut self, mut push: impl FnMut(Segment)) {
        let count = self.varint();
        let mut at = [0.0_f32; 2];
        // T、S 省略的控制点由上一段的控制点对称得到。
        let mut control: Option<(bool, [f32; 2])> = None;
        for _ in 0..count {
            let command = self.byte();
            let mut pen = at;
            let mut point = |reader: &mut Self| {
                pen = [
                    pen[0] + reader.signed() as f32,
                    pen[1] + reader.signed() as f32,
                ];
                pen
            };
            let mirrored = |cubic| match control {
                Some((kind, c)) if kind == cubic => [2.0 * at[0] - c[0], 2.0 * at[1] - c[1]],
                _ => at,
            };
            let mut next = None;
            at = match command {
                0 | 1 => {
                    let to = point(self);
                    push(if command == 0 {
                        Segment::Move(to)
                    } else {
                        Segment::Line(to)
                    });
                    to
                }
                2 | 3 => {
                    let delta = self.signed() as f32;
                    let mut to = at;
                    to[usize::from(command) - 2] += delta;
                    push(Segment::Line(to));
                    to
                }
                4 | 5 => {
                    let c = if command == 4 {
                        point(self)
                    } else {
                        mirrored(false)
                    };
                    let to = point(self);
                    push(Segment::Quad(c, to));
                    next = Some((false, c));
                    to
                }
                6 | 7 => {
                    let first = if command == 6 {
                        point(self)
                    } else {
                        mirrored(true)
                    };
                    let second = point(self);
                    let to = point(self);
                    push(Segment::Cubic(first, second, to));
                    next = Some((true, second));
                    to
                }
                _ => {
                    push(Segment::Close);
                    at
                }
            };
            control = next;
        }
    }
}
