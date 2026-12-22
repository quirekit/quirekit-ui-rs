//! OMML 取值与命令的对照表，对应 `decode/tables.ts`。

pub fn nary_command(character: &str) -> Option<&'static str> {
    Some(match character {
        "∫" => "int",
        "∬" => "iint",
        "∭" => "iiint",
        "⨌" => "iiiint",
        "∮" => "oint",
        "∯" => "oiint",
        "∰" => "oiiint",
        "∑" => "sum",
        "∏" => "prod",
        "∐" => "coprod",
        "⋃" => "bigcup",
        "⋂" => "bigcap",
        "⋁" => "bigvee",
        "⋀" => "bigwedge",
        "⨁" => "bigoplus",
        "⨂" => "bigotimes",
        "⨀" => "bigodot",
        "⨄" => "biguplus",
        "⨆" => "bigsqcup",
        _ => return None,
    })
}

/// 上下限默认放在旁边的运算符。
pub fn is_side_operator(command: &str) -> bool {
    matches!(
        command,
        "int" | "iint" | "iiint" | "iiiint" | "oint" | "oiint" | "oiiint"
    )
}

pub fn accent_command(character: &str) -> Option<&'static str> {
    Some(match character {
        "\u{302}" => "widehat",
        "\u{2C6}" => "hat",
        "\u{2DC}" => "tilde",
        "\u{303}" => "widetilde",
        "\u{305}" => "bar",
        "\u{20D7}" => "vec",
        "\u{307}" => "dot",
        "\u{308}" => "ddot",
        "\u{20DB}" => "dddot",
        "\u{30C}" => "check",
        "\u{301}" => "acute",
        "\u{300}" => "grave",
        "\u{306}" => "breve",
        "\u{30A}" => "mathring",
        "\u{20D6}" => "overleftarrow",
        "\u{20E1}" => "overleftrightarrow",
        _ => return None,
    })
}

/// 带上下限的函数名对应的命令。
pub fn limit_operator(name: &str) -> Option<&'static str> {
    Some(match name {
        "lim" => "lim",
        "lim sup" => "limsup",
        "lim inf" => "liminf",
        "max" => "max",
        "min" => "min",
        "sup" => "sup",
        "inf" => "inf",
        "det" => "det",
        "gcd" => "gcd",
        "Pr" => "Pr",
        _ => return None,
    })
}

pub fn delimiter_spelling(character: &str) -> Option<&'static str> {
    Some(match character {
        "" => ".",
        "(" => "(",
        ")" => ")",
        "[" => "[",
        "]" => "]",
        "{" => "\\{",
        "}" => "\\}",
        "|" => "|",
        "‖" => "\\|",
        "⟨" => "\\langle ",
        "⟩" => "\\rangle ",
        "⌊" => "\\lfloor ",
        "⌋" => "\\rfloor ",
        "⌈" => "\\lceil ",
        "⌉" => "\\rceil ",
        "/" => "/",
        _ => return None,
    })
}

/// 只含一个矩阵的括号对应的环境。
pub fn fenced_matrix(open: &str, close: &str) -> Option<&'static str> {
    Some(match (open, close) {
        ("{", "") => "cases",
        ("(", ")") => "pmatrix",
        ("[", "]") => "bmatrix",
        ("{", "}") => "Bmatrix",
        ("|", "|") => "vmatrix",
        ("‖", "‖") => "Vmatrix",
        _ => return None,
    })
}
