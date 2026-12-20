use gpui_kit::{Div, FontFeatures, SharedString, div, prelude::*};
use std::sync::LazyLock;

/// A changing number that keeps its width, so what is beside it stays put. The
/// `widest` texts are measured but not painted. Digits share one width.
pub fn steady<T: Into<SharedString>>(
    text: impl Into<SharedString>,
    widest: impl IntoIterator<Item = T>,
) -> Div {
    div()
        .flex_none()
        .whitespace_nowrap()
        .font_features(tabular())
        .child(text.into())
        .children(
            widest
                .into_iter()
                .map(|text| div().h_0().overflow_hidden().invisible().child(text.into())),
        )
}

/// Digits of one width.
pub(crate) fn tabular() -> FontFeatures {
    static TABULAR: LazyLock<FontFeatures> =
        LazyLock::new(|| serde_json::from_str(r#"{"tnum": 1}"#).expect("a valid tag"));
    TABULAR.clone()
}
