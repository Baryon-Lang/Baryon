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

use super::{Body, exclusive::Passed, relations};
use crate::embed::{self, Own};
use crate::traits::{self, Trait, UserTrait};
use syntax::{NodeId, Operator};
use types::{Call, Callee, Declaration, Item, Key, Mode, Primitive, Signature, Type, TypeKind};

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

impl<'db> Body<'db> {
    /// Whether `ty` is a struct, the kind of type that defines operators. `pathlib.Path` is
    /// left out: the compiler builds its `/`, `==` and `<` in (the `paths` module), so they
    /// keep their own rules.
    pub(super) fn defines_operators(&self, ty: Type<'db>) -> bool {
        matches!(ty.kind(self.db), TypeKind::Struct(_)) && !self.is_path(ty)
    }

    /// Every method named `name` the class of `ty` defines, in source order, each with the
    /// class's type arguments in its signature: one for each type of other operand (decision
    /// 0081). For a type parameter, the one its trait lists, with `ty` for `Self`. Empty for any
    /// other type.
    pub(super) fn operator_methods(&self, ty: Type<'db>, name: &str) -> Vec<Method<'db>> {
        if let Some(Trait::User(bound)) = self.trait_of(ty) {
            return self.trait_operator(ty, bound, name).into_iter().collect();
        }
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

    /// The method `name` that `bound`, the trait of the type parameter `ty`, or a trait it
    /// requires lists.
    fn trait_operator(&self, ty: Type<'db>, bound: UserTrait, name: &str) -> Option<Method<'db>> {
        let package = self.lowerer.package;
        let available = traits::closure(self.db, package, [bound]);
        let (owner, item) = traits::find_method(self.db, package, &available, name)?;
        let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
            return None;
        };
        let signature =
            relations::substitute_signature(self.db, signature, owner.file, &[owner.name], &[ty]);
        Some((item, signature))
    }

    /// The method `name` of the class of `ty` that takes `operand` as its other operand, or
    /// `None` when the class defines none that does.
    ///
    /// The methods are ranked as a call of an overloaded method ranks them (decision 0086
    /// point 2, roadmap 1.9.451): an operand of the parameter's type fits first; a number
    /// literal goes to the nearest number type, an integer type, then `f64`, then another
    /// float, then a complex type (decision 0067 point 4), so `a + 1` with an `__add__` for
    /// `f64` and one for `complex128` adds an `f64`; a parameter written with a type parameter
    /// fits last. Two methods that fit equally well, such as one taking `A | B` and one taking
    /// `A`, are reported as an ambiguous operator, and the first of them is returned so the
    /// operator gets no second error.
    pub(super) fn operator_method(
        &mut self,
        ty: Type<'db>,
        name: &str,
        operand: Operand<'db>,
    ) -> Option<Method<'db>> {
        let methods = self.operator_methods(ty, name);
        let given = self.given_as(operand.0, operand.1);
        let mut fitting: Vec<(u8, usize)> = methods
            .iter()
            .enumerate()
            .filter_map(
                |(index, (item, signature))| match signature.parameters.as_slice() {
                    [_, parameter] => self
                        .parameter_rank(*item, 1, parameter.ty, &given)
                        .map(|rank| (rank, index)),
                    _ => None,
                },
            )
            .collect();
        fitting.sort_unstable();
        while let Some(&(best, chosen)) = fitting.first() {
            let tied: Vec<usize> = fitting
                .iter()
                .take_while(|&&(rank, _)| rank == best)
                .map(|&(_, index)| index)
                .collect();
            if tied.len() > 1 {
                self.ambiguous_operator(operand.0, name, ty, &methods, &tied);
                return Some(methods[chosen].clone());
            }
            // A literal whose value does not fit the parameter's number type, such as `300`
            // for a `u8`, leaves that method to the next.
            if self.is_number_literal(operand.0)
                && self.number_parameter(&methods[chosen].1)
                && !self.takes_literal(&methods[chosen].1, operand)
            {
                fitting.remove(0);
                continue;
            }
            // A quantity in another unit of the parameter's kind is converted where it is
            // given, as an argument is (roadmap 1.9.452).
            if let [_, parameter] = methods[chosen].1.parameters.as_slice()
                && self.converts_to(parameter.ty, operand.1)
            {
                self.unit_expected(operand.0, parameter.ty, operand.1);
            }
            return Some(methods[chosen].clone());
        }
        None
    }

    /// Whether the operator method with `signature` takes a number type as its other operand.
    fn number_parameter(&self, signature: &Signature<'db>) -> bool {
        matches!(signature.parameters.as_slice(), [_, parameter]
            if matches!(parameter.ty.kind(self.db), TypeKind::Primitive(_)))
    }

    /// Reports `operand` as fitting the methods `tied`, of `methods` named `name` on `ty`,
    /// equally well, listing their headers.
    fn ambiguous_operator(
        &mut self,
        operand: NodeId,
        name: &str,
        ty: Type<'db>,
        methods: &[Method<'db>],
        tied: &[usize],
    ) {
        let message = format!(
            "this operand fits more than one `{name}` of `{}`",
            self.show(ty)
        );
        let shown: Vec<String> = tied
            .iter()
            .map(|&index| format!("`{}`", self.method_header(methods[index].0)))
            .collect();
        let hint = format!("the overloads are {}", shown.join(", "));
        self.lowerer
            .error(operand, &message, "ambiguous operator", Some(&hint));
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

    /// The type arguments of a call of a method of the type of the first of `operands`: for a
    /// type parameter, the parameter itself, since its trait's method is generic in the type
    /// that implements it and each instance finds that type's method; none for a struct.
    pub(super) fn trait_instance(&self, operands: &[Operand<'db>]) -> Vec<Type<'db>> {
        operands
            .first()
            .map(|&(_, ty)| ty)
            .filter(|&ty| self.trait_of(ty).is_some())
            .into_iter()
            .collect()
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
                type_arguments: self.trait_instance(operands),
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
