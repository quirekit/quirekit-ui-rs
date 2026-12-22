//! 模板目录，对应 `templates/families`。

use super::{Group, MATRICES, Template, matrix_template};

type Row = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
);

fn rows(group: Group, rows: &'static [Row]) -> impl Iterator<Item = Template> {
    rows.iter()
        .map(move |(id, label, english, pattern, keywords)| {
            Template::new(id, label, english, group, pattern, keywords)
        })
}

pub fn all() -> Vec<Template> {
    let matrices = MATRICES.iter();
    let matrices = matrices.filter_map(|(name, ..)| matrix_template(name, 2, 2));
    basic()
        .chain(rows(Group::Calculus, DERIVATIVES))
        .chain(integrals())
        .chain(operators())
        .chain(rows(Group::Operators, SIDE_LIMITS))
        .chain(rows(Group::Calculus, LIMITS))
        .chain(rows(Group::Operators, EXTREMA))
        .chain(functions())
        .chain(accents())
        .chain(rows(Group::Accents, ANNOTATED))
        .chain(fences())
        .chain(matrices)
        .chain(sequences())
        .chain(rows(Group::Common, COMMON))
        .collect()
}

const BASIC: &[Row] = &[
    (
        "fraction",
        "分数",
        "Fraction",
        r"\frac{◊}{}",
        &["fraction", "分子", "分母"],
    ),
    (
        "square-root",
        "平方根",
        "Square root",
        r"\sqrt{◊}",
        &["root", "sqrt", "根式"],
    ),
    (
        "cube-root",
        "立方根",
        "Cube root",
        r"\sqrt[3]{◊}",
        &["root", "根式"],
    ),
    (
        "superscript",
        "上标",
        "Superscript",
        "{◊}^{}",
        &["power", "幂"],
    ),
    (
        "subscript",
        "下标",
        "Subscript",
        "{◊}_{}",
        &["subscript", "脚标"],
    ),
    (
        "square",
        "平方",
        "Square",
        "{◊}^{2}",
        &["square", "power", "二次方"],
    ),
    (
        "cube",
        "立方",
        "Cube",
        "{◊}^{3}",
        &["cube", "power", "三次方"],
    ),
    (
        "nth-root",
        "任意次根",
        "Nth root",
        r"\sqrt[]{◊}",
        &["root", "根指数", "开方"],
    ),
    (
        "subsuperscript",
        "上下标",
        "Subscript and superscript",
        "{◊}_{}^{}",
        &["幂", "脚标"],
    ),
    ("reciprocal", "倒数", "Reciprocal", r"\frac{1}{◊}", &[]),
];

fn basic() -> impl Iterator<Item = Template> {
    rows(Group::Basic, BASIC).map(|mut template| {
        template.scripts = match &*template.id {
            "superscript" => Some([None, Some("")]),
            "subscript" => Some([Some(""), None]),
            "square" => Some([None, Some("2")]),
            "cube" => Some([None, Some("3")]),
            "subsuperscript" => Some([Some(""), Some("")]),
            _ => None,
        };
        template.capture_previous = template.scripts.is_some();
        template.completes = matches!(&*template.id, "square" | "cube");
        template
    })
}

const DERIVATIVES: &[Row] = &[
    (
        "derivative",
        "导数",
        "Derivative",
        r"\frac{d{◊}}{dx}",
        &["微分", "derivative", "differential"],
    ),
    (
        "partial-derivative",
        "偏导数",
        "Partial derivative",
        r"\frac{\partial{◊}}{\partial x}",
        &["偏微分", "partial"],
    ),
    (
        "second-derivative",
        "二阶导数",
        "Second derivative",
        r"\frac{d^{2}{◊}}{dx^{2}}",
        &["导数", "differential"],
    ),
];

const INTEGRALS: [(&str, &str, &str, &str); 6] = [
    ("int", "integral", "积分", "Integral"),
    ("iint", "double-integral", "二重积分", "Double integral"),
    ("iiint", "triple-integral", "三重积分", "Triple integral"),
    ("oint", "contour-integral", "环路积分", "Contour integral"),
    ("oiint", "surface-integral", "曲面积分", "Surface integral"),
    (
        "oiiint",
        "volume-integral",
        "闭合体积分",
        "Closed volume integral",
    ),
];

fn integrals() -> impl Iterator<Item = Template> {
    INTEGRALS
        .into_iter()
        .flat_map(|(command, id, label, english)| {
            let new = |id: &str, label: &str, english: &str, limits, keywords: &[&'static str]| {
                let pattern = format!("\\{command}{limits}{{◊}}");
                Template::new(id, label, english, Group::Calculus, &pattern, keywords)
            };
            let (bounded, name) = match id {
                "integral" => ("definite-integral".into(), "定积分".into()),
                _ => (format!("bounded-{id}"), format!("{label}（上下限）")),
            };
            [
                new(id, label, english, "", &["积分", command, "integral", "∫"]),
                new(
                    &bounded,
                    &name,
                    &format!("Definite {english}"),
                    "_{}^{}",
                    &["定积分", "上下限", command, "integral", "∫"],
                ),
                new(
                    &format!("{id}-limits"),
                    &format!("{label}（上下限居中）"),
                    &format!("{english} with stacked limits"),
                    r"\limits_{}^{}",
                    &["积分", "上下限", "limits", command],
                ),
            ]
        })
}

const OPERATORS: [(&str, &str, &str, &str); 7] = [
    ("sum", "summation", "求和", "Summation"),
    ("prod", "product", "连乘", "Product"),
    ("coprod", "coproduct", "余积", "Coproduct"),
    ("bigcup", "big-union", "大型并集", "Big union"),
    ("bigcap", "big-intersection", "大型交集", "Big intersection"),
    ("bigvee", "big-disjunction", "大型逻辑或", "Big disjunction"),
    (
        "bigwedge",
        "big-conjunction",
        "大型逻辑与",
        "Big conjunction",
    ),
];

fn operators() -> impl Iterator<Item = Template> {
    OPERATORS
        .into_iter()
        .flat_map(|(command, id, label, english)| {
            let new = |id: &str, label: &str, english: &str, limits, keywords: &[&'static str]| {
                let pattern = format!("\\{command}{limits}{{◊}}");
                Template::new(id, label, english, Group::Operators, &pattern, keywords)
            };
            [
                new(
                    id,
                    label,
                    english,
                    "_{}^{}",
                    &["数列", command, "大型运算", "∑", "Σ"],
                ),
                new(
                    &format!("{id}-bare"),
                    &format!("{label}（无上下限）"),
                    &format!("{english} without limits"),
                    "",
                    &[command, "大型运算"],
                ),
            ]
        })
}

const SIDE_LIMITS: &[Row] = &[
    (
        "summation-side",
        "求和（侧置上下限）",
        "Summation with side limits",
        r"\sum\nolimits_{}^{}{◊}",
        &["sum", "求和"],
    ),
    (
        "product-side",
        "连乘（侧置上下限）",
        "Product with side limits",
        r"\prod\nolimits_{}^{}{◊}",
        &["prod", "连乘"],
    ),
];

const LIMITS: &[Row] = &[
    ("limit", "极限", "Limit", r"\lim_{}{◊}", &["lim", "limit"]),
    (
        "limit-zero",
        "趋于零的极限",
        "Limit at zero",
        r"\lim_{x\to0}{◊}",
        &["lim", "极限"],
    ),
];

const EXTREMA: &[Row] = &[
    (
        "maximum",
        "最大值",
        "Maximum",
        r"\max_{}{◊}",
        &["max", "极值"],
    ),
    (
        "minimum",
        "最小值",
        "Minimum",
        r"\min_{}{◊}",
        &["min", "极值"],
    ),
];

const FUNCTIONS: [(&str, &str, &str); 19] = [
    ("sin", "正弦", "Sine"),
    ("cos", "余弦", "Cosine"),
    ("tan", "正切", "Tangent"),
    ("cot", "余切", "Cotangent"),
    ("sec", "正割", "Secant"),
    ("csc", "余割", "Cosecant"),
    ("arcsin", "反正弦", "Arcsine"),
    ("arccos", "反余弦", "Arccosine"),
    ("arctan", "反正切", "Arctangent"),
    ("sinh", "双曲正弦", "Hyperbolic sine"),
    ("cosh", "双曲余弦", "Hyperbolic cosine"),
    ("tanh", "双曲正切", "Hyperbolic tangent"),
    ("coth", "双曲余切", "Hyperbolic cotangent"),
    ("sech", "双曲正割", "Hyperbolic secant"),
    ("csch", "双曲余割", "Hyperbolic cosecant"),
    ("log", "对数", "Logarithm"),
    ("ln", "自然对数", "Natural logarithm"),
    ("lg", "常用对数", "Common logarithm"),
    ("exp", "指数函数", "Exponential"),
];
/// 前几个是有逆函数写法的三角函数。
const TRIGONOMETRIC: usize = 6;

const FUNCTION_FORMS: &[Row] = &[
    (
        "function-sin-square",
        "正弦平方",
        "Sine squared",
        r"\sin^{2}{◊}",
        &["sin", "幂"],
    ),
    (
        "function-cos-square",
        "余弦平方",
        "Cosine squared",
        r"\cos^{2}{◊}",
        &["cos", "幂"],
    ),
    (
        "log-base",
        "任意底对数",
        "Logarithm with base",
        r"\log_{}{◊}",
        &["log", "对数", "base"],
    ),
];

fn functions() -> impl Iterator<Item = Template> {
    let plain = FUNCTIONS.into_iter().map(|(command, label, english)| {
        let (id, pattern) = (format!("function-{command}"), format!("\\{command}{{◊}}"));
        let keywords = [command, "函数", "function"];
        Template::new(&id, label, english, Group::Functions, &pattern, &keywords)
    });
    let inverse = FUNCTIONS.into_iter().take(TRIGONOMETRIC);
    let inverse = inverse.map(|(command, label, english)| {
        Template::new(
            &format!("function-{command}-inverse"),
            &format!("{label}逆函数"),
            &format!("Inverse {english}"),
            Group::Functions,
            &format!("\\{command}^{{-1}}{{◊}}"),
            &[command, "反函数", "inverse"],
        )
    });
    plain
        .chain(inverse)
        .chain(rows(Group::Functions, FUNCTION_FORMS))
}

const ACCENTS: [(&str, &str, &str); 19] = [
    ("hat", "帽子重音", "Hat"),
    ("widehat", "宽帽子重音", "Wide hat"),
    ("check", "倒帽重音", "Check"),
    ("grave", "抑音重音", "Grave"),
    ("acute", "锐音重音", "Acute"),
    ("tilde", "波浪重音", "Tilde"),
    ("widetilde", "宽波浪重音", "Wide tilde"),
    ("breve", "短音重音", "Breve"),
    ("bar", "短横重音", "Bar"),
    ("overline", "上横线", "Overline"),
    ("underline", "下划线", "Underline"),
    ("vec", "向量", "Vector"),
    ("overrightarrow", "右箭头重音", "Right arrow"),
    ("overleftarrow", "左箭头重音", "Left arrow"),
    ("overleftrightarrow", "双向箭头重音", "Bidirectional arrow"),
    ("dot", "一阶点导数", "Dot derivative"),
    ("ddot", "二阶点导数", "Double dot derivative"),
    ("overbrace", "上括弧", "Overbrace"),
    ("underbrace", "下括弧", "Underbrace"),
];

fn accents() -> impl Iterator<Item = Template> {
    ACCENTS.into_iter().map(|(command, label, english)| {
        let pattern = format!("\\{command}{{◊}}");
        let keywords = [command, "重音", "accent"];
        Template::new(command, label, english, Group::Accents, &pattern, &keywords)
    })
}

const ANNOTATED: &[Row] = &[
    (
        "annotated-overbrace",
        "带注释上括弧",
        "Annotated overbrace",
        r"\overbrace{◊}^{}",
        &["overbrace", "注释"],
    ),
    (
        "annotated-underbrace",
        "带注释下括弧",
        "Annotated underbrace",
        r"\underbrace{◊}_{}",
        &["underbrace", "注释"],
    ),
    (
        "overset",
        "上方注释",
        "Overset",
        r"\overset{}{◊}",
        &["overset", "注释"],
    ),
    (
        "underset",
        "下方注释",
        "Underset",
        r"\underset{}{◊}",
        &["underset", "注释"],
    ),
];

const FENCES: [(&str, &str, &str, &str, &str); 8] = [
    ("parentheses", "圆括号", "Parentheses", "(", ")"),
    ("brackets", "方括号", "Brackets", "[", "]"),
    ("braces", "花括号", "Braces", r"\{", r"\}"),
    ("absolute-value", "绝对值", "Absolute value", "|", "|"),
    ("norm", "范数", "Norm", r"\Vert", r"\Vert"),
    (
        "angle-brackets",
        "尖括号",
        "Angle brackets",
        r"\langle",
        r"\rangle",
    ),
    ("floor", "向下取整", "Floor", r"\lfloor", r"\rfloor"),
    ("ceiling", "向上取整", "Ceiling", r"\lceil", r"\rceil"),
];

fn fences() -> impl Iterator<Item = Template> {
    FENCES.into_iter().map(|(id, label, english, left, right)| {
        let pattern = format!("\\left{left}{{◊}}\\right{right}");
        let keywords = [id, "括号", "delimiter"];
        Template::new(id, label, english, Group::Delimiters, &pattern, &keywords)
    })
}

const SEQUENCES: &[Row] = &[
    (
        "arithmetic-sequence",
        "等差数列通项",
        "Arithmetic sequence",
        "a_n=a_1+(n-1){◊}",
        &["数列", "等差", "sequence", "progression"],
    ),
    (
        "geometric-sequence",
        "等比数列通项",
        "Geometric sequence",
        "a_n=a_1{◊}^{n-1}",
        &["数列", "等比", "sequence", "progression"],
    ),
    (
        "arithmetic-series",
        "等差数列求和",
        "Arithmetic series",
        r"S_n=\frac{n(a_1+a_n)}{2}◊",
        &["数列", "求和", "series"],
    ),
    (
        "geometric-series",
        "等比数列求和",
        "Geometric series",
        r"S_n=\frac{a_1(1-q^{n})}{1-q}◊",
        &["数列", "求和", "series"],
    ),
    (
        "sequence-sum",
        "数列求和",
        "Finite sequence sum",
        r"S_n=\sum_{k=1}^{n}{a_k}◊",
        &["数列", "求和", "sum", "series"],
    ),
    (
        "infinite-series",
        "无穷级数",
        "Infinite series",
        r"\sum_{n=1}^{\infty}{a_n}◊",
        &["数列", "级数", "series"],
    ),
    (
        "recurrence",
        "递推数列",
        "Recurrence relation",
        "a_{n+1}={◊}a_n+b",
        &["数列", "递推", "recurrence"],
    ),
    (
        "fibonacci",
        "斐波那契递推",
        "Fibonacci recurrence",
        "a_{n+2}=a_{n+1}+a_n◊",
        &["数列", "fibonacci"],
    ),
    (
        "sequence-limit",
        "数列极限",
        "Sequence limit",
        r"\lim_{n\to\infty}{a_n}◊",
        &["数列", "极限", "lim"],
    ),
    (
        "sequence-elements",
        "数列展开",
        "Sequence elements",
        r"a_1,a_2,\ldots,a_n◊",
        &["数列", "省略号", "sequence"],
    ),
];

fn sequences() -> impl Iterator<Item = Template> {
    rows(Group::Sequences, SEQUENCES).map(|mut template| {
        template.preview = match &*template.id {
            "arithmetic-sequence" => Some("a_n=a_1+(n-1)d"),
            "geometric-sequence" => Some("a_n=a_1q^{n-1}"),
            "recurrence" => Some("a_{n+1}=qa_n+b"),
            _ => None,
        };
        template
    })
}

const COMMON: &[Row] = &[
    (
        "quadratic-formula",
        "一元二次方程求根",
        "Quadratic formula",
        r"x=\frac{-b\pm\sqrt{b^{2}-4ac}}{2a}◊",
        &["代数", "求根"],
    ),
    (
        "binomial-square",
        "完全平方公式",
        "Binomial square",
        "(a+b)^{2}=a^{2}+2ab+b^{2}◊",
        &["代数"],
    ),
    (
        "difference-squares",
        "平方差公式",
        "Difference of squares",
        "a^{2}-b^{2}=(a+b)(a-b)◊",
        &["代数"],
    ),
    (
        "pythagorean",
        "勾股定理",
        "Pythagorean theorem",
        "a^{2}+b^{2}=c^{2}◊",
        &["几何"],
    ),
    (
        "circle-area",
        "圆的面积",
        "Circle area",
        r"S=\pi r^{2}◊",
        &["几何"],
    ),
    (
        "trigonometric-identity",
        "三角恒等式",
        "Trigonometric identity",
        r"\sin^{2}{x}+\cos^{2}{x}=1◊",
        &["三角", "函数"],
    ),
    (
        "integration-by-parts",
        "分部积分",
        "Integration by parts",
        r"\int{u}dv=uv-\int{v}du◊",
        &["积分", "calculus"],
    ),
    (
        "fundamental-calculus",
        "微积分基本定理",
        "Fundamental theorem of calculus",
        r"\int_{a}^{b}{f(x)}dx=F(b)-F(a)◊",
        &["积分", "calculus"],
    ),
    (
        "power-integral",
        "幂函数积分",
        "Power rule integral",
        r"\int{x^{n}}dx=\frac{x^{n+1}}{n+1}+C◊",
        &["积分", "calculus"],
    ),
    (
        "euler-identity",
        "欧拉公式",
        "Euler identity",
        r"e^{i\pi}+1=0◊",
        &["复数"],
    ),
    (
        "mean",
        "平均数",
        "Arithmetic mean",
        r"\bar{x}=\frac{1}{n}\sum_{i=1}^{n}{x_i}◊",
        &["统计", "平均值"],
    ),
    (
        "variance",
        "方差",
        "Variance",
        r"\sigma^{2}=\frac{1}{n}\sum_{i=1}^{n}{(x_i-\bar{x})^{2}}◊",
        &["统计"],
    ),
    (
        "normal-density",
        "正态分布密度",
        "Normal distribution density",
        r"f(x)=\frac{1}{\sigma\sqrt{2\pi}}e^{-\frac{(x-\mu)^{2}}{2\sigma^{2}}}◊",
        &["统计", "概率"],
    ),
    (
        "bayes",
        "贝叶斯公式",
        "Bayes theorem",
        r"P(A|B)=\frac{P(B|A)P(A)}{P(B)}◊",
        &["统计", "概率"],
    ),
    (
        "determinant-2x2",
        "二阶行列式",
        "Two by two determinant",
        r"\begin{vmatrix}a&b\\c&d\end{vmatrix}=ad-bc◊",
        &["矩阵", "行列式"],
    ),
    (
        "identity-matrix",
        "单位矩阵",
        "Identity matrix",
        r"I=\begin{bmatrix}1&0&0\\0&1&0\\0&0&1\end{bmatrix}◊",
        &["矩阵"],
    ),
    (
        "piecewise-example",
        "绝对值分段函数",
        "Absolute value piecewise",
        r"f(x)=\begin{cases}x&x\ge0\\-x&x<0\end{cases}◊",
        &["分段", "函数"],
    ),
    (
        "mass-energy",
        "质能关系",
        "Mass energy equivalence",
        "E=mc^{2}◊",
        &["物理"],
    ),
    (
        "newton",
        "牛顿第二定律",
        "Newton second law",
        "F=ma◊",
        &["物理"],
    ),
    ("ohm", "欧姆定律", "Ohm law", "U=IR◊", &["物理"]),
];
