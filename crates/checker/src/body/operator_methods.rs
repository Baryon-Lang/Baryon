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
use syntax::{NodeId, Operator, SyntaxKind};
use types::{
    Call, Callee, Declaration, Item, Key, Mode, Parameter, Primitive, Signature, Type, TypeKind,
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

impl<'db> Body<'db> {
    /// Whether `ty` is a struct, the kind of type that defines operators. `pathlib.Path` is
    /// left out: the compiler builds its `/`, `==` and `<` in (the `paths` module), so they
    /// keep their own rules.
    pub(super) fn defines_operators(&self, ty: Type<'db>) -> bool {
        matches!(ty.kind(self.db), TypeKind::Struct(_)) && !self.is_path(ty)
    }

    /// Whether an operator on a value of type `ty` is a call of a method: a struct's own, or
    /// one listed by the trait that bounds a type parameter (decision 0081, point 7).
    pub(super) fn has_operators(&self, ty: Type<'db>) -> bool {
        self.defines_operators(ty) || matches!(self.trait_of(ty), Some(Trait::User(_)))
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
    /// fits last. A tuple or list written out is taken whole, at its own type:
    /// its literals are not converted, since the operand is not checked again as an argument
    /// is. Two methods that fit equally well, such as one taking `A | B` and one taking `A`, are
    /// reported as an ambiguous operator, and the first of them is returned so the operator gets
    /// no second error.
    pub(super) fn operator_method(
        &mut self,
        ty: Type<'db>,
        name: &str,
        operand: Operand<'db>,
    ) -> Option<Method<'db>> {
        let methods = self.operator_methods(ty, name);
        let mut given = self.given_as(operand.0, operand.1);
        given.parts.clear();
        let mut fitting: Vec<(u8, usize)> = methods
            .iter()
            .enumerate()
            .filter_map(
                |(index, (item, signature))| match signature.parameters.as_slice() {
                    [_, parameter] => self
                        .parameter_ranks(*item, 1, parameter.ty, &given)
                        .and_then(|ranks| ranks.into_iter().max())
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
                // An operand with an error of its own fits every method: that error is enough.
                if !matches!(operand.1.kind(self.db), TypeKind::Unknown) {
                    self.ambiguous_operator(operand.0, name, ty, &methods, &tied);
                }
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
        let mut hint = format!("the overloads are {}", shown.join(", "));
        // `3 * u.arcmin + angle`: the methods for a quantity on the left differ in its unit, which
        // the result keeps, and none is for this one.
        let on_the_left = name.starts_with("__r") && name != "__rshift__";
        let quantity = tied.iter().any(|&index| {
            matches!(methods[index].1.parameters.as_slice(), [_, parameter]
                if matches!(parameter.ty.kind(self.db), TypeKind::Quantity { .. }))
        });
        if on_the_left && quantity {
            let shown = self.show(ty);
            hint = format!(
                "the result keeps the unit on the left, and `{shown}` has no form in this one: \
                 write the `{shown}` first, `a + q` for `q + a`, or convert the quantity with \
                 `.to(...)`"
            );
        }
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
    /// its arguments, the receiver first, and returns the value it gives. Each operand is
    /// passed in the mode the method declares, as an argument is (decision 0081, point 5): read
    /// by default, moved for `Owned`, changed for `InOut`. A method with the wrong number of
    /// parameters is reported and gives an unknown type. The errors of a method that returns
    /// `Raises[T, E]` must be handled as a call's are.
    ///
    /// The operands were checked without their parameters' types, and are not checked again,
    /// so a move inside one counts once; the caller has checked that each parameter takes its
    /// operand. The type arguments of a method with type parameters of its own come from them.
    pub(super) fn operator_call(
        &mut self,
        node: NodeId,
        name: &str,
        (item, signature): Method<'db>,
        operands: &[Operand<'db>],
    ) -> Type<'db> {
        if signature.parameters.len() != operands.len() {
            let message = match operands.len() {
                1 => format!("`{name}` takes `self` and nothing else"),
                _ => format!("`{name}` takes `self` and one other operand"),
            };
            return self.lowerer.error(node, &message, "wrong parameters", None);
        }
        let (returns, type_arguments) = self.operand_types(node, name, &signature, operands);
        self.typed.calls.insert(
            Key(node),
            Call {
                callee: Callee::Method(item),
                type_arguments,
                arguments: operands.iter().map(|&(node, _)| Some(Key(node))).collect(),
            },
        );
        let passed: Vec<Passed<'db>> = operands
            .iter()
            .zip(&signature.parameters)
            .map(|(&(node, ty), parameter)| Passed {
                node,
                mode: parameter.mode,
                ty,
            })
            .collect();
        // Where only an in-place target changes, the statement has already marked it changed,
        // and where every operand is read nothing is: only the overlap check of a call is left,
        // since `a += a` reads what it changes.
        let in_place =
            self.tree.kind(node) == SyntaxKind::AugmentedAssign && name.starts_with("__i");
        // The target `x[i]` of a class is a new value or a copy, which no other operand can be
        // part of.
        let target = operands[0].0;
        if in_place && (self.is_class_item(target) || self.is_class_element(target)) {
            self.pass(&passed[1..]);
            self.fallible_at(node, returns, &format!("`{name}` can fail with"));
            return returns;
        }
        let mut taken = passed.iter().skip(usize::from(in_place));
        if taken.all(|operand| operand.mode == Mode::Borrow) {
            self.overlapping(&passed);
        } else {
            self.pass_marked(&passed, in_place);
        }
        self.fallible_at(node, returns, &format!("`{name}` can fail with"));
        match returns.kind(self.db) {
            TypeKind::Fallible { value, .. } => *value,
            _ => returns,
        }
    }

    /// The return type of the operator method `name` with `signature`, called at `node` with
    /// `operands`, and the type arguments of the call: those of the method's own type
    /// parameters, found from its other operand, and first, for a trait's method, the type that
    /// has the trait. An `InOut` operand is checked as an `InOut` argument is.
    fn operand_types(
        &mut self,
        node: NodeId,
        name: &str,
        signature: &Signature<'db>,
        operands: &[Operand<'db>],
    ) -> (Type<'db>, Vec<Type<'db>>) {
        let mut type_arguments = self.trait_instance(operands);
        let others = operands.get(1..).unwrap_or_default();
        let parameters = signature.parameters.get(1..).unwrap_or_default();
        if signature.type_parameters.is_empty() {
            for (&(operand, ty), parameter) in others.iter().zip(parameters) {
                if parameter.mode == Mode::InOut {
                    let changed = self.narrowed_local(operand).map_or(ty, |(_, ty)| ty);
                    self.in_out_argument(operand, parameter, changed);
                }
            }
            return (signature.returns, type_arguments);
        }
        let nodes: Vec<NodeId> = others.iter().map(|&(operand, _)| operand).collect();
        let pairs: Vec<(NodeId, usize)> = nodes.iter().copied().zip(0..).collect();
        self.checked_early.extend(others.iter().copied());
        let (returns, _, found) = self.generic_call(node, name, signature, parameters, &pairs);
        self.forget_early(&nodes);
        type_arguments.extend(found);
        (returns, type_arguments)
    }

    /// Records the item access at `node`, such as `x[i]`, as [`operator_call`](Self::operator_call)
    /// does, for a `method` that only reads its operands: a place such as `x[i]` may be read
    /// more than once in one statement, so no operand may be taken over. Any other form of the
    /// method is reported and gives an unknown type.
    pub(super) fn reading_call(
        &mut self,
        node: NodeId,
        name: &str,
        method: Method<'db>,
        operands: &[Operand<'db>],
    ) -> Type<'db> {
        let signature = &method.1;
        let reads = |parameter: &Parameter<'db>| parameter.mode == Mode::Borrow;
        if signature.parameters.len() == operands.len()
            && !(signature.type_parameters.is_empty() && signature.parameters.iter().all(reads))
        {
            let message = format!("this form of `{name}` is not built yet");
            let hint = "it reads `self` and its other operand, the default for a parameter; it \
                        has no type parameters of its own";
            return self
                .lowerer
                .error(node, &message, "not built yet", Some(hint));
        }
        self.operator_call(node, name, method, operands)
    }

    /// Reports `left symbol right` with no method to compute it, naming the method looked for
    /// on each side that is a struct. `verb` is `combine` for arithmetic and `compare` for a
    /// comparison.
    pub(super) fn no_operator_method(
        &mut self,
        node: NodeId,
        (symbol, verb): (&str, &str),
        operands: (Operand<'db>, Operand<'db>),
        (forward, reflected): (&str, &str),
    ) -> Type<'db> {
        let (left, right) = (operands.0.1, operands.1.1);
        let message = format!(
            "`{symbol}` cannot {verb} `{}` and `{}`",
            self.show(left),
            self.show(right)
        );
        let mut looked = Vec::new();
        if self.has_operators(left) {
            looked.push(self.lacks_method(left, forward, Some(right)));
        }
        if self.has_operators(right) {
            looked.push(self.lacks_method(right, reflected, Some(left)));
        }
        looked.dedup();
        let hint = self
            .json_operand(operands.0, operands.1)
            .or_else(|| {
                self.unitless_note(left, right, verb == "compare")
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| looked.join(", and "));
        self.lowerer
            .error(node, &message, "no such operation", Some(&hint))
    }

    /// The sentence saying `ty` has no method `name`, or none that takes `operand`: "`V`
    /// defines no `__add__` that takes `str`", or for a type parameter "`Ring`, the bound of
    /// `T`, lists no `__add__` that takes `str`".
    pub(super) fn lacks_method(
        &self,
        ty: Type<'db>,
        name: &str,
        operand: Option<Type<'db>>,
    ) -> String {
        let takes = operand.map_or_else(String::new, |operand| {
            format!(" that takes `{}`", self.show(operand))
        });
        match self.trait_of(ty) {
            Some(Trait::User(bound)) => format!(
                "`{}`, the bound of `{}`, lists no `{name}`{takes}",
                bound.name(self.db),
                self.show(ty)
            ),
            _ => format!("`{}` defines no `{name}`{takes}", self.show(ty)),
        }
    }
}
