//! 大型运算符、函数、字体命令与文字，对应 `encode/named.ts`。

use super::{
    Encoder,
    build::{RunStyle, element, properties, property, run},
    tables::{font_style, nary_character},
};
use crate::{
    latex::{
        commands::{OPERATORS, Placement},
        model::{Expression, Function, Operator, Sequence, Styled, Text, TextPart},
    },
    omml::{OmmlElement, OmmlNode},
};

const UPRIGHT: RunStyle = RunStyle {
    sty: Some("p"),
    scr: None,
    normal: false,
};

fn function_element(name: Vec<OmmlNode>, argument: OmmlElement) -> OmmlElement {
    element(
        "m:func",
        vec![
            properties("m:funcPr", []).into(),
            element("m:fName", name).into(),
            argument.into(),
        ],
    )
}

impl Encoder {
    fn operand(
        &mut self,
        body: Option<&Sequence>,
        operand: Option<&Expression>,
        style: RunStyle,
    ) -> OmmlElement {
        match body {
            Some(_) => self.slot("m:e", body, style),
            None => self.expression_slot(operand, style),
        }
    }

    pub(super) fn operator(
        &mut self,
        operator: &Operator,
        operand: Option<&Expression>,
        style: RunStyle,
    ) -> OmmlElement {
        let argument = self.operand(operator.body.as_ref(), operand, style);
        let (lower, upper) = (operator.lower.as_ref(), operator.upper.as_ref());
        let side = operator.placement == Placement::Side;
        if let Some(character) = nary_character(operator.name) {
            // 上下限位置即使与默认相同也写明，与 Word 的 LaTeX 输入一致。
            let location = if side { "subSup" } else { "undOvr" };
            let items = [
                (!character.is_empty()).then(|| property("m:chr", character)),
                Some(property("m:limLoc", location)),
                lower.is_none().then(|| property("m:subHide", "1")),
                upper.is_none().then(|| property("m:supHide", "1")),
            ];
            return element(
                "m:nary",
                vec![
                    properties("m:naryPr", items).into(),
                    self.slot("m:sub", lower, style).into(),
                    self.slot("m:sup", upper, style).into(),
                    argument.into(),
                ],
            );
        }
        let name = OPERATORS
            .iter()
            .find(|(name, ..)| *name == operator.name)
            .map_or(operator.name, |(_, name, _)| name);
        let mut head = run(name, UPRIGHT);
        if side && (lower.is_some() || upper.is_some()) {
            let base = element("m:e", vec![head.into()]);
            head = self.script_element(base, lower, upper, style);
        } else {
            for (tag, limit) in [("m:limLow", lower), ("m:limUpp", upper)] {
                if limit.is_some() {
                    let base = element("m:e", vec![head.into()]);
                    head = self.limit_element(tag, base, limit, style);
                }
            }
        }
        function_element(vec![head.into()], argument)
    }

    pub(super) fn function(
        &mut self,
        function: &Function,
        operand: Option<&Expression>,
        style: RunStyle,
    ) -> OmmlElement {
        let (subscript, superscript) = (function.subscript.as_ref(), function.superscript.as_ref());
        let mut head = run(function.name, UPRIGHT);
        if subscript.is_some() || superscript.is_some() {
            let base = element("m:e", vec![head.into()]);
            head = self.script_element(base, subscript, superscript, style);
        }
        let argument = self.operand(function.argument.as_ref(), operand, style);
        function_element(vec![head.into()], argument)
    }

    pub(super) fn styled(
        &mut self,
        styled: &Styled,
        operand: Option<&Expression>,
        style: RunStyle,
    ) -> Vec<OmmlNode> {
        if let Some(style) = font_style(styled.name, style) {
            return self.sequence(&styled.content, style);
        }
        match styled.name {
            "operatorname" | "operatorname*" => {
                let upright = RunStyle {
                    sty: Some("p"),
                    ..style
                };
                let name = self.sequence(&styled.content, upright);
                let argument = self.expression_slot(operand, style);
                vec![function_element(name, argument).into()]
            }
            "boxed" => {
                let content = self.slot("m:e", Some(&styled.content), style);
                let children = vec![properties("m:borderBoxPr", []).into(), content.into()];
                vec![element("m:borderBox", children).into()]
            }
            "phantom" => self.phantom(styled, &[], style),
            "hphantom" => self.phantom(styled, &["m:zeroAsc", "m:zeroDesc"], style),
            "vphantom" => self.phantom(styled, &["m:zeroWid"], style),
            "pmod" | "mod" => {
                let parentheses = styled.name == "pmod";
                let mut out = Vec::new();
                if parentheses {
                    out.push(run("(", style).into());
                }
                out.push(run("mod", UPRIGHT).into());
                out.push(run("\u{2009}", style).into());
                out.extend(self.sequence(&styled.content, style));
                if parentheses {
                    out.push(run(")", style).into());
                }
                out
            }
            _ => self.sequence(&styled.content, style),
        }
    }

    /// 只占位不显示的内容，`zero` 列出不占的方向。
    fn phantom(&mut self, styled: &Styled, zero: &[&str], style: RunStyle) -> Vec<OmmlNode> {
        let items = std::iter::once(property("m:show", "0"))
            .chain(zero.iter().map(|tag| property(tag, "1")))
            .map(Some);
        let content = self.slot("m:e", Some(&styled.content), style);
        let children = vec![properties("m:phantPr", items).into(), content.into()];
        vec![element("m:phant", children).into()]
    }

    pub(super) fn text(&mut self, text: &Text, style: RunStyle) -> Vec<OmmlNode> {
        let normal = RunStyle {
            sty: match text.name {
                "textbf" => Some("b"),
                "textit" => Some("i"),
                _ => None,
            },
            scr: None,
            normal: true,
        };
        let mut out = Vec::new();
        for part in &text.parts {
            match part {
                // Word 的公式区会吞掉普通空格，改写成不换行空格。
                TextPart::Run(part) => {
                    out.push(run(&part.value.replace(' ', "\u{A0}"), normal).into());
                }
                TextPart::Formula(formula) => out.extend(self.sequence(formula, style)),
            }
        }
        out
    }
}
