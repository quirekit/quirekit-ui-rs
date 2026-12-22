//! Word 公式的 MathML，对应 `mathml/convert.ts` 与 `mathml/tokens.ts`。

use icu_properties::{
    CodePointMapData,
    props::{GeneralCategory, GeneralCategoryGroup},
};

use super::Element;
use crate::{OmmlElement, js::is_space};

/// `m:oMath` 或 `m:oMathPara`；后者的几个公式各占一行。
pub(super) fn formula(element: &OmmlElement) -> Vec<Element> {
    if element.tag != "m:oMathPara" {
        return vec![row(Some(element))];
    }
    let mut body = Vec::new();
    for formula in element.elements().filter(|child| child.tag == "m:oMath") {
        if !body.is_empty() {
            body.push(Element::new("mspace", Vec::new()).with("linebreak", "newline"));
        }
        body.push(row(Some(formula)));
    }
    body
}

/// 读取结构的一项设置，开关项写成 `1` 或 `0`。
fn property<'a>(node: &'a OmmlElement, container: &str, tag: &str) -> Option<&'a str> {
    let item = node.child(container)?.child(tag)?;
    Some(match item.value() {
        None | Some("on" | "true") => "1",
        Some("off" | "false") => "0",
        Some(value) => value,
    })
}

fn row(node: Option<&OmmlElement>) -> Element {
    Element::row(
        node.iter()
            .flat_map(|node| node.elements())
            .flat_map(convert)
            .collect(),
    )
}

fn run(node: &OmmlElement) -> Vec<Element> {
    let style = node.child("m:rPr");
    let read = |tag: &str| {
        style
            .and_then(|style| style.child(tag))
            .map(|item| item.value().unwrap_or("1"))
    };
    // 修订中插入的文字要显示，删除的文字不显示。
    let mut text = String::new();
    for part in node.elements() {
        let inserted = (part.tag == "w:ins").then(|| part.elements());
        let own = (part.tag != "w:ins").then_some(part);
        for item in inserted.into_iter().flatten().chain(own) {
            if matches!(item.tag.as_str(), "m:t" | "w:t") {
                text.push_str(&item.text());
            }
        }
    }
    if text.is_empty() {
        Vec::new()
    } else if read("m:nor").is_some() {
        vec![Element::token("mtext", text)]
    } else {
        tokenize(&text, variant(read("m:scr"), read("m:sty")))
    }
}

/// `m:scr` 与 `m:sty` 合起来对应的字体名。
fn variant(script: Option<&str>, style: Option<&str>) -> Option<&'static str> {
    Some(match (script.unwrap_or(""), style.unwrap_or("")) {
        ("", "p") => "normal",
        ("", "b") => "bold",
        ("", "bi") => "bold-italic",
        ("", "i") => "italic",
        ("double-struck", "p" | "") => "double-struck",
        ("script", "p" | "") => "script",
        ("script", "b") => "bold-script",
        ("fraktur", "p" | "") => "fraktur",
        ("fraktur", "b") => "bold-fraktur",
        ("sans-serif", "p") => "sans-serif",
        ("sans-serif", "") => "sans-serif-italic",
        ("sans-serif", "b") => "bold-sans-serif",
        ("sans-serif", "bi") => "sans-serif-bold-italic",
        ("monospace", "p" | "") => "monospace",
        _ => return None,
    })
}

fn is_blank(c: char) -> bool {
    is_space(c) || matches!(c, '\u{2000}'..='\u{200B}')
}

fn blank_width(c: char) -> f64 {
    match c {
        '\u{2003}' => 1.0,
        '\u{2002}' => 0.5,
        '\u{2004}' => 0.2778,
        '\u{2009}' => 0.1667,
        '\u{205F}' => 0.2222,
        '\u{200A}' => 0.1,
        _ => 0.25,
    }
}

/// 把一段文字拆成数字、字母、空白与运算符。
fn tokenize(text: &str, variant: Option<&str>) -> Vec<Element> {
    let chars: Vec<char> = text.chars().collect();
    let categories = CodePointMapData::<GeneralCategory>::new();
    let styled = |element: Element| match variant {
        Some(variant) => element.with("mathvariant", variant),
        None => element,
    };
    let span = |start: usize, accepts: fn(char) -> bool| {
        chars[start..]
            .iter()
            .position(|&c| !accepts(c))
            .map_or(chars.len(), |length| start + length)
    };
    let digit = |c: char| c.is_ascii_digit();
    let mut out = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        let start = at;
        if digit(c) {
            at = span(at, digit);
            if chars.get(at) == Some(&'.') && chars.get(at + 1).is_some_and(|&c| digit(c)) {
                at = span(at + 1, digit);
            }
            let number: String = chars[start..at].iter().collect();
            out.push(styled(Element::token("mn", number)));
        } else if is_blank(c) {
            at = span(at, is_blank);
            out.push(Element::space(
                chars[start..at].iter().copied().map(blank_width).sum(),
            ));
        } else {
            at += 1;
            out.push(
                if GeneralCategoryGroup::Letter.contains(categories.get(c)) {
                    styled(Element::token("mi", c))
                } else {
                    Element::token("mo", c)
                },
            );
        }
    }
    out
}

fn convert(node: &OmmlElement) -> Vec<Element> {
    let slot = |tag: &str| row(node.child(tag));
    let shape =
        |tag, slots: &[&str]| Element::new(tag, slots.iter().map(|tag| slot(tag)).collect());
    vec![match node.tag.as_str() {
        "m:r" => return run(node),
        "m:f" => match property(node, "m:fPr", "m:type") {
            Some("lin") => Element::row(vec![
                slot("m:num"),
                Element::token("mo", "/"),
                slot("m:den"),
            ]),
            kind => {
                let fraction = shape("mfrac", &["m:num", "m:den"]);
                match kind {
                    Some("noBar") => fraction.with("linethickness", "0"),
                    Some("skw") => fraction.with("bevelled", "true"),
                    _ => fraction,
                }
            }
        },
        "m:rad" if property(node, "m:radPr", "m:degHide") == Some("1") => shape("msqrt", &["m:e"]),
        "m:rad" => shape("mroot", &["m:e", "m:deg"]),
        "m:sSub" => shape("msub", &["m:e", "m:sub"]),
        "m:sSup" => shape("msup", &["m:e", "m:sup"]),
        "m:sSubSup" => shape("msubsup", &["m:e", "m:sub", "m:sup"]),
        "m:sPre" => Element::new(
            "mmultiscripts",
            vec![
                slot("m:e"),
                Element::new("mprescripts", Vec::new()),
                slot("m:sub"),
                slot("m:sup"),
            ],
        ),
        "m:nary" => nary(node),
        "m:d" => delimiter(node),
        "m:func" => Element::row(vec![
            slot("m:fName"),
            Element::token("mo", "\u{2061}"),
            slot("m:e"),
        ]),
        "m:limLow" => shape("munder", &["m:e", "m:lim"]),
        "m:limUpp" => shape("mover", &["m:e", "m:lim"]),
        "m:acc" => {
            let mark = property(node, "m:accPr", "m:chr").unwrap_or("\u{302}");
            Element::new("mover", vec![slot("m:e"), stretchy(accent_glyph(mark))])
                .with("accent", "true")
        }
        "m:bar" if property(node, "m:barPr", "m:pos") == Some("top") => {
            Element::new("mover", vec![slot("m:e"), stretchy("‾")]).with("accent", "true")
        }
        "m:bar" => {
            Element::new("munder", vec![slot("m:e"), stretchy("_")]).with("accentunder", "true")
        }
        "m:groupChr" => {
            let mark = property(node, "m:groupChrPr", "m:chr").unwrap_or("⏟");
            let above = property(node, "m:groupChrPr", "m:pos") == Some("top");
            let tag = if above { "mover" } else { "munder" };
            Element::new(tag, vec![slot("m:e"), stretchy(mark)])
        }
        "m:m" => matrix(node),
        "m:eqArr" => equation_array(node),
        "m:borderBox" => border_box(node),
        "m:box" => slot("m:e"),
        "m:phant" => phantom(node),
        _ => Element::token("mtext", "□"),
    }]
}

fn stretchy(glyph: &str) -> Element {
    Element::token("mo", glyph).with("stretchy", "true")
}

/// 组合用的重音符对应的、可以随内容伸长的字符。
fn accent_glyph(mark: &str) -> &str {
    match mark {
        "\u{302}" => "^",
        "\u{303}" => "~",
        "\u{305}" => "‾",
        "\u{304}" => "¯",
        "\u{20D7}" => "→",
        "\u{20D6}" => "←",
        "\u{20E1}" => "↔",
        "\u{307}" => "˙",
        "\u{308}" => "¨",
        "\u{20DB}" => "⋯",
        "\u{30C}" => "ˇ",
        "\u{301}" => "´",
        "\u{300}" => "`",
        "\u{306}" => "˘",
        "\u{30A}" => "˚",
        mark => mark,
    }
}

fn nary(node: &OmmlElement) -> Element {
    let read = |tag| property(node, "m:naryPr", tag);
    let glyph = read("m:chr").unwrap_or("∫");
    let integral = matches!(glyph, "∫" | "∬" | "∭" | "⨌" | "∮" | "∯" | "∰");
    let stacked = match read("m:limLoc") {
        Some(location) => location == "undOvr",
        None => !integral,
    };
    let mut operator = Element::token("mo", glyph)
        .with("largeop", "true")
        .with("movablelimits", "false");
    if read("m:grow") == Some("1") {
        operator = operator.with("stretchy", "true");
    }
    let limit = |hide, tag| (read(hide) != Some("1")).then(|| row(node.child(tag)));
    let (lower, upper) = (limit("m:subHide", "m:sub"), limit("m:supHide", "m:sup"));
    let tag = match (lower.is_some(), upper.is_some(), stacked) {
        (false, false, _) => None,
        (true, true, true) => Some("munderover"),
        (true, true, false) => Some("msubsup"),
        (true, false, true) => Some("munder"),
        (true, false, false) => Some("msub"),
        (false, true, true) => Some("mover"),
        (false, true, false) => Some("msup"),
    };
    let scripted = match tag {
        Some(tag) => Element::new(
            tag,
            [Some(operator), lower, upper]
                .into_iter()
                .flatten()
                .collect(),
        ),
        None => operator,
    };
    Element::row(vec![scripted, row(node.child("m:e"))])
}

fn delimiter(node: &OmmlElement) -> Element {
    let read = |tag| property(node, "m:dPr", tag);
    let grow = if read("m:grow") == Some("0") {
        "false"
    } else {
        "true"
    };
    let fence = |glyph: &str| {
        (!glyph.is_empty()).then(|| {
            Element::token("mo", glyph)
                .with("fence", "true")
                .with("stretchy", grow)
        })
    };
    let separator = Element::token("mo", read("m:sepChr").unwrap_or("|")).with("stretchy", grow);
    let mut children: Vec<_> = fence(read("m:begChr").unwrap_or("(")).into_iter().collect();
    for (index, slot) in node.elements().filter(|item| item.tag == "m:e").enumerate() {
        if index > 0 {
            children.push(separator.clone());
        }
        children.push(row(Some(slot)));
    }
    children.extend(fence(read("m:endChr").unwrap_or(")")));
    Element::row(children)
}

fn matrix(node: &OmmlElement) -> Element {
    let groups = node.child("m:mPr").and_then(|style| style.child("m:mcs"));
    let mut aligns = Vec::new();
    for group in groups.iter().flat_map(|groups| groups.elements()) {
        let count = property(group, "m:mcPr", "m:count").unwrap_or("1");
        let align = property(group, "m:mcPr", "m:mcJc").unwrap_or("center");
        // 列数的上限与 Word 相同，防止异常文件写出巨大的数。
        let count = count.trim().parse::<usize>().unwrap_or(0).min(64);
        aligns.extend(std::iter::repeat_n(align, count));
    }
    let rows = node
        .elements()
        .filter(|item| item.tag == "m:mr")
        .map(|item| {
            let cells = item
                .elements()
                .map(|cell| Element::new("mtd", vec![row(Some(cell))]));
            Element::new("mtr", cells.collect())
        });
    let table = Element::new("mtable", rows.collect());
    if aligns.is_empty() {
        table
    } else {
        table.with("columnalign", aligns.join(" "))
    }
}

/// 公式组的各行居中，对齐记号 `&` 不显示。
fn equation_array(node: &OmmlElement) -> Element {
    fn remove_marks(element: &mut Element) {
        element.children.retain(|child| {
            !(child.tag == "mo" && child.text == "&" && child.attributes.is_empty())
        });
        element.children.iter_mut().for_each(remove_marks);
    }
    let rows = node
        .elements()
        .filter(|item| item.tag == "m:e")
        .map(|item| {
            let mut content = row(Some(item));
            remove_marks(&mut content);
            Element::new("mtr", vec![Element::new("mtd", vec![content])])
        });
    Element::new("mtable", rows.collect())
}

fn border_box(node: &OmmlElement) -> Element {
    let on = |tag| property(node, "m:borderBoxPr", tag) == Some("1");
    let notation: Vec<_> = [
        (!on("m:hideTop"), "top"),
        (!on("m:hideBot"), "bottom"),
        (!on("m:hideLeft"), "left"),
        (!on("m:hideRight"), "right"),
        (on("m:strikeH"), "horizontalstrike"),
        (on("m:strikeV"), "verticalstrike"),
        (on("m:strikeBLTR"), "updiagonalstrike"),
        (on("m:strikeTLBR"), "downdiagonalstrike"),
    ]
    .into_iter()
    .filter(|(drawn, _)| *drawn)
    .map(|(_, name)| name)
    .collect();
    let content = row(node.child("m:e"));
    if notation.is_empty() {
        content
    } else {
        Element::new("menclose", vec![content]).with("notation", notation.join(" "))
    }
}

/// 占位内容：隐藏时只占位置，另外可以把宽、高、深各自当作零。
fn phantom(node: &OmmlElement) -> Element {
    let read = |tag| property(node, "m:phantPr", tag);
    let mut content = row(node.child("m:e"));
    if read("m:show") == Some("0") {
        content = Element::new("mphantom", vec![content]);
    }
    let zeros = [
        ("m:zeroWid", "width"),
        ("m:zeroAsc", "height"),
        ("m:zeroDesc", "depth"),
    ];
    let zeros: Vec<_> = zeros
        .into_iter()
        .filter(|(tag, _)| read(tag) == Some("1"))
        .map(|(_, name)| (name, "0".to_owned()))
        .collect();
    if zeros.is_empty() {
        return content;
    }
    let mut padded = Element::new("mpadded", vec![content]);
    padded.attributes = zeros;
    padded
}
