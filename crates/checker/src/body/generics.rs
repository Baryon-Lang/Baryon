//! Generics (language reference, "Types", "Generics" and "Traits"): inferring a generic call's
//! type arguments from its arguments, checking them against the type parameters' bounds, and
//! the operations a bound allows inside a generic body.
//!
//! A type argument is never written at a call, except on the class of a generic struct's method
//! called through it, `Bag[f64].empty()` (the `methods` module); each type parameter takes the type
//! of the first argument that fixes it, read left to right, number literals after the rest and
//! lambdas last, so that `largest(x, 0)` with `x: f32` makes the `0` an `f32`. The bounds are the
//! standard traits and the traits user code declares:
//!
//! | Trait | Satisfied by | Allows, inside a generic body |
//! | --- | --- | --- |
//! | `Number` | every number type | `+ - * / // % **`, `-x` and ordering with itself, and integer literals |
//! | `Float` | `f32`, `f64` | the same as `Number`, and float literals too |
//! | `VectorSpace` | `f64`, and `Fixed` and `Array` arrays of `f64` | `+` and `-` with itself, `-x`, `*` by an `f64` on either side, and reading `len(y)` and `y[i]` (card 60, in `states`) |
//! | `Copy` | copy types | copying |
//! | a user trait, `class Body(Protocol)` | structs that name it, or a trait that requires it, among their bases (decision 0031) | calling the methods it and the traits it requires list |

mod unification;

use super::Body;
use super::relations;
use crate::traits::{self, Trait, bound};
use database::File;
use syntax::{NodeId, Operator, SyntaxKind};
use types::{Float, Mode, Parameter, Primitive, Signature, Type, TypeKind, Value};

impl<'db> Body<'db> {
    /// Whether `ty` is a tuple that unpacks a pack of type parameters, as `tuple[*Ts]`: the
    /// only parameter type a left-out argument fixes, as the empty tuple.
    pub(super) fn is_pack(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Tuple(items) => items
                .iter()
                .any(|item| matches!(item.kind(self.db), TypeKind::Unpacked(_))),
            _ => false,
        }
    }

    /// The bound of `ty` when it is a type parameter.
    pub(super) fn trait_of(&self, ty: Type<'db>) -> Option<Trait> {
        match ty.kind(self.db) {
            TypeKind::Parameter { file, name } => {
                bound(self.db, self.lowerer.package, *file, *name)
            }
            _ => None,
        }
    }

    /// Reports each type argument in `bindings` that its type parameter's bound refuses, for the
    /// call `node` of `callee`, whose type parameters are `names`.
    fn unmet_bounds(
        &mut self,
        node: NodeId,
        callee: &str,
        names: &[(File, NodeId)],
        bindings: &[Option<Type<'db>>],
    ) {
        for (&(file, name), binding) in names.iter().zip(bindings) {
            let package = self.lowerer.package;
            let (Some(bound), Some(ty)) = (bound(self.db, package, file, name), *binding) else {
                continue;
            };
            if !traits::satisfies(self.db, package, bound, ty) {
                let parameter = self
                    .db
                    .parse(file)
                    .tree()
                    .text(name, file.source(self.db).text());
                let bound_name = bound.name(self.db);
                let message = format!(
                    "`{callee}` needs `{parameter}` to be a `{bound_name}`, found `{}`",
                    self.show(ty)
                );
                let hint = traits::unmet_bound(self.db, bound, ty);
                self.lowerer
                    .error(node, &message, "bound not satisfied", hint.as_deref());
            }
        }
    }

    /// A call to a generic function or constructor: infers the type arguments from the
    /// arguments, checks each argument against its parameter and each type argument against
    /// its bound, and returns the return type with the type arguments substituted, the type of
    /// each argument, and the type arguments. `arguments` pairs each argument node with the index of its
    /// parameter in `parameters`.
    pub(super) fn generic_call(
        &mut self,
        node: NodeId,
        callee: &str,
        signature: &Signature<'db>,
        parameters: &[Parameter<'db>],
        arguments: &[(NodeId, usize)],
    ) -> (Type<'db>, Vec<Type<'db>>, Vec<Type<'db>>) {
        let names: Vec<(File, NodeId)> = signature
            .type_parameters
            .iter()
            .filter_map(|ty| match ty.kind(self.db) {
                TypeKind::Parameter { file, name } => Some((*file, *name)),
                _ => None,
            })
            .collect();
        let mut bindings: Vec<Option<Type<'db>>> = vec![None; names.len()];
        // `args: tuple[*Ts] = ()` left out makes `Ts` empty before anything else can fix it,
        // so a callback that wants extra arguments is then the error (the decision 0026
        // amendment). Only such a pack: a left-out `k: T = T(1)` fixes nothing, and `T` comes
        // from the other arguments (roadmap 1.9.79).
        let empty = Type::new(self.db, TypeKind::Tuple(Vec::new()));
        for (index, parameter) in parameters.iter().enumerate() {
            if self.is_pack(parameter.ty) && arguments.iter().all(|&(_, given)| given != index) {
                self.unify(parameter.ty, empty, &names, &mut bindings);
            }
        }
        let mut found: Vec<Option<Type<'db>>> = vec![None; arguments.len()];
        // A lambda takes its parameters' types from the other arguments, so it comes last.
        for turn in 0..3 {
            for (slot, &(argument, index)) in arguments.iter().enumerate() {
                let own = match self.tree.kind(argument) {
                    SyntaxKind::Lambda => 2,
                    _ => i32::from(self.is_number_literal(argument)),
                };
                if own != turn {
                    continue;
                }
                let declared = parameters[index].ty;
                // A class named for `kind: type[S]` is what fixes `S`, so it is checked
                // against `type[...]` with `S` still open (record 0096).
                let expected = self
                    .instantiate(declared, &names, &bindings, false)
                    .or_else(|| {
                        crate::fields::is_class_type(self.db, declared)
                            .then(|| self.instantiate(declared, &names, &bindings, true))
                            .flatten()
                    })
                    .or_else(|| {
                        // What it gives may be what fixes the type parameter still open, the
                        // `U` of `Callable[[T], U]`.
                        (own == 2)
                            .then(|| self.instantiate(declared, &names, &bindings, true))
                            .flatten()
                    });
                let ty = self.expression(argument, expected);
                self.unify(declared, ty, &names, &mut bindings);
                found[slot] = Some(ty);
            }
        }
        // Only when nothing else fixes it does a `None` for a `T | None` make `T` the type
        // `None`, as `maybe(None)` does; `pick(None, 3)` takes `T` from the `3`.
        for (slot, &(_, index)) in arguments.iter().enumerate() {
            if let (TypeKind::Optional(declared), Some(ty)) =
                (parameters[index].ty.kind(self.db), found[slot])
                && matches!(ty.kind(self.db), TypeKind::None)
            {
                self.unify(*declared, ty, &names, &mut bindings);
            }
        }
        for (slot, &(argument, index)) in arguments.iter().enumerate() {
            let parameter = &parameters[index];
            let expected = self
                .instantiate(parameter.ty, &names, &bindings, true)
                .unwrap_or_else(|| self.lowerer.unknown());
            // A type parameter that no argument fixed becomes unknown in `expected`, which
            // matches anything; the argument must still have the parameter's shape, or
            // `first([1.0])` for `values: Array[T, 1]` would reach the backend unchecked.
            let unfixed = self
                .instantiate(parameter.ty, &names, &bindings, false)
                .is_none();
            if let Some(ty) = found[slot] {
                self.generic_argument(argument, parameter, expected, unfixed, ty);
            }
        }
        self.unmet_bounds(node, callee, &names, &bindings);
        let returns = self
            .instantiate(signature.returns, &names, &bindings, true)
            .unwrap_or_else(|| self.lowerer.unknown());
        // `U ** 100` of a unit whose power that takes out of range.
        let known = |ty: Type<'db>| !relations::is_unknown(self.db, ty);
        if bindings.iter().all(|binding| binding.is_some_and(known))
            && known(signature.returns)
            && !known(returns)
        {
            self.unit_out_of_range(node);
        }
        let found = found
            .into_iter()
            .map(|ty| ty.unwrap_or_else(|| self.lowerer.unknown()))
            .collect();
        let type_arguments = bindings
            .into_iter()
            .map(|ty| ty.unwrap_or_else(|| self.lowerer.unknown()))
            .collect();
        (returns, found, type_arguments)
    }

    /// Checks the argument `argument`, of type `ty`, against `parameter`, whose type is
    /// `expected` once the call's type arguments are substituted; `unfixed` when a type
    /// parameter in it is still unknown, so the argument must at least have its shape.
    fn generic_argument(
        &mut self,
        argument: NodeId,
        parameter: &Parameter<'db>,
        expected: Type<'db>,
        unfixed: bool,
        ty: Type<'db>,
    ) {
        // A quantity in another unit is converted to a parameter's own type, as a plain call
        // converts it (decision 0078 point 4); a type parameter takes the type it is given.
        // With a unit parameter in it, the unit is known by now from this argument or another.
        let quantity = matches!(parameter.ty.kind(self.db), TypeKind::Quantity { .. });
        let converted = (quantity || !relations::is_open(self.db, parameter.ty))
            && self.unit_expected(argument, expected, ty);
        if !converted
            && (!relations::compatible(self.db, expected, ty)
                || (unfixed && !self.fits(parameter.ty, ty)))
        {
            let shown = if unfixed { parameter.ty } else { expected };
            let message = format!(
                "`{}` has type `{}` here, found `{}`",
                parameter.name,
                self.show(shown),
                self.show(ty)
            );
            let label = format!("type `{}`", self.show(ty));
            let reason = self
                .function_note(shown, ty)
                .or_else(|| self.conversion_note(argument, shown, ty));
            self.lowerer
                .error(argument, &message, &label, reason.as_deref());
        } else if parameter.mode == Mode::InOut {
            // An `InOut` argument has exactly its parameter's type here too, as `T` fixed by
            // another argument: the function writes a value of that type into the argument's
            // place (roadmap 1.9.317), which must be a part a call may change, as for any
            // other `InOut` argument (roadmap 1.9.1092).
            let changed = self
                .narrowed_local(argument)
                .map_or(ty, |(_, narrowed)| narrowed);
            let exact = Parameter {
                ty: expected,
                ..parameter.clone()
            };
            self.in_out_argument(argument, &exact, changed);
        }
    }

    /// `ty` with the type arguments found so far substituted. With `fill`, a type parameter
    /// not yet found becomes unknown; without it, `None` is returned while any remains, so a
    /// literal is not typed against a half-known type.
    ///
    /// The type parameters of one file are substituted together, never one after another: a
    /// type argument may mention the callee's own parameters, as inside a method of
    /// `Sum[A, B]` the constructor call `Sum(self, other)` binds `A` to `Sum[A, B]` and `B` to
    /// `C`, and substituting `B` after `A` would rewrite the `B` inside `Sum[A, B]` (issue
    /// #1697).
    fn instantiate(
        &self,
        ty: Type<'db>,
        names: &[(File, NodeId)],
        bindings: &[Option<Type<'db>>],
        fill: bool,
    ) -> Option<Type<'db>> {
        let mut groups: Vec<(File, Vec<NodeId>, Vec<Type<'db>>)> = Vec::new();
        for (&(file, name), binding) in names.iter().zip(bindings) {
            let argument = match binding {
                Some(argument) => *argument,
                None if fill => self.lowerer.unknown(),
                None => continue,
            };
            match groups.iter_mut().find(|(declared, ..)| *declared == file) {
                Some((_, parameters, arguments)) => {
                    parameters.push(name);
                    arguments.push(argument);
                }
                None => groups.push((file, vec![name], vec![argument])),
            }
        }
        let mut result = ty;
        for (file, parameters, arguments) in &groups {
            result = relations::substitute(self.db, result, *file, parameters, arguments);
        }
        // A parameter bound to itself is resolved: inside a method of `Pair[T]`, the
        // constructor call `Pair(self.b, self.a)` binds the class's `T` to that same `T`.
        let unresolved = names
            .iter()
            .zip(bindings)
            .filter(|(_, binding)| binding.is_none())
            .any(|(&(file, name), _)| {
                let parameter = Type::new(self.db, TypeKind::Parameter { file, name });
                relations::mentions(self.db, result, parameter)
            });
        (!unresolved).then_some(result)
    }

    /// `left op right` when either side is a type parameter: what its bound allows, or an
    /// error. `None` when neither side is a type parameter.
    pub(super) fn generic_arithmetic(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Type<'db>,
        right: Type<'db>,
    ) -> Option<Type<'db>> {
        let (left_bound, right_bound) = (self.trait_of(left), self.trait_of(right));
        let is_parameter = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Parameter { .. });
        if !is_parameter(left) && !is_parameter(right) {
            return None;
        }
        if matches!(left.kind(self.db), TypeKind::Unknown)
            || matches!(right.kind(self.db), TypeKind::Unknown)
        {
            return Some(self.lowerer.unknown());
        }
        let arithmetic = matches!(
            operator,
            Operator::Add
                | Operator::Subtract
                | Operator::Multiply
                | Operator::Divide
                | Operator::FloorDivide
                | Operator::Modulo
                | Operator::Power
        );
        let f64 = |ty: Type<'db>| {
            matches!(
                ty.kind(self.db),
                TypeKind::Primitive(Primitive::Float(Float::F64))
            )
        };
        if left == right
            && let Some(refused) = self.whole_division(node, operator, left)
        {
            return Some(refused);
        }
        let result = match (left_bound, right_bound) {
            (Some(bound), _) if left == right && bound.is_numeric() && arithmetic => Some(left),
            (Some(Trait::VectorSpace), _)
                if left == right && matches!(operator, Operator::Add | Operator::Subtract) =>
            {
                Some(left)
            }
            (Some(Trait::VectorSpace), _) if operator == Operator::Multiply && f64(right) => {
                Some(left)
            }
            (_, Some(Trait::VectorSpace)) if operator == Operator::Multiply && f64(left) => {
                Some(right)
            }
            _ => None,
        };
        Some(result.unwrap_or_else(|| {
            let symbol = operator.symbol();
            let message = format!(
                "`{symbol}` is not allowed between `{}` and `{}`",
                self.show(left),
                self.show(right)
            );
            self.lowerer.error(
                node,
                &message,
                "the type parameter's bound does not allow it",
                Some("a `Number` or `Float` type parameter combines with itself and literals; a `VectorSpace` one adds to itself and scales by an `f64`"),
            )
        }))
    }

    /// Whether `left operator right` is arithmetic on two arrays of one type, `a - b` with both an
    /// `Array[T, 2]`, whose result has that type whatever a call makes `T` (issue #2833). `/` of
    /// whole numbers gives floats, so it is known only under `Float`; `//`, `%` and `**` are
    /// judged at the call.
    pub(super) fn adds_generic_arrays(
        &self,
        operator: Operator,
        left: Type<'db>,
        right: Type<'db>,
    ) -> bool {
        let element = |ty: Type<'db>| match ty.kind(self.db) {
            TypeKind::Array { element, .. } => self.trait_of(*element),
            _ => None,
        };
        let same = match operator {
            Operator::Add | Operator::Subtract | Operator::Multiply => true,
            Operator::Divide => element(left) == Some(Trait::Float),
            _ => false,
        };
        same && left == right && self.is_generic_number_array(left)
    }

    /// Whether `ty` is an array of a type parameter that stands for numbers, `Array[T, 1]` with
    /// `T: Number` or `T: Float`.
    pub(super) fn is_generic_number_array(&self, ty: Type<'db>) -> bool {
        matches!(ty.kind(self.db), TypeKind::Array { element, .. }
            if self.trait_of(*element).is_some_and(Trait::is_numeric))
    }

    /// The type a number literal next to a type parameter takes: the parameter itself under a
    /// `Number` or `Float` bound, an `f64` under `VectorSpace`.
    pub(super) fn generic_literal(&self, ty: Type<'db>) -> Option<Type<'db>> {
        match self.trait_of(ty)? {
            bound if bound.is_numeric() => Some(ty),
            Trait::VectorSpace => Some(Type::new(
                self.db,
                TypeKind::Primitive(Primitive::Float(Float::F64)),
            )),
            _ => None,
        }
    }

    /// The type of a number literal where a type parameter's value is expected. Under
    /// `Float`, any real literal takes the type parameter; under `Number`, only an integer
    /// literal does, as the type argument may be an integer type; under `VectorSpace`, the
    /// literal is an `f64`. Anything else is an error.
    pub(super) fn generic_literal_type(&mut self, node: NodeId, parameter: Type<'db>) -> Type<'db> {
        let bound = self.trait_of(parameter);
        if bound == Some(Trait::VectorSpace) {
            let f64 = Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)));
            return self.literal(node, Some(f64));
        }
        let float = matches!(self.lowerer.evaluate_quietly(node), Some(Value::Float(_)));
        let allowed = !self.is_imaginary(node)
            && match bound {
                Some(Trait::Float) => true,
                Some(Trait::Number) => !float,
                _ => false,
            };
        if allowed {
            return parameter;
        }
        let shown = self.show(parameter);
        let message = format!("a number literal cannot have the type `{shown}`");
        let hint = match bound {
            Some(Trait::Number) if float => {
                format!("`{shown}` may be an integer type; bound it by `Float` to use this literal")
            }
            _ => format!("bound `{shown}` by `Number` or `Float` to use number literals"),
        };
        self.lowerer
            .error(node, &message, "not allowed by the bound", Some(&hint))
    }

    /// Whether values of `ty`, a type parameter, can be ordered with `<`: under a `Number` or
    /// `Float` bound. The standard library may order those of one with no bound, as `heapq` does:
    /// each call is then judged for its own type (`crate::instances`), so a type without an order
    /// is an error where the program calls the function.
    pub(super) fn is_ordered_parameter(&self, ty: Type<'db>) -> bool {
        match self.trait_of(ty) {
            Some(bound) => bound.is_numeric(),
            None => self.in_library(),
        }
    }
}
