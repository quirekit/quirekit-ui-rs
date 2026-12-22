//! 把公式语法树写成 OMML，对应 `encode`。写法与 Word 的 LaTeX 输入产出的一致。

mod build;
mod matrix;
mod named;
mod structures;
mod tables;

use build::{RunStyle, element, run};
use tables::space_characters;

use super::{OmmlElement, OmmlNode};
use crate::latex::model::{DelimiterSize, Document, Expression, Sequence};

/// 写出的公式，以及 Word 表达不了、因而丢掉的写法。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Encoding {
    pub element: OmmlElement,
    pub losses: Vec<&'static str>,
}

/// 写出一个公式；`display` 时外层是 `m:oMathPara`。
pub fn encode_math_omml(document: &Document, display: bool) -> Encoding {
    let mut encoder = Encoder { losses: Vec::new() };
    let math = element(
        "m:oMath",
        encoder.sequence(&document.root, RunStyle::default()),
    );
    Encoding {
        element: if display {
            element("m:oMathPara", vec![math.into()])
        } else {
            math
        },
        losses: encoder.losses,
    }
}

struct Encoder {
    /// 按首次出现的顺序，不重复。
    losses: Vec<&'static str>,
}

impl Encoder {
    fn lose(&mut self, loss: &'static str) {
        if !self.losses.contains(&loss) {
            self.losses.push(loss);
        }
    }

    fn sequence(&mut self, sequence: &Sequence, style: RunStyle) -> Vec<OmmlNode> {
        self.children(&sequence.children.iter().collect::<Vec<_>>(), style)
    }

    /// 写出相邻的成分，连续的普通字符合成一段文字。
    fn children(&mut self, children: &[&Expression], style: RunStyle) -> Vec<OmmlNode> {
        let mut out = Vec::new();
        let mut text = String::new();
        let mut index = 0;
        while let Some(&child) = children.get(index) {
            index += 1;
            match child {
                Expression::Symbol(symbol) => text.push_str(match symbol.value.as_str() {
                    "′" => "'",
                    value => value,
                }),
                Expression::Space(space) => match space_characters(space.width) {
                    Some(space) => text.push_str(space),
                    None => self.lose("negative-space"),
                },
                Expression::Delimiter(delimiter) => {
                    if delimiter.size != DelimiterSize::Middle {
                        self.lose("delimiter-size");
                    }
                    text.push_str(delimiter.value);
                }
                Expression::Switch(_) => self.lose("style-switch"),
                Expression::Marker(_) => self.lose("equation-marker"),
                _ => {
                    flush(&mut out, &mut text, style);
                    if let Expression::Sequence(sequence) = child {
                        out.extend(self.sequence(sequence, style));
                        continue;
                    }
                    // 没有写花括号的运算符与函数以下一个成分为作用对象，与 Word 相同。
                    let operand = children
                        .get(index)
                        .copied()
                        .filter(|next| takes_operand(child) && is_operand(next));
                    index += usize::from(operand.is_some());
                    out.extend(self.structure(child, operand, style));
                }
            }
        }
        flush(&mut out, &mut text, style);
        out
    }

    fn structure(
        &mut self,
        expression: &Expression,
        operand: Option<&Expression>,
        style: RunStyle,
    ) -> Vec<OmmlNode> {
        let element = match expression {
            Expression::Fraction(fraction) => self.fraction(fraction, style),
            Expression::Radical(radical) => self.radical(radical, style),
            Expression::Scripts(scripts) => self.scripts(scripts, style),
            Expression::Fence(fence) => self.fence(fence, style),
            Expression::Accent(accent) => self.accent(accent, style),
            Expression::Operator(operator) => self.operator(operator, operand, style),
            Expression::Function(function) => self.function(function, operand, style),
            Expression::Matrix(matrix) => return self.matrix(matrix, style),
            Expression::Styled(styled) => return self.styled(styled, operand, style),
            Expression::Text(text) => return self.text(text, style),
            Expression::Symbol(_)
            | Expression::Sequence(_)
            | Expression::Space(_)
            | Expression::Delimiter(_)
            | Expression::Switch(_)
            | Expression::Marker(_) => return self.children(&[expression], style),
        };
        vec![element.into()]
    }

    /// 以序列为内容的元素，没有序列时为空元素。
    fn slot(
        &mut self,
        tag: &'static str,
        sequence: Option<&Sequence>,
        style: RunStyle,
    ) -> OmmlElement {
        let children = sequence.map_or_else(Vec::new, |sequence| self.sequence(sequence, style));
        element(tag, children)
    }

    /// 以单个成分为内容的 `m:e`。
    fn expression_slot(&mut self, expression: Option<&Expression>, style: RunStyle) -> OmmlElement {
        let children =
            expression.map_or_else(Vec::new, |expression| self.children(&[expression], style));
        element("m:e", children)
    }
}

fn flush(out: &mut Vec<OmmlNode>, text: &mut String, style: RunStyle) {
    if !text.is_empty() {
        out.push(run(text, style).into());
        text.clear();
    }
}

fn takes_operand(expression: &Expression) -> bool {
    match expression {
        Expression::Operator(operator) => operator.body.is_none(),
        Expression::Function(function) => function.argument.is_none(),
        Expression::Styled(styled) => styled.name.starts_with("operatorname"),
        _ => false,
    }
}

fn is_operand(expression: &Expression) -> bool {
    !matches!(
        expression,
        Expression::Space(_)
            | Expression::Switch(_)
            | Expression::Marker(_)
            | Expression::Delimiter(_)
    )
}
