//! 符号的中英文名称。

const NAMES: &[(&str, &str, &str)] = &[
    ("times", "乘号", "Multiply"),
    ("cdot", "点乘", "Dot product"),
    ("div", "除号", "Divide"),
    ("pm", "正负号", "Plus or minus"),
    ("mp", "负正号", "Minus or plus"),
    ("le", "小于等于", "Less than or equal"),
    ("ge", "大于等于", "Greater than or equal"),
    ("ne", "不等于", "Not equal"),
    ("approx", "约等于", "Approximately equal"),
    ("infty", "无穷", "Infinity"),
    ("partial", "偏微分", "Partial derivative"),
    ("nabla", "梯度", "Nabla"),
    ("in", "属于", "Element of"),
    ("notin", "不属于", "Not an element of"),
    ("cup", "并集", "Union"),
    ("cap", "交集", "Intersection"),
    ("forall", "任意", "For all"),
    ("exists", "存在", "Exists"),
    ("to", "右箭头", "Right arrow"),
    ("leftarrow", "左箭头", "Left arrow"),
    ("leftrightarrow", "双向箭头", "Bidirectional arrow"),
    ("Rightarrow", "推出", "Implies"),
    ("Leftarrow", "由此得出", "Implied by"),
    ("Leftrightarrow", "等价", "If and only if"),
    ("ldots", "省略号", "Ellipsis"),
    ("cdots", "居中省略号", "Centered ellipsis"),
    ("vdots", "竖省略号", "Vertical ellipsis"),
    ("ddots", "对角省略号", "Diagonal ellipsis"),
    ("equiv", "恒等于", "Equivalent"),
    ("sim", "相似", "Similar"),
    ("simeq", "渐近等于", "Asymptotically equal"),
    ("propto", "正比于", "Proportional"),
    ("subset", "子集", "Subset"),
    ("supset", "超集", "Superset"),
    ("subseteq", "子集或相等", "Subset or equal"),
    ("supseteq", "超集或相等", "Superset or equal"),
    ("emptyset", "空集", "Empty set"),
    ("perp", "垂直", "Perpendicular"),
    ("parallel", "平行", "Parallel"),
    ("angle", "角", "Angle"),
    ("degree", "角度", "Degree"),
    ("otimes", "张量积", "Tensor product"),
    ("oplus", "直和", "Direct sum"),
    ("odot", "圆点乘", "Circled dot"),
    ("land", "逻辑与", "Logical and"),
    ("lor", "逻辑或", "Logical or"),
    ("neg", "逻辑非", "Logical negation"),
];

const GREEK: [(&str, &str); 24] = [
    ("alpha", "阿尔法"),
    ("beta", "贝塔"),
    ("gamma", "伽马"),
    ("delta", "德尔塔"),
    ("epsilon", "艾普西隆"),
    ("zeta", "泽塔"),
    ("eta", "伊塔"),
    ("theta", "西塔"),
    ("iota", "约塔"),
    ("kappa", "卡帕"),
    ("lambda", "兰姆达"),
    ("mu", "缪"),
    ("nu", "纽"),
    ("xi", "克西"),
    ("omicron", "奥米克戎"),
    ("pi", "派"),
    ("rho", "柔"),
    ("sigma", "西格玛"),
    ("tau", "陶"),
    ("upsilon", "宇普西隆"),
    ("phi", "斐"),
    ("chi", "希"),
    ("psi", "普西"),
    ("omega", "欧米伽"),
];

/// 中文名与英文名；没有中文名的用符号本身，没有英文名的用命令名。
pub fn of_symbol(name: &str, value: &str) -> (String, String) {
    if let Some((_, label, english)) = NAMES.iter().find(|(own, ..)| *own == name) {
        return ((*label).into(), (*english).into());
    }
    let lower = name.to_lowercase();
    let letter = lower.strip_prefix("var").unwrap_or(&lower);
    let greek = GREEK.iter().find(|(own, _)| *own == letter);
    let label = greek.map(|(_, label)| {
        let form = if name.starts_with("var") {
            "变体"
        } else if name.starts_with(|c: char| c.is_ascii_uppercase()) {
            "大写"
        } else {
            ""
        };
        format!("{form}{label}")
    });
    (label.unwrap_or_else(|| value.into()), name.into())
}
