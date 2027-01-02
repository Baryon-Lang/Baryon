//! `divmod(a, b)` and `pow(base, exp)`, two of Python's built-ins that are operators written as
//! calls, and `pow(base, exp, mod)`, a power of whole numbers modulo another (roadmap 1.7.72).
//!
//! `divmod(a, b)` is `(a // b, a % b)` and `pow(base, exp)` is `base ** exp`, so each takes the
//! numbers its operators take and gives their type. `pow` of three numbers is a call of
//! `pow_modulo` in the library's `<std>/math_modular.byn` (decision 0038).

use super::Body;
use super::calls::Arguments;
use syntax::{NodeId, Operator};
use types::{Call, Callee, Integer, Item, Key, Primitive, Type, TypeKind};

/// The parameters of `pow` in order, with Python's names.
const POWER: [&str; 3] = ["base", "exp", "mod"];

impl<'db> Body<'db> {
    /// The type of the call `node` of `divmod` or `pow` with `arguments`, or `None` when `name` is
    /// neither. The call is recorded for lowering with its arguments in the parameters' order.
    pub(super) fn number_builtin(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let hint = match name {
            "divmod" => "write `divmod(a, b)`",
            "pow" => "write `pow(base, exp)`, or `pow(base, exp, mod)` for whole numbers",
            _ => return None,
        };
        let Some(given) = self.number_arguments(name, arguments) else {
            self.untyped(arguments);
            let message = if name == "pow" {
                "`pow` takes two or three numbers"
            } else {
                "`divmod` takes two numbers"
            };
            return Some(
                self.lowerer
                    .error(node, message, "wrong arguments", Some(hint)),
            );
        };
        let (callee, ty) = match *given.as_slice() {
            [base, exponent, modulus] => self.power_modulo([base, exponent, modulus])?,
            [left, right] => (
                Callee::Builtin(name.to_owned()),
                self.operator_as_call(node, name, (left, right)),
            ),
            _ => return None,
        };
        self.typed.calls.insert(
            Key(node),
            Call {
                callee,
                type_arguments: Vec::new(),
                arguments: given.iter().map(|&argument| Some(Key(argument))).collect(),
            },
        );
        Some(ty)
    }

    /// The arguments of `divmod`, or of `pow` with its [`POWER`] names, in the parameters' order,
    /// or `None` when they are too few, too many, given twice or named otherwise.
    fn number_arguments(&self, name: &str, arguments: &Arguments) -> Option<Vec<NodeId>> {
        let names: &[&str] = if name == "pow" { &POWER } else { &[] };
        let most = names.len().max(2);
        let mut slots: Vec<Option<NodeId>> =
            arguments.positional.iter().copied().map(Some).collect();
        slots.resize(slots.len().max(most), None);
        for &(keyword, value) in &arguments.keywords {
            let written = self.tree.text(keyword, self.text);
            let position = names.iter().position(|&parameter| parameter == written)?;
            if slots[position].replace(value).is_some() {
                return None;
            }
        }
        if names.len() == 3 && slots[2].is_none() {
            slots.pop();
        }
        let given: Option<Vec<NodeId>> = slots.into_iter().collect();
        given.filter(|given| given.len() <= most)
    }

    /// The type of `divmod(left, right)` or `pow(left, right)`: what the operators give for the
    /// same operands. Anything but numbers is reported, with the operators to write for a value
    /// that has them, such as an array.
    fn operator_as_call(
        &mut self,
        node: NodeId,
        name: &str,
        (left, right): (NodeId, NodeId),
    ) -> Type<'db> {
        let types = self.operands((left, right), None);
        let sides = ((left, types.0), (right, types.1));
        if let Some(ty) = self.quantity_operator_as_call(node, name, sides) {
            let array = self.unit_view(types.0).1.is_some() || self.unit_view(types.1).1.is_some();
            if name == "pow" && array {
                let message = "`pow` takes numbers, not arrays of quantities";
                let hint = "write `a ** b`";
                return self.lowerer.unbuilt(node, message, "an array", Some(hint));
            }
            return ty;
        }
        let mut valid = true;
        for (argument, ty) in [(left, types.0), (right, types.1)] {
            valid &= !self.maybe_none(argument, ty) && self.is_plain_number(name, argument, ty);
        }
        if !valid {
            return self.lowerer.unknown();
        }
        if name == "pow" {
            return self.combine(node, Operator::Power, types.0, types.1);
        }
        let quotient = self.combine(node, Operator::FloorDivide, types.0, types.1);
        if matches!(quotient.kind(self.db), TypeKind::Unknown) {
            return quotient;
        }
        Type::new(self.db, TypeKind::Tuple(vec![quotient, quotient]))
    }

    /// Whether `ty`, the type of `argument`, is a number or a type parameter's value, whose bound
    /// the operator then checks. Anything else is reported, but a type that is already an error.
    fn is_plain_number(&mut self, name: &str, argument: NodeId, ty: Type<'db>) -> bool {
        let operators = match ty.kind(self.db) {
            TypeKind::Primitive(_) | TypeKind::Parameter { .. } => return true,
            TypeKind::Unknown => return false,
            TypeKind::Array { .. }
            | TypeKind::Fixed { .. }
            | TypeKind::Quantity { .. }
            | TypeKind::Struct(_) => true,
            _ => false,
        };
        let message = format!("`{name}` takes numbers, found `{}`", self.show(ty));
        let hint = match name {
            _ if !operators => None,
            "pow" => Some("write `a ** b`"),
            _ => Some("write `a // b` and `a % b`"),
        };
        self.lowerer.error(argument, &message, "not a number", hint);
        false
    }

    /// The function and the type of `pow(base, exponent, modulus)`, `values` in that order. Each
    /// must be a whole number that an `int` holds, as Python's must be `int`s; the result is an
    /// `int`. `None` when the library's file is missing, which the driver never leaves out.
    fn power_modulo(&mut self, values: [NodeId; 3]) -> Option<(Callee<'db>, Type<'db>)> {
        let (file, name) = self.library_function("math_modular", "pow_modulo")?;
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        let mut valid = true;
        for value in values {
            let ty = self.expression(value, self.is_number_literal(value).then_some(int));
            if self.maybe_none(value, ty) {
                valid = false;
                continue;
            }
            valid &= match ty.kind(self.db) {
                TypeKind::Primitive(Primitive::Integer(integer)) if *integer != Integer::U64 => {
                    true
                }
                TypeKind::Unknown => false,
                _ => {
                    let message = format!(
                        "`pow` with a modulus takes whole numbers, found `{}`",
                        self.show(ty)
                    );
                    self.lowerer
                        .error(value, &message, "not an `int`", Some("pass an `int`"));
                    false
                }
            };
        }
        let callee = Callee::Function(Item::new(self.db, self.lowerer.package, file, name));
        let ty = if valid { int } else { self.lowerer.unknown() };
        Some((callee, ty))
    }
}
