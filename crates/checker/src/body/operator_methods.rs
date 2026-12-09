//! Finding the method behind an operator on a struct, and recording its call (decision 0081,
//! roadmap 3.34).
//!
//! Python names a method for every operator, a *dunder* method: `__add__` for `+`, `__radd__`
//! for `+` with the struct on the right, `__iadd__` for `+=`, `__lt__` for `<`. A struct may
//! define one of them once for each type of its other operand, and the method is chosen here,
//! by that operand's type, before the program runs: nothing of Python's `NotImplemented`
//! protocol is left for the program to do. The choice follows decision 0067, which chooses
//! among a library function's overloads the same way.
//!
//! The `struct_operators` module turns each operator form into such a call.

use super::{Body, calls::Arguments, exclusive::Passed, relations};
use crate::embed::{self, Own};
use syntax::{NodeId, Operator};
use types::{
    Call, Callee, Declaration, Float, Item, Key, Mode, Primitive, Signature, Type, TypeKind,
};

/// One operand of an operator: its expression and its type, already checked.
pub(super) type Operand<'db> = (NodeId, Type<'db>);

/// An operator method and its signature, with the class's type arguments in place.
pub(super) type Method<'db> = (Item<'db>, Signature<'db>);

/// The method Python calls for a binary operator and the reflected one it tries next:
/// `("__add__", "__radd__")` for `+`. `None` for an operator no struct defines, such as `and`.
pub(super) fn binary_dunders(operator: Operator) -> Option<(&'static str, &'static str)> {
    Some(match operator {
        Operator::Add => ("__add__", "__radd__"),
        Operator::Subtract => ("__sub__", "__rsub__"),
        Operator::Multiply => ("__mul__", "__rmul__"),
        Operator::MatrixMultiply => ("__matmul__", "__rmatmul__"),
        Operator::Divide => ("__truediv__", "__rtruediv__"),
        Operator::FloorDivide => ("__floordiv__", "__rfloordiv__"),
        Operator::Modulo => ("__mod__", "__rmod__"),
        Operator::Power => ("__pow__", "__rpow__"),
        Operator::LeftShift => ("__lshift__", "__rlshift__"),
        Operator::RightShift => ("__rshift__", "__rrshift__"),
        Operator::BitOr => ("__or__", "__ror__"),
        Operator::BitXor => ("__xor__", "__rxor__"),
        Operator::BitAnd => ("__and__", "__rand__"),
        _ => return None,
    })
}

/// The method Python calls for a comparison and the reflected one it tries next: `a < b`
/// calls `a.__lt__(b)`, or else `b.__gt__(a)`. `None` for `is` and `in`, which are not
/// operator methods here.
pub(super) fn comparison_dunders(operator: Operator) -> Option<(&'static str, &'static str)> {
    Some(match operator {
        Operator::Equal => ("__eq__", "__eq__"),
        Operator::NotEqual => ("__ne__", "__ne__"),
        Operator::Less => ("__lt__", "__gt__"),
        Operator::LessEqual => ("__le__", "__ge__"),
        Operator::Greater => ("__gt__", "__lt__"),
        Operator::GreaterEqual => ("__ge__", "__le__"),
        _ => return None,
    })
}

/// The method Python calls for a unary operator: `__neg__` for `-x`. `None` for `not`, which
/// asks for a truth value, not an operator method.
pub(super) fn unary_dunder(operator: Operator) -> Option<&'static str> {
    match operator {
        Operator::Negate => Some("__neg__"),
        Operator::Plus => Some("__pos__"),
        Operator::Invert => Some("__invert__"),
        _ => None,
    }
}

/// How near a number type is to a number literal, for choosing among operator methods
/// (decision 0067, point 4): an integer type first, then `f64`, then another float, then a
/// complex type; anything else last.
fn literal_rank(kind: &TypeKind<'_>) -> u8 {
    match kind {
        TypeKind::Primitive(Primitive::Integer(_)) => 0,
        TypeKind::Primitive(Primitive::Float(Float::F64)) => 1,
        TypeKind::Primitive(Primitive::Float(_)) => 2,
        TypeKind::Primitive(Primitive::Complex(_)) => 3,
        _ => u8::MAX,
    }
}

impl<'db> Body<'db> {
    /// Whether `ty` is a struct, the kind of type that defines operators. `pathlib.Path` is
    /// left out: the compiler builds its `/`, `==` and `<` in (the `paths` module), so they
    /// keep their own rules.
    pub(super) fn defines_operators(&self, ty: Type<'db>) -> bool {
        matches!(ty.kind(self.db), TypeKind::Struct(_)) && !self.is_path(ty)
    }

    /// Every method named `name` the class of `ty` defines, in source order, each with the
    /// class's type arguments in its signature: one for each type of other operand (decision
    /// 0081). Empty for a type that is not a struct.
    pub(super) fn operator_methods(&self, ty: Type<'db>, name: &str) -> Vec<Method<'db>> {
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return Vec::new();
        };
        embed::own_methods(self.db, self.lowerer.package, nominal, name)
            .into_iter()
            .filter_map(|own| {
                let Own::Method {
                    item,
                    parameters,
                    arguments,
                } = own
                else {
                    return None;
                };
                let Declaration::Function(signature) = &self.db.declaration(item).declaration
                else {
                    return None;
                };
                let signature = relations::substitute_signature(
                    self.db,
                    signature,
                    nominal.file,
                    &parameters,
                    &arguments,
                );
                Some((item, signature))
            })
            .collect()
    }

    /// The method `name` of the class of `ty` that takes `operand` as its other operand, or
    /// `None` when the class defines none that does.
    ///
    /// A method whose parameter takes the operand's type as it is wins. Otherwise a number
    /// literal goes to the nearest number type a method takes: an integer type, then `f64`,
    /// then another float, then a complex type (decision 0067, point 4), so `a + 1` with an
    /// `__add__` for `f64` and one for `complex128` adds an `f64`. A class has no two methods
    /// for one operand type (the `method_overloads` check), so the first that fits is the
    /// only one.
    pub(super) fn operator_method(
        &mut self,
        ty: Type<'db>,
        name: &str,
        operand: Operand<'db>,
    ) -> Option<Method<'db>> {
        let mut methods = self.operator_methods(ty, name);
        let exact = methods.iter().position(|(_, signature)| {
            matches!(signature.parameters.as_slice(), [_, parameter]
                if relations::compatible(self.db, parameter.ty, operand.1))
        });
        if let Some(position) = exact {
            return Some(methods.swap_remove(position));
        }
        if !self.is_number_literal(operand.0) {
            return None;
        }
        methods.sort_by_key(|(_, signature)| match signature.parameters.as_slice() {
            [_, parameter] => literal_rank(parameter.ty.kind(self.db)),
            _ => u8::MAX,
        });
        let position = methods
            .iter()
            .position(|(_, signature)| self.takes_literal(signature, operand))?;
        Some(methods.swap_remove(position))
    }

    /// Whether the operator method with `signature` takes the number literal `operand`: its
    /// one parameter after `self` is a number type that can hold the literal, as an argument's
    /// parameter can. The literal is given that type when it does, and keeps its own when it
    /// does not.
    fn takes_literal(&mut self, signature: &Signature<'db>, operand: Operand<'db>) -> bool {
        let [_, parameter] = signature.parameters.as_slice() else {
            return false;
        };
        let (TypeKind::Primitive(own), TypeKind::Primitive(wanted)) =
            (operand.1.kind(self.db), parameter.ty.kind(self.db))
        else {
            return false;
        };
        // An integer literal may become any number, a float literal a float or a complex
        // number, and an imaginary one only a complex number.
        let widens = matches!(
            (own, wanted),
            (
                Primitive::Integer(_),
                Primitive::Integer(_) | Primitive::Float(_) | Primitive::Complex(_)
            ) | (
                Primitive::Float(_),
                Primitive::Float(_) | Primitive::Complex(_)
            ) | (Primitive::Complex(_), Primitive::Complex(_))
        );
        if !widens {
            return false;
        }
        if self.expression(operand.0, Some(parameter.ty)) == parameter.ty {
            return true;
        }
        // The literal's value does not fit: it keeps the type it had.
        self.expression(operand.0, Some(operand.1));
        false
    }

    /// What the operator method with `signature` gives: its return type, or the value of a
    /// `Raises[T, E]`.
    pub(super) fn operator_value(&self, signature: &Signature<'db>) -> Type<'db> {
        match signature.returns.kind(self.db) {
            TypeKind::Fallible { value, .. } => *value,
            _ => signature.returns,
        }
    }

    /// Records the operator at `node` as a call of `method`, named `name`, with `operands` as
    /// its arguments, the receiver first, and returns the value it gives. `modes` is how the
    /// method must take them: read-only borrows, except that an in-place method changes its
    /// receiver. A method that takes them another way, has type parameters of its own, or has
    /// the wrong number of parameters is reported and gives an unknown type. The errors of a
    /// method that returns `Raises[T, E]` must be handled as a call's are.
    ///
    /// The operands were checked without their parameters' types, so only the call is
    /// recorded here; the caller has checked that each parameter takes its operand.
    pub(super) fn operator_call(
        &mut self,
        node: NodeId,
        name: &str,
        (item, signature): Method<'db>,
        operands: &[Operand<'db>],
        modes: &[Mode],
    ) -> Type<'db> {
        if signature.parameters.len() != operands.len() {
            let message = match operands.len() {
                1 => format!("`{name}` takes `self` and nothing else"),
                _ => format!("`{name}` takes `self` and one other operand"),
            };
            return self.lowerer.error(node, &message, "wrong parameters", None);
        }
        let taken: Vec<Mode> = signature
            .parameters
            .iter()
            .map(|parameter| parameter.mode)
            .collect();
        if !signature.type_parameters.is_empty() || taken != modes {
            let message = format!("this form of `{name}` is not built yet");
            let hint = if modes.first() == Some(&Mode::InOut) {
                "an in-place operator method takes `self: InOut[Self]` and reads its other \
                 operand; it has no type parameters of its own"
            } else {
                "an operator method reads `self` and its other operand, the default for a \
                 parameter; it has no type parameters of its own"
            };
            return self
                .lowerer
                .error(node, &message, "not built yet", Some(hint));
        }
        self.typed.calls.insert(
            Key(node),
            Call {
                callee: Callee::Method(item),
                type_arguments: Vec::new(),
                arguments: operands.iter().map(|&(node, _)| Some(Key(node))).collect(),
            },
        );
        let passed: Vec<Passed<'db>> = operands
            .iter()
            .zip(modes)
            .map(|(&(node, ty), &mode)| Passed { node, mode, ty })
            .collect();
        // No operand moves, and the statement has already marked an in-place target changed,
        // so only the overlap check of a call is left: `a += a` reads what it changes.
        self.overlapping(&passed);
        self.fallible_at(node, signature.returns, &format!("`{name}` can fail with"));
        self.operator_value(&signature)
    }

    /// Reports the call `node` of the operator method `name` by its name, `a.__add__(b)`, on
    /// a class that defines it for more than one operand type: choosing among them by a
    /// written call's argument is not built yet, and the operator does it.
    pub(super) fn overloaded_operator_call(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        self.untyped(arguments);
        let message = format!(
            "calling `{name}` by name is not built yet for a class that defines it more than once"
        );
        let hint = "write the operator instead, which picks the method by its operand's type";
        self.lowerer
            .error(node, &message, "not built yet", Some(hint))
    }

    /// Reports `left symbol right` with no method to compute it, naming the method looked for
    /// on each side that is a struct. `verb` is `combine` for arithmetic and `compare` for a
    /// comparison.
    pub(super) fn no_operator_method(
        &mut self,
        node: NodeId,
        (symbol, verb): (&str, &str),
        (left, right): (Type<'db>, Type<'db>),
        (forward, reflected): (&str, &str),
    ) -> Type<'db> {
        let structs = (self.defines_operators(left), self.defines_operators(right));
        let (left, right) = (self.show(left), self.show(right));
        let message = format!("`{symbol}` cannot {verb} `{left}` and `{right}`");
        let mut looked = Vec::new();
        if structs.0 {
            looked.push(format!(
                "`{left}` defines no `{forward}` that takes `{right}`"
            ));
        }
        if structs.1 {
            looked.push(format!(
                "`{right}` defines no `{reflected}` that takes `{left}`"
            ));
        }
        looked.dedup();
        let hint = looked.join(", and ");
        self.lowerer
            .error(node, &message, "no such operation", Some(&hint))
    }
}
