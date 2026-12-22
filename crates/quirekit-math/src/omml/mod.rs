//! Word 的公式格式 OMML，对应 `packages/math-omml/src`。

mod compare;
mod decode;
mod defaults;
mod encode;
mod node;
mod serialize;

pub use compare::{canonical_omml, omml_fingerprint, same_omml};
pub use encode::{Encoding, encode_math_omml};
pub use node::{OmmlElement, OmmlNode};
pub use serialize::serialize_omml;

use crate::latex::{model::Diagnostic, parse_math_latex};

/// 把 LaTeX 写成 OMML；`display` 为独立成行的公式，外层是 `m:oMathPara`。
pub fn latex_to_omml(latex: &str, display: bool) -> Result<Encoding, Diagnostic> {
    Ok(encode_math_omml(&parse_math_latex(latex)?, display))
}

/// 把 OMML 转成 LaTeX，只在转回去与原公式完全等价时成功；失败时给出面向用户的原因。
pub fn omml_to_latex(element: &OmmlElement) -> Result<String, String> {
    let latex = decode::decode_formula(element).map_err(|error| error.0)?;
    let Ok(encoded) = latex_to_omml(&latex, element.tag == "m:oMathPara") else {
        return Err("该公式的写法无法用支持的 LaTeX 表达".to_owned());
    };
    if !encoded.losses.is_empty() || omml_fingerprint(&encoded.element) != omml_fingerprint(element)
    {
        return Err("转换后的公式与原公式不完全一致".to_owned());
    }
    Ok(latex)
}
