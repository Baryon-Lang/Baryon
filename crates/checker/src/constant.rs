//! Constant evaluation: computing the value of a `Final` constant, an array's rank or a
//! `Fixed` shape while compiling.
//!
//! A constant is built from number literals, other constants, those of `math` such as `math.pi`,
//! the arithmetic operators and `math.sqrt` (language reference, "Types", "Constants"). The
//! arithmetic follows the rules the program follows when it runs: `//` rounds toward negative
//! infinity and `%` takes the sign of the divisor, as in Python; `/` on two integers gives a float;
//! an integer and a float give a float; an integer power needs a non-negative exponent. Integers
//! are 64-bit, and a result that does not fit is an error rather than a wrapped number.

use crate::lower::Lowerer;
use crate::outline::{Kind, outline};
use database::Definition;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Declaration, Integer, Item, Primitive, TypeKind, Value};

/// Why an operation on two constants has no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    /// The result does not fit in an `i64`.
    Overflow,
    /// An integer divided by zero.
    DivisionByZero,
    /// An integer raised to a negative power.
    NegativeExponent,
    /// The operator is not arithmetic, such as `&` or `@`.
    NotArithmetic,
}

impl Lowerer<'_> {
    /// The value of a constant expression, or `None` after reporting why it has none. `None`
    /// without a new error when the expression refers to a constant that already failed.
    pub(crate) fn evaluate(&mut self, node: NodeId) -> Option<Value> {
        match self.tree.kind(node) {
            SyntaxKind::Integer => self.integer(node),
            SyntaxKind::Float => self.float(node),
            SyntaxKind::Name | SyntaxKind::Attribute => self.constant(node),
            SyntaxKind::UnaryOperation => {
                let operand = self.tree.child(node, Role::Value)?;
                // `-9223372036854775808` is `i64`'s smallest value, though its digits alone
                // do not fit (roadmap 1.9.156).
                if self.tree.node(node).operator() == Operator::Negate
                    && self.tree.kind(operand) == SyntaxKind::Integer
                    && self.magnitude(operand) == Some(i64::MIN.unsigned_abs())
                {
                    return Some(Value::Integer(i64::MIN));
                }
                let value = self.evaluate(operand)?;
                match self.tree.node(node).operator() {
                    Operator::Plus => Some(value),
                    Operator::Negate => {
                        let negated = negate(value);
                        if negated.is_none() {
                            self.overflow(node);
                        }
                        negated
                    }
                    _ => self.not_constant(node),
                }
            }
            SyntaxKind::BinaryOperation => {
                let left = self.tree.child(node, Role::Left)?;
                let right = self.tree.child(node, Role::Right)?;
                let left = self.evaluate(left)?;
                let right = self.evaluate(right)?;
                match combine(self.tree.node(node).operator(), left, right) {
                    Ok(value) => Some(value),
                    Err(Failure::Overflow) => self.overflow(node),
                    Err(Failure::DivisionByZero) => {
                        self.error(
                            node,
                            "division by zero in a constant",
                            "divides by zero",
                            None,
                        );
                        None
                    }
                    Err(Failure::NegativeExponent) => {
                        self.error(
                            node,
                            "an integer power needs an exponent of 0 or more",
                            "negative exponent",
                            Some("make the base a float for a fractional result: `2.0 ** -1`"),
                        );
                        None
                    }
                    Err(Failure::NotArithmetic) => self.not_constant(node),
                }
            }
            SyntaxKind::Call => self.read_number(node).or_else(|| self.square_root(node)),
            SyntaxKind::Missing => None,
            _ => self.not_constant(node),
        }
    }

    /// The value of the call `node` when it is `float` or `int` of a literal that writes a number,
    /// `float("inf")` (roadmap 1.7.121.6). `None`, without a report, for any other call.
    fn read_number(&self, node: NodeId) -> Option<Value> {
        let function = self.tree.child(node, Role::Function)?;
        let Definition::Builtin(name) = self.definition(function)? else {
            return None;
        };
        let target = Primitive::from_name(name)?;
        let arguments = self.tree.child(node, Role::Arguments)?;
        let mut arguments = self.tree.children_with(arguments, Role::Item);
        let (Some(argument), None) = (arguments.next(), arguments.next()) else {
            return None;
        };
        let text = crate::literals::text(self.tree, self.text, argument)?;
        crate::body::number_written(target, &text)
    }

    /// The value of the call `node` of `math.sqrt` with a constant: the one function of `math`
    /// with a single right answer on every machine, IEEE 754's nearest float, so the compiler
    /// and the program it builds agree to the last bit.
    fn square_root(&mut self, node: NodeId) -> Option<Value> {
        let function = self.tree.child(node, Role::Function)?;
        let arguments = self.tree.child(node, Role::Arguments)?;
        let mut arguments = self.tree.children_with(arguments, Role::Item);
        let (Some("sqrt"), Some(argument), None) = (
            self.member_of_math(function),
            arguments.next(),
            arguments.next(),
        ) else {
            return self.not_constant(node);
        };
        let value = self.evaluate(argument)?;
        Some(float(as_float(value).sqrt()))
    }

    /// The name of the member of `math` that `node` names, as `pi` or `math.pi`.
    fn member_of_math(&self, node: NodeId) -> Option<&str> {
        match self.definition(node)? {
            Definition::Standard {
                module: "math",
                member: Some(member),
            } => Some(member),
            _ => None,
        }
    }

    /// The value of a constant expression, or `None`, without reporting why it has none: for
    /// places where a non-constant is allowed, such as a tuple index.
    pub(crate) fn evaluate_quietly(&mut self, node: NodeId) -> Option<Value> {
        let reported = self.diagnostics.len();
        let value = self.evaluate(node);
        self.diagnostics.truncate(reported);
        value
    }

    /// The value of an integer literal such as `64`, `100_000` or `0xff`.
    fn integer(&mut self, node: NodeId) -> Option<Value> {
        if let Some(value) = self
            .magnitude(node)
            .and_then(|value| i64::try_from(value).ok())
        {
            return Some(Value::Integer(value));
        }
        self.error(
            node,
            "this integer does not fit in `i64`",
            "too large",
            Some("integers are 64-bit, from -2^63 to 2^63 - 1"),
        );
        None
    }

    /// The value of the integer literal `node` as written, without a sign, or `None` past
    /// `u64`.
    pub(crate) fn magnitude(&self, node: NodeId) -> Option<u64> {
        let lowered = self
            .tree
            .text(node, self.text)
            .replace('_', "")
            .to_ascii_lowercase();
        let (radix, digits) = [("0x", 16), ("0o", 8), ("0b", 2)]
            .into_iter()
            .find_map(|(prefix, radix)| lowered.strip_prefix(prefix).map(|rest| (radix, rest)))
            .unwrap_or((10, lowered.as_str()));
        u64::from_str_radix(digits, radix).ok()
    }

    /// The value of a float literal such as `0.1` or `6.37e6`.
    fn float(&mut self, node: NodeId) -> Option<Value> {
        let written = self.tree.text(node, self.text).replace('_', "");
        match written.parse::<f64>() {
            Ok(value) => Some(Value::Float(value.to_bits())),
            Err(_) => self.not_constant(node),
        }
    }

    /// The value of the constant a name refers to.
    fn constant(&mut self, node: NodeId) -> Option<Value> {
        if let Some(value) = self.member_of_math(node).and_then(of_math) {
            return Some(float(value));
        }
        let written = self.tree.text(node, self.text);
        let (file, name) = match self.definition(node) {
            None if self.is_read_from_value(node) => return self.not_constant(node),
            None => return None,
            Some(_) if self.refused_import(node) => return None,
            Some(&Definition::Item(file, name)) => (file, name),
            Some(_) => {
                let message = format!("`{written}` is not a constant");
                self.error(node, &message, "used in a constant expression", None);
                return None;
            }
        };
        let is_constant = outline(self.db, file)
            .get(name)
            .is_some_and(|entry| entry.kind == Kind::Constant);
        if !is_constant {
            let message = format!("`{written}` is not a constant");
            self.error(node, &message, "used in a constant expression", None);
            return None;
        }
        let item = Item::new(self.db, self.package, file, name);
        match self.db.declaration(item).declaration {
            // A unit or a quantity is not a plain number, though its value is stored as one
            // (roadmap 3.35.2).
            Declaration::Constant { ty, .. }
                if matches!(
                    ty.kind(self.db),
                    TypeKind::Unit(_) | TypeKind::Quantity { .. }
                ) =>
            {
                let message = format!("`{written}` has a unit, so it is not a plain number");
                self.error(
                    node,
                    &message,
                    "used in a constant expression",
                    Some("a constant expression with a unit is built with `*`, `/` and `**`"),
                );
                None
            }
            Declaration::Constant { ty, value: None } if ty.kind(self.db) != &TypeKind::Unknown => {
                let message = format!(
                    "`{written}` is a `{}`, so it is not a number",
                    ty.display(self.db)
                );
                self.unbuilt(node, &message, "used in a constant expression", None);
                None
            }
            Declaration::Constant { value, .. } => value,
            _ => None,
        }
    }

    /// Whether `node` is `value.name` where the value is no module: a class, a constant or
    /// what one of them holds, `Side.LEFT.value`. The
    /// resolver has reported a name that a module lacks.
    fn is_read_from_value(&self, node: NodeId) -> bool {
        let Some(value) = self.tree.child(node, Role::Value) else {
            return false;
        };
        match self.definition(value) {
            Some(definition) => matches!(definition, Definition::Item(..)),
            None => match self.tree.kind(value) {
                SyntaxKind::Attribute => self.is_read_from_value(value),
                kind => kind != SyntaxKind::Name,
            },
        }
    }

    /// Reports an expression the compiler cannot compute.
    fn not_constant(&mut self, node: NodeId) -> Option<Value> {
        self.error(
            node,
            "the compiler cannot compute this value",
            "not a constant expression",
            Some(match self.tree.kind(node) {
                SyntaxKind::List
                | SyntaxKind::Dictionary
                | SyntaxKind::Set
                | SyntaxKind::Tuple
                | SyntaxKind::ListComprehension
                | SyntaxKind::DictionaryComprehension
                | SyntaxKind::SetComprehension => {
                    "a constant is a number, a `bool` or text; for a list, a tuple or a \
                     `dict`, \
                     write a function that gives it, such as `def words() -> list[str]:` with \
                     `return [\"a\", \"b\"]`, and call it where it is needed"
                }
                SyntaxKind::Call => {
                    "a constant is built from number literals, other constants, `math.pi` and the \
                     like, arithmetic and `math.sqrt`; for any other value, write a function that \
                     gives it, and call it where it is needed"
                }
                _ => {
                    "a constant is built from number literals, other constants, `math.pi` and the \
                     like, arithmetic and `math.sqrt`"
                }
            }),
        );
        None
    }

    /// Reports a result too large for an `i64`.
    fn overflow(&mut self, node: NodeId) -> Option<Value> {
        self.error(
            node,
            "this constant does not fit in `i64`",
            "overflows",
            Some("integers are 64-bit; use a float constant for larger numbers"),
        );
        None
    }
}

/// The value of the constant of `math` called `member`: Python's, the `f64` nearest it.
fn of_math(member: &str) -> Option<f64> {
    Some(match member {
        "pi" => std::f64::consts::PI,
        "e" => std::f64::consts::E,
        "tau" => std::f64::consts::TAU,
        "inf" => f64::INFINITY,
        "nan" => f64::NAN,
        _ => return None,
    })
}

/// `-value`, or `None` if it overflows, as `-i64::MIN` does.
pub(crate) fn negate(value: Value) -> Option<Value> {
    match value {
        Value::Integer(value) => value.checked_neg().map(Value::Integer),
        Value::Float(bits) => Some(float(-f64::from_bits(bits))),
    }
}

/// `left operator right`, with the language's arithmetic rules.
pub(crate) fn combine(operator: Operator, left: Value, right: Value) -> Result<Value, Failure> {
    match (left, right) {
        (Value::Integer(left), Value::Integer(right)) => integers(operator, left, right),
        _ => floats(operator, as_float(left), as_float(right)),
    }
}

/// An operation on two integers.
fn integers(operator: Operator, left: i64, right: i64) -> Result<Value, Failure> {
    let integer = |value: Option<i64>| value.map(Value::Integer).ok_or(Failure::Overflow);
    match operator {
        Operator::Add => integer(left.checked_add(right)),
        Operator::Subtract => integer(left.checked_sub(right)),
        Operator::Multiply => integer(left.checked_mul(right)),
        Operator::Divide | Operator::FloorDivide | Operator::Modulo if right == 0 => {
            Err(Failure::DivisionByZero)
        }
        Operator::Divide => Ok(float(to_float(left) / to_float(right))),
        Operator::FloorDivide => {
            let quotient = left.checked_div(right).ok_or(Failure::Overflow)?;
            let inexact = left % right != 0;
            integer(Some(
                quotient - i64::from(inexact && (left < 0) != (right < 0)),
            ))
        }
        // `MIN % -1` is 0, as in Python and in the built program, though `i64`'s remainder
        // overflows there: as an overflow it left a constant index unchecked that lowering
        // folds (roadmap 1.9.1189, Neon's issue #1639).
        Operator::Modulo => {
            let remainder = left.checked_rem(right).unwrap_or(0);
            let adjust = remainder != 0 && (remainder < 0) != (right < 0);
            integer(Some(if adjust { remainder + right } else { remainder }))
        }
        Operator::Power if right < 0 => Err(Failure::NegativeExponent),
        Operator::Power => {
            let exponent = u32::try_from(right).map_err(|_| Failure::Overflow)?;
            integer(left.checked_pow(exponent))
        }
        _ => Err(Failure::NotArithmetic),
    }
}

/// An operation on two floats, IEEE 754: dividing by zero gives an infinity or NaN.
fn floats(operator: Operator, left: f64, right: f64) -> Result<Value, Failure> {
    Ok(float(match operator {
        Operator::Add => left + right,
        Operator::Subtract => left - right,
        Operator::Multiply => left * right,
        Operator::Divide => left / right,
        Operator::FloorDivide => (left / right).floor(),
        Operator::Modulo => {
            let remainder = left % right;
            if remainder != 0.0 && (remainder < 0.0) != (right < 0.0) {
                remainder + right
            } else {
                remainder
            }
        }
        Operator::Power => left.powf(right),
        _ => return Err(Failure::NotArithmetic),
    }))
}

/// A float value.
fn float(value: f64) -> Value {
    Value::Float(value.to_bits())
}

/// A value as a float, converting an integer.
fn as_float(value: Value) -> f64 {
    match value {
        Value::Integer(value) => to_float(value),
        Value::Float(bits) => f64::from_bits(bits),
    }
}

/// The float nearest an integer, as Python's `float(n)` and the language's `f64(n)` give.
#[expect(
    clippy::cast_precision_loss,
    reason = "integers beyond 2^53 round to the nearest float, as the language specifies"
)]
pub(crate) fn to_float(value: i64) -> f64 {
    value as f64
}

/// Whether `number` fits in the integer type `integer`.
pub(crate) fn fits(integer: Integer, number: i64) -> bool {
    let bits = integer.bits();
    if integer.is_signed() {
        bits == 64 || (-(1_i64 << (bits - 1))..1_i64 << (bits - 1)).contains(&number)
    } else {
        number >= 0 && (bits == 64 || number < 1_i64 << bits)
    }
}

/// `number` rounded to the nearest `f32`, as an `f32` constant stores it.
#[expect(
    clippy::cast_possible_truncation,
    reason = "rounding to the nearest f32 is what an f32 constant means"
)]
pub(crate) fn round_to_f32(number: f64) -> f64 {
    f64::from(number as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn integer(operator: Operator, left: i64, right: i64) -> Result<Value, Failure> {
        combine(operator, Value::Integer(left), Value::Integer(right))
    }

    #[test]
    fn floor_division_and_modulo_follow_python() {
        assert_eq!(
            integer(Operator::FloorDivide, -7, 2),
            Ok(Value::Integer(-4))
        );
        assert_eq!(integer(Operator::Modulo, -7, 2), Ok(Value::Integer(1)));
        assert_eq!(integer(Operator::Modulo, 7, -2), Ok(Value::Integer(-1)));
        assert_eq!(integer(Operator::FloorDivide, 7, 2), Ok(Value::Integer(3)));
        assert_eq!(
            combine(Operator::Modulo, float(-7.0), Value::Integer(2)),
            Ok(float(1.0))
        );
    }

    #[test]
    fn integer_division_gives_a_float() {
        assert_eq!(integer(Operator::Divide, 8, 3), Ok(float(8.0 / 3.0)));
    }

    #[test]
    fn overflow_and_bad_operands_are_failures() {
        assert_eq!(
            integer(Operator::Multiply, i64::MAX, 2),
            Err(Failure::Overflow)
        );
        assert_eq!(
            integer(Operator::FloorDivide, i64::MIN, -1),
            Err(Failure::Overflow)
        );
        assert_eq!(
            integer(Operator::Modulo, 1, 0),
            Err(Failure::DivisionByZero)
        );
        assert_eq!(
            integer(Operator::Power, 2, -1),
            Err(Failure::NegativeExponent)
        );
        assert_eq!(integer(Operator::Power, 2, 10), Ok(Value::Integer(1024)));
        assert_eq!(integer(Operator::BitAnd, 2, 1), Err(Failure::NotArithmetic));
        assert_eq!(negate(Value::Integer(i64::MIN)), None);
    }

    #[test]
    fn a_float_divided_by_zero_is_infinite() {
        assert_eq!(
            combine(Operator::Divide, float(1.0), Value::Integer(0)),
            Ok(float(f64::INFINITY))
        );
    }

    #[test]
    fn integer_ranges() {
        assert!(fits(Integer::U8, 255));
        assert!(!fits(Integer::U8, 256));
        assert!(!fits(Integer::U8, -1));
        assert!(fits(Integer::I8, -128));
        assert!(!fits(Integer::I8, 128));
        assert!(fits(Integer::I64, i64::MIN));
        assert!(fits(Integer::U64, i64::MAX));
    }

    #[test]
    fn f32_constants_round() {
        assert_eq!(round_to_f32(0.1).to_bits(), f64::from(0.1_f32).to_bits());
    }
}
