//! 槽位的名称，对应 `visual/labels.ts`。

use super::{Slot, navigation::cell};
use crate::latex::model::Expression;

/// 槽位的中文名称，例如“分子”“第 1 行第 2 列”。
pub fn slot_label(slot: &Slot) -> String {
    if let Some((row, column)) = cell(&slot.role) {
        return format!("第 {} 行第 {} 列", row + 1, column + 1);
    }
    let function = matches!(slot.owner, Some(Expression::Function(_)));
    let name = match &*slot.role {
        "root" => "公式",
        "group" => "分组",
        "numerator" => "分子",
        "denominator" => "分母",
        "degree" => "根指数",
        "radicand" => "根式内容",
        "base" => "底数",
        "subscript" if function => "函数下标",
        "superscript" if function => "函数上标",
        "subscript" => "下标",
        "superscript" => "上标",
        "argument" => "函数参数",
        "lower" => "下限",
        "upper" => "上限",
        "body" => "运算内容",
        "content" => match slot.owner {
            Some(Expression::Fence(_)) => "括号内容",
            Some(Expression::Styled(_)) => "样式内容",
            _ => "重音内容",
        },
        "annotation" => "注释",
        _ => "文本内公式",
    };
    name.to_owned()
}
