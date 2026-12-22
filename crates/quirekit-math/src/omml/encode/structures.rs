//! 分式、根式、上下标、括号与装饰，对应 `encode/structures.ts`。

use super::{
    Encoder,
    build::{RunStyle, element, properties, property},
    tables::{accent_character, under_arrow_character},
};
use crate::{
    latex::model::{
        Accent, DelimiterSize, Expression, Fence, Fraction, Radical, Scripts, Sequence,
    },
    omml::OmmlElement,
};

impl Encoder {
    pub(super) fn fraction(&mut self, fraction: &Fraction, style: RunStyle) -> OmmlElement {
        let no_bar = matches!(
            fraction.command,
            "binom" | "dbinom" | "tbinom" | "choose" | "atop"
        );
        let encoded = element(
            "m:f",
            vec![
                properties("m:fPr", [no_bar.then(|| property("m:type", "noBar"))]).into(),
                self.slot("m:num", Some(&fraction.numerator), style).into(),
                self.slot("m:den", Some(&fraction.denominator), style)
                    .into(),
            ],
        );
        if !no_bar || fraction.command == "atop" {
            return encoded;
        }
        let content = element("m:e", vec![encoded.into()]);
        element("m:d", vec![properties("m:dPr", []).into(), content.into()])
    }

    pub(super) fn radical(&mut self, radical: &Radical, style: RunStyle) -> OmmlElement {
        let hidden = radical.degree.is_none();
        element(
            "m:rad",
            vec![
                properties("m:radPr", [hidden.then(|| property("m:degHide", "1"))]).into(),
                self.slot("m:deg", radical.degree.as_ref(), style).into(),
                self.slot("m:e", Some(&radical.radicand), style).into(),
            ],
        )
    }

    pub(super) fn scripts(&mut self, scripts: &Scripts, style: RunStyle) -> OmmlElement {
        let base = self.expression_slot(Some(&scripts.base), style);
        self.script_element(
            base,
            scripts.subscript.as_ref(),
            scripts.superscript.as_ref(),
            style,
        )
    }

    /// 给 `base`（`m:e`）加上下标，至少有一个。
    pub(super) fn script_element(
        &mut self,
        base: OmmlElement,
        subscript: Option<&Sequence>,
        superscript: Option<&Sequence>,
        style: RunStyle,
    ) -> OmmlElement {
        let (tag, properties_tag) = match (subscript, superscript) {
            (Some(_), Some(_)) => ("m:sSubSup", "m:sSubSupPr"),
            (Some(_), None) => ("m:sSub", "m:sSubPr"),
            _ => ("m:sSup", "m:sSupPr"),
        };
        let mut children = vec![properties(properties_tag, []).into(), base.into()];
        if subscript.is_some() {
            children.push(self.slot("m:sub", subscript, style).into());
        }
        if superscript.is_some() {
            children.push(self.slot("m:sup", superscript, style).into());
        }
        element(tag, children)
    }

    pub(super) fn fence(&mut self, fence: &Fence, style: RunStyle) -> OmmlElement {
        // `\middle` 把内容分成几段；Word 只有一种分隔符，取第一个。
        let mut groups: Vec<Vec<&Expression>> = vec![Vec::new()];
        let mut separator = None;
        for child in &fence.content.children {
            match child {
                Expression::Delimiter(delimiter) if delimiter.size == DelimiterSize::Middle => {
                    separator.get_or_insert(delimiter.value);
                    groups.push(Vec::new());
                }
                _ => groups.last_mut().expect("至少有一段").push(child),
            }
        }
        let mut children = vec![delimiter_properties(fence.open, fence.close, separator).into()];
        for group in groups {
            children.push(element("m:e", self.children(&group, style)).into());
        }
        element("m:d", children)
    }

    pub(super) fn accent(&mut self, accent: &Accent, style: RunStyle) -> OmmlElement {
        let base = self.slot("m:e", Some(&accent.content), style);
        let group = |items: [Option<OmmlElement>; 3], base: OmmlElement| {
            element(
                "m:groupChr",
                vec![properties("m:groupChrPr", items).into(), base.into()],
            )
        };
        match accent.name {
            "overline" | "underline" => {
                let top = accent.name == "overline";
                let position = top.then(|| property("m:pos", "top"));
                element(
                    "m:bar",
                    vec![properties("m:barPr", [position]).into(), base.into()],
                )
            }
            "overbrace" => {
                let items = [
                    Some(property("m:chr", "⏞")),
                    Some(property("m:pos", "top")),
                    Some(property("m:vertJc", "bot")),
                ];
                self.annotate("m:limUpp", group(items, base), accent, style)
            }
            "underbrace" => {
                let inner = group([None, None, None], base);
                self.annotate("m:limLow", inner, accent, style)
            }
            "overset" | "stackrel" => self.limit("m:limUpp", base, accent, style),
            "underset" => self.limit("m:limLow", base, accent, style),
            "xrightarrow" | "xleftarrow" => {
                let arrow = if accent.name == "xrightarrow" {
                    "→"
                } else {
                    "←"
                };
                let items = [
                    Some(property("m:chr", arrow)),
                    Some(property("m:vertJc", "bot")),
                    None,
                ];
                let boxed = element("m:box", vec![properties("m:boxPr", []).into(), base.into()]);
                let inner = group(items, element("m:e", vec![boxed.into()]));
                self.annotate("m:limLow", inner, accent, style)
            }
            name => {
                if let Some(arrow) = under_arrow_character(name) {
                    return group([Some(property("m:chr", arrow)), None, None], base);
                }
                let character = accent_character(name).map(|value| property("m:chr", value));
                element(
                    "m:acc",
                    vec![properties("m:accPr", [character]).into(), base.into()],
                )
            }
        }
    }

    /// 有标注时把它放在 `inner` 的上方或下方。
    fn annotate(
        &mut self,
        tag: &'static str,
        inner: OmmlElement,
        accent: &Accent,
        style: RunStyle,
    ) -> OmmlElement {
        if accent.annotation.is_none() {
            return inner;
        }
        let base = element("m:e", vec![inner.into()]);
        self.limit(tag, base, accent, style)
    }

    fn limit(
        &mut self,
        tag: &'static str,
        base: OmmlElement,
        accent: &Accent,
        style: RunStyle,
    ) -> OmmlElement {
        self.limit_element(tag, base, accent.annotation.as_ref(), style)
    }

    /// 在 `base`（`m:e`）的上方或下方放一段内容。
    pub(super) fn limit_element(
        &mut self,
        tag: &'static str,
        base: OmmlElement,
        limit: Option<&Sequence>,
        style: RunStyle,
    ) -> OmmlElement {
        element(
            tag,
            vec![
                properties(&format!("{tag}Pr"), []).into(),
                base.into(),
                self.slot("m:lim", limit, style).into(),
            ],
        )
    }
}

/// 括号的设置，与默认的圆括号和竖线分隔符相同的不写。
pub(super) fn delimiter_properties(
    open: &str,
    close: &str,
    separator: Option<&str>,
) -> OmmlElement {
    properties(
        "m:dPr",
        [
            (open != "(").then(|| property("m:begChr", open)),
            separator
                .filter(|separator| *separator != "|")
                .map(|separator| property("m:sepChr", separator)),
            (close != ")").then(|| property("m:endChr", close)),
        ],
    )
}
