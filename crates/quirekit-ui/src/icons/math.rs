//! What a formula palette shows for each kind of formula, as the web's does.

/// A kind of mathematical notation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MathIcon {
    /// Fractions, roots and scripts.
    Basic,
    /// Integrals, sums and limits.
    Calculus,
    /// Named functions.
    Functions,
    /// Marks above letters.
    Accents,
    /// Brackets.
    Delimiters,
    /// Matrices.
    Matrix,
    /// Products and other sequences.
    Sequences,
    /// Greek letters.
    Greek,
    /// Other symbols.
    Symbols,
}

impl MathIcon {
    pub(crate) fn path(self) -> &'static str {
        match self {
            Self::Basic => "quirekit/math/basic.svg",
            Self::Calculus => "quirekit/math/calculus.svg",
            Self::Functions => "quirekit/math/functions.svg",
            Self::Accents => "quirekit/math/accents.svg",
            Self::Delimiters => "quirekit/math/delimiters.svg",
            Self::Matrix => "quirekit/math/matrix.svg",
            Self::Sequences => "quirekit/math/sequences.svg",
            Self::Greek => "quirekit/math/greek.svg",
            Self::Symbols => "quirekit/math/symbols.svg",
        }
    }
}

pub(super) const FILES: &[(&str, &[u8])] = &[
    (
        "quirekit/math/basic.svg",
        include_bytes!("../../assets/math/basic.svg"),
    ),
    (
        "quirekit/math/calculus.svg",
        include_bytes!("../../assets/math/calculus.svg"),
    ),
    (
        "quirekit/math/functions.svg",
        include_bytes!("../../assets/math/functions.svg"),
    ),
    (
        "quirekit/math/accents.svg",
        include_bytes!("../../assets/math/accents.svg"),
    ),
    (
        "quirekit/math/delimiters.svg",
        include_bytes!("../../assets/math/delimiters.svg"),
    ),
    (
        "quirekit/math/matrix.svg",
        include_bytes!("../../assets/math/matrix.svg"),
    ),
    (
        "quirekit/math/sequences.svg",
        include_bytes!("../../assets/math/sequences.svg"),
    ),
    (
        "quirekit/math/greek.svg",
        include_bytes!("../../assets/math/greek.svg"),
    ),
    (
        "quirekit/math/symbols.svg",
        include_bytes!("../../assets/math/symbols.svg"),
    ),
];
