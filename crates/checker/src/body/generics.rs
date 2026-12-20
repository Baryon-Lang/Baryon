//! Generics (language reference, "Types", "Generics" and "Traits"): inferring a generic call's
//! type arguments from its arguments, checking them against the type parameters' bounds, and
//! the operations a bound allows inside a generic body.
//!
//! A type argument is never written at a call, except on the class of a generic struct's
//! method called through it, `Bag[f64].empty()` (the `methods` module); each type parameter
//! takes the type of the first argument that fixes it, read left to right, number literals
//! last so that `largest(x, 0)` with `x: f32` makes the `0` an `f32`. The bounds are the
//! standard traits and the traits user code declares:
//!
//! | Trait | Satisfied by | Allows, inside a generic body |
//! | --- | --- | --- |
//! | `Number` | every number type | `+ - * / // % **`, `-x` and ordering with itself, and integer literals |
//! | `Float` | `f32`, `f64` | the same as `Number`, and float literals too |
//! | `VectorSpace` | `f64`, and `Fixed` and `Array` arrays of `f64` | `+` and `-` with itself, `-x`, `*` by an `f64` on either side, and reading `len(y)` and `y[i]` (card 60, in `states`) |
//! | `Copy` | copy types | copying |
//! | a user trait, `class Body(Protocol)` | structs that name it, or a trait that requires it, among their bases (decision 0031) | calling the methods it and the traits it requires list |

use super::Body;
use super::relations;
use super::shorter_callables::shown;
use crate::traits::{self, Trait, bound};
use database::File;
use syntax::{NodeId, Operator};
use types::{Float, Mode, Parameter, Primitive, Signature, Type, TypeKind, Value};

impl<'db> Body<'db> {
    /// Whether `ty` is a tuple that unpacks a pack of type parameters, as `tuple[*Ts]`: the
    /// only parameter type a left-out argument fixes, as the empty tuple.
    fn is_pack(&self, ty: Type<'db>) -> bool {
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
        for literals in [false, true] {
            for (slot, &(argument, index)) in arguments.iter().enumerate() {
                if self.is_number_literal(argument) != literals {
                    continue;
                }
                let declared = parameters[index].ty;
                let expected = self.instantiate(declared, &names, &bindings, false);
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
        for (&(file, name), binding) in names.iter().zip(&bindings) {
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
                let union = matches!(ty.kind(self.db), TypeKind::Union(_));
                let hint = matches!(bound, Trait::User(_))
                    .then(|| traits::unsatisfied_note(&bound_name, union));
                self.lowerer
                    .error(node, &message, "bound not satisfied", hint.as_deref());
            }
        }
        let returns = self
            .instantiate(signature.returns, &names, &bindings, true)
            .unwrap_or_else(|| self.lowerer.unknown());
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
        if !relations::compatible(self.db, expected, ty)
            || (unfixed && !self.fits(parameter.ty, ty))
        {
            let shown = if unfixed { parameter.ty } else { expected };
            let message = format!(
                "`{}` has type `{}` here, found `{}`",
                parameter.name,
                self.show(shown),
                self.show(ty)
            );
            let label = format!("type `{}`", self.show(ty));
            let reason = self.function_note(shown, ty);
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
    fn instantiate(
        &self,
        ty: Type<'db>,
        names: &[(File, NodeId)],
        bindings: &[Option<Type<'db>>],
        fill: bool,
    ) -> Option<Type<'db>> {
        let mut result = ty;
        for (&(file, name), binding) in names.iter().zip(bindings) {
            let argument = match binding {
                Some(argument) => *argument,
                None if fill => self.lowerer.unknown(),
                None => continue,
            };
            result = relations::substitute(self.db, result, file, &[name], &[argument]);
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

    /// Whether `found` has the shape of `declared`, with each type parameter in `declared`
    /// matching anything: `list[f64]` does not fit `Array[T, 1]`, and `None` fits `T | None`.
    /// It walks the pairs `unify` walks, and dicts and frames; a part of `declared` that
    /// mentions no type parameter must be compatible with its counterpart.
    fn fits(&self, declared: Type<'db>, found: Type<'db>) -> bool {
        let db = self.db;
        if !relations::is_open(db, declared) || relations::is_unknown(db, found) {
            return relations::compatible(db, declared, found);
        }
        let all = |a: &[Type<'db>], b: &[Type<'db>]| {
            a.len() == b.len() && a.iter().zip(b).all(|(&a, &b)| self.fits(a, b))
        };
        match (declared.kind(db), found.kind(db)) {
            // A generic schema's columns are matched by the frame rules, not here.
            (TypeKind::Parameter { .. }, _)
            | (TypeKind::Optional(_), TypeKind::None)
            | (TypeKind::DataFrame { .. }, TypeKind::DataFrame { .. }) => true,
            (_, TypeKind::Function { .. }) => self.fits(declared, shown(db, declared, found)),
            (TypeKind::List(a), TypeKind::List(b))
            | (TypeKind::Optional(a), TypeKind::Optional(b)) => self.fits(*a, *b),
            (
                TypeKind::Array { element: a, rank },
                TypeKind::Array {
                    element: b,
                    rank: found_rank,
                },
            ) => rank == found_rank && self.fits(*a, *b),
            (
                TypeKind::Fixed { element: a, shape },
                TypeKind::Fixed {
                    element: b,
                    shape: s,
                },
            ) => shape == s && self.fits(*a, *b),
            (TypeKind::Optional(a), _) => self.fits(*a, found),
            (TypeKind::Tuple(a), TypeKind::Tuple(b)) => all(a, b),
            (TypeKind::Dict { key, value }, TypeKind::Dict { key: k, value: v }) => {
                self.fits(*key, *k) && self.fits(*value, *v)
            }
            (TypeKind::Struct(a), TypeKind::Struct(b)) | (TypeKind::Enum(a), TypeKind::Enum(b)) => {
                a.file == b.file && a.name == b.name && all(&a.arguments, &b.arguments)
            }
            // The modes are part of the type, so they must be the same (decision 0077).
            (
                TypeKind::Callable {
                    parameters: a,
                    modes,
                    returns: r,
                },
                TypeKind::Callable {
                    parameters: b,
                    modes: found_modes,
                    returns: s,
                },
            ) => all(a, b) && modes == found_modes && self.fits(*r, *s),
            _ => false,
        }
    }

    /// Records in `bindings` the type arguments that make `declared` match `found`.
    fn unify(
        &self,
        declared: Type<'db>,
        found: Type<'db>,
        names: &[(File, NodeId)],
        bindings: &mut [Option<Type<'db>>],
    ) {
        let db = self.db;
        match (declared.kind(db), found.kind(db)) {
            // `None` fits any `T | None` and tells nothing of `T`: `pick(None, 3)` takes `T`
            // from the `3`.
            (_, TypeKind::Unknown) | (TypeKind::Optional(_), TypeKind::None) => {}
            (_, TypeKind::Function { .. }) => {
                self.unify(declared, shown(db, declared, found), names, bindings);
            }
            (TypeKind::Parameter { file, name }, _) => {
                if let Some(index) = names.iter().position(|entry| *entry == (*file, *name))
                    && bindings[index].is_none()
                {
                    bindings[index] = Some(found);
                }
            }
            (TypeKind::List(a), TypeKind::List(b))
            | (TypeKind::Optional(a), TypeKind::Optional(b))
            | (TypeKind::Array { element: a, .. }, TypeKind::Array { element: b, .. })
            | (TypeKind::Fixed { element: a, .. }, TypeKind::Fixed { element: b, .. }) => {
                self.unify(*a, *b, names, bindings);
            }
            (TypeKind::Optional(a), _) => self.unify(*a, found, names, bindings),
            // A dict fixes its key and value types, as a list fixes its element (issue #976).
            (TypeKind::Dict { key: a, value: v }, TypeKind::Dict { key: b, value: w }) => {
                self.unify(*a, *b, names, bindings);
                self.unify(*v, *w, names, bindings);
            }
            (TypeKind::Tuple(a), TypeKind::Tuple(b)) => self.unify_lists(a, b, names, bindings),
            (TypeKind::Struct(a), TypeKind::Struct(b)) | (TypeKind::Enum(a), TypeKind::Enum(b))
                if a.file == b.file && a.name == b.name =>
            {
                for (&a, &b) in a.arguments.iter().zip(&b.arguments) {
                    self.unify(a, b, names, bindings);
                }
            }
            (
                TypeKind::Callable {
                    parameters: a,
                    returns: r,
                    ..
                },
                TypeKind::Callable {
                    parameters: b,
                    returns: s,
                    ..
                },
            ) => {
                self.unify_lists(a, b, names, bindings);
                self.unify(*r, *s, names, bindings);
            }
            _ => {}
        }
    }

    /// Unifies the lists `declared` and `found` element by element: tuple elements or
    /// `Callable` parameters. A `*Ts` ending `declared` takes every element of `found` left
    /// after the others, as a tuple, zero included (the decision 0026 amendment). Lists of
    /// different lengths otherwise tell nothing.
    fn unify_lists(
        &self,
        declared: &[Type<'db>],
        found: &[Type<'db>],
        names: &[(File, NodeId)],
        bindings: &mut [Option<Type<'db>>],
    ) {
        if let Some((last, fixed)) = declared.split_last()
            && let TypeKind::Unpacked(pack) = last.kind(self.db)
            && found.len() >= fixed.len()
        {
            let (head, rest) = found.split_at(fixed.len());
            for (&a, &b) in fixed.iter().zip(head) {
                self.unify(a, b, names, bindings);
            }
            // In a generic caller `rest` may be its own `*Us`, which splices back in.
            let rest = Type::new(self.db, TypeKind::Tuple(rest.to_vec()));
            self.unify(*pack, rest, names, bindings);
            return;
        }
        if declared.len() == found.len() {
            for (&a, &b) in declared.iter().zip(found) {
                self.unify(a, b, names, bindings);
            }
        }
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
    /// `Float` bound.
    pub(super) fn is_ordered_parameter(&self, ty: Type<'db>) -> bool {
        self.trait_of(ty).is_some_and(Trait::is_numeric)
    }
}
