//! The text form of a whole-array expression tree, and the full names of the operators it and
//! an rvalue write, such as `Add` and `Negate`.

use super::Writer;
use crate::{BinaryOperator, Elementwise, UnaryOperator};

impl Writer<'_> {
    /// A whole-array expression tree, written as nested operations.
    pub(super) fn elementwise(self, tree: &Elementwise<'_>) -> String {
        match tree {
            Elementwise::Leaf(operand) => self.operand(operand),
            Elementwise::Unary(operator, operand) => {
                format!("{}({})", unary_name(*operator), self.elementwise(operand))
            }
            Elementwise::Binary(operator, left, right) => format!(
                "{}({}, {})",
                binary_name(*operator),
                self.elementwise(left),
                self.elementwise(right)
            ),
            Elementwise::Fused(tree, _) => format!("fused({})", self.elementwise(tree)),
            Elementwise::Call(call) => {
                let arguments: Vec<String> = call
                    .arguments
                    .iter()
                    .map(|argument| self.elementwise(argument))
                    .collect();
                format!(
                    "each {}({})",
                    self.callee(&call.callee),
                    arguments.join(", ")
                )
            }
        }
    }
}

/// The full name of a one-operand operator.
pub(super) fn unary_name(operator: UnaryOperator) -> &'static str {
    match operator {
        UnaryOperator::Negate => "Negate",
        UnaryOperator::Not => "Not",
        UnaryOperator::BitNot => "BitNot",
    }
}

/// The full name of a two-operand operator.
pub(super) fn binary_name(operator: BinaryOperator) -> &'static str {
    match operator {
        BinaryOperator::Add => "Add",
        BinaryOperator::Subtract => "Subtract",
        BinaryOperator::Multiply => "Multiply",
        BinaryOperator::Divide => "Divide",
        BinaryOperator::FloorDivide => "FloorDivide",
        BinaryOperator::Remainder => "Remainder",
        BinaryOperator::Power => "Power",
        BinaryOperator::BitAnd => "BitAnd",
        BinaryOperator::BitOr => "BitOr",
        BinaryOperator::BitXor => "BitXor",
        BinaryOperator::ShiftLeft => "ShiftLeft",
        BinaryOperator::ShiftRight => "ShiftRight",
        BinaryOperator::Equal => "Equal",
        BinaryOperator::NotEqual => "NotEqual",
        BinaryOperator::Less => "Less",
        BinaryOperator::LessEqual => "LessEqual",
        BinaryOperator::Greater => "Greater",
        BinaryOperator::GreaterEqual => "GreaterEqual",
    }
}
