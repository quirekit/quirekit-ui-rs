//! 判断字符是正文还是数学符号，对应 `shared/script.ts`。

use icu_properties::{
    CodePointMapData, CodePointSetData,
    props::{ExtendedPictographic, Script},
};

/// 字符是否属于正文：数学字体覆盖的文字以外，以及东亚标点与表情。
/// 这类字符输入时写成 `\text{…}`。`value` 是一个字符或一个短的符号值。
pub fn is_math_text_scalar(value: &str) -> bool {
    let scripts = CodePointMapData::<Script>::new();
    let pictographs = CodePointSetData::new::<ExtendedPictographic>();
    value.is_empty()
        || value.chars().any(|c| {
            !matches!(
                scripts.get(c),
                Script::Latin
                    | Script::Greek
                    | Script::Cyrillic
                    | Script::Common
                    | Script::Inherited
            ) || matches!(c, '\u{3000}'..='\u{303F}' | '\u{FF00}'..='\u{FFEF}')
                || pictographs.contains(c)
        })
}
