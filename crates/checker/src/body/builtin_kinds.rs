//! Built-in functions given a kind of value they never take (roadmap 1.9.425).
//!
//! Python answers `abs("text")`, `round([1])`, `int(p)` for a struct, `list(5)` or `max(5)` with
//! `TypeError`. Before, each passed `check` and stopped `build` with a "not handled yet" message,
//! as if it were a form still to come. Each is now a check error that names the kind:
//!
//! ```text
//! error: a value of type `str` has no absolute value
//! ```

use super::{Body, numbers, relations};
use crate::traits::Trait;
use syntax::NodeId;
use types::{Integer, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// Reports the call of the built-in `name` with `arguments` of `types` when its one value is
    /// of a kind it never takes, and returns the error type; `None` when the kinds are right, or
    /// are for another check to judge.
    pub(super) fn wrong_builtin_kind(
        &mut self,
        name: &str,
        arguments: &[NodeId],
        types: &[Type<'db>],
    ) -> Option<Type<'db>> {
        let (&[argument], &[ty]) = (arguments, types) else {
            return None;
        };
        // A value of a `Number` or `Float` type parameter is judged as a number is; one of any
        // other bound promises neither a number nor a sequence (the `open_values` module), and a
        // list or tuple of parameters is judged by its outer kind (roadmap 1.9.430).
        let scalar = self.scalar_parameter(ty);
        if relations::is_unknown(self.db, ty) || matches!(ty.kind(self.db), TypeKind::Optional(_)) {
            return None;
        }
        if !scalar && let Some(refused) = self.outside_bound(name, argument, ty) {
            return Some(refused);
        }
        if matches!(ty.kind(self.db), TypeKind::Parameter { .. }) && !scalar {
            return None;
        }
        let number = scalar || matches!(ty.kind(self.db), TypeKind::Primitive(_));
        let array = matches!(
            ty.kind(self.db),
            TypeKind::Array { .. } | TypeKind::Fixed { .. }
        );
        let shown = self.show(ty);
        let (message, label) = match name {
            "abs" if !number && !array => (
                format!("a value of type `{shown}` has no absolute value"),
                "not a number",
            ),
            "round"
                if !scalar
                    && !matches!(
                        ty.kind(self.db),
                        TypeKind::Primitive(
                            Primitive::Integer(_)
                                | Primitive::Float(_)
                                | Primitive::Bool
                                | Primitive::Complex(_)
                        )
                    ) =>
            {
                (
                    format!("`round` takes a number, found `{shown}`"),
                    "not a number",
                )
            }
            "list"
                if number
                    || self.no_sequence_of(ty)
                    || matches!(ty.kind(self.db), TypeKind::None) =>
            {
                (
                    format!("`list` needs a sequence, found `{shown}`"),
                    "not a sequence",
                )
            }
            "min" | "max" if matches!(ty.kind(self.db), TypeKind::Tuple(_)) => return None,
            "bool" if self.ambiguous_truth(ty) => {
                let message = format!("`bool` of an array has no single answer, found `{shown}`");
                let hint = "ask `a.any()` or `a.all()`, as NumPy does";
                return Some(
                    self.lowerer
                        .error(argument, &message, "many values", Some(hint)),
                );
            }
            "min" | "max" if number || self.no_sequence_of(ty) => (
                format!("`{name}` of one value needs a sequence, found `{shown}`"),
                "not a sequence",
            ),
            _ if name != "bool"
                && Primitive::from_name(name).is_some()
                && !number
                && !matches!(ty.kind(self.db), TypeKind::Str) =>
            {
                (
                    format!("a value of type `{shown}` cannot be converted to `{name}`"),
                    "not a number",
                )
            }
            _ => return None,
        };
        Some(self.lowerer.error(argument, &message, label, None))
    }

    /// Whether `bool` of a value of type `ty` has no single answer: an array of numbers other
    /// than bytes, which `NumPy` refuses for more than one element. Bytes, an `Array[u8]`, are
    /// true when not empty, as Python's `bytes` are.
    fn ambiguous_truth(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            &TypeKind::Array { element, .. } | &TypeKind::Fixed { element, .. } => !matches!(
                element.kind(self.db),
                TypeKind::Primitive(Primitive::Integer(Integer::U8))
            ),
            _ => false,
        }
    }

    /// Reports `min` or `max`, `name`, of several values when the running result, of type
    /// `result` from `first`, or the next `argument`, of type `ty`, is not a number, and returns
    /// the error type. Python orders `str`s, lists and tuples this way too, which is not built
    /// yet, and raises `TypeError` for the rest (roadmap 1.9.425). An open type or an optional is
    /// for another check to judge.
    pub(super) fn several_not_numbers(
        &mut self,
        name: &str,
        first: NodeId,
        argument: NodeId,
        result: Type<'db>,
        ty: Type<'db>,
    ) -> Type<'db> {
        let judged = |body: &Self, ty: Type<'db>| {
            !relations::is_open(body.db, ty)
                && !matches!(
                    ty.kind(body.db),
                    TypeKind::Parameter { .. } | TypeKind::Optional(_) | TypeKind::Primitive(_)
                )
        };
        let (node, wrong) = if judged(self, result) {
            (first, result)
        } else if judged(self, ty) {
            (argument, ty)
        } else {
            return self.lowerer.unknown();
        };
        let message = format!(
            "`{name}` of several values takes numbers, found `{}`",
            self.show(wrong)
        );
        let hint = format!("`{name}` of several `str`s, lists or tuples is not built yet");
        self.lowerer
            .error(node, &message, "not a number", Some(hint.as_str()))
    }

    /// Whether `ty` is a number type.
    pub(super) fn is_number(&self, ty: Type<'db>) -> bool {
        matches!(ty.kind(self.db), TypeKind::Primitive(primitive) if numbers::is_number(*primitive))
    }

    /// The type of `min` or `max`, `name`, of the tuple `argument` with items of types `items`:
    /// what `name` of the items as its arguments gives (roadmap 1.7.47). Reports an empty tuple,
    /// which has no smallest item, and a single item that is not a number.
    pub(super) fn extreme_item(
        &mut self,
        name: &str,
        argument: NodeId,
        items: &[Type<'db>],
    ) -> Type<'db> {
        match items {
            [] => {
                let message = format!("`{name}` of an empty tuple has no value");
                self.lowerer.error(argument, &message, "no items", None)
            }
            &[only] if self.is_number(only) => only,
            &[only] => self.several_not_numbers(name, argument, argument, only, only),
            &[first, ref rest @ ..] => {
                self.several(name, &vec![argument; items.len()], first, rest)
            }
        }
    }

    /// The type of `min` or `max`, `name`, of several values, of types `first` and `rest`,
    /// the arguments `all`: the type the numbers mix to, or a type parameter that is a number
    /// and that every value has, where a number literal takes it as in `x + 1` (roadmap 1.7.32).
    /// A type parameter with no order is an error, and anything else is reported by
    /// [`Body::several_not_numbers`].
    pub(super) fn several(
        &mut self,
        name: &str,
        all: &[NodeId],
        first: Type<'db>,
        rest: &[Type<'db>],
    ) -> Type<'db> {
        for (&ty, &argument) in std::iter::once(&first).chain(rest).zip(all) {
            if let Some(refused) = self.without_order(name, argument, ty) {
                return refused;
            }
        }
        let types = std::iter::once(&first).chain(rest);
        let parameter = types
            .copied()
            .find(|&ty| self.trait_of(ty).is_some_and(Trait::is_numeric) || self.stands_in(ty));
        let mut result = self.beside_parameter(all[0], first, parameter);
        for (&ty, &argument) in rest.iter().zip(&all[1..]) {
            let ty = self.beside_parameter(argument, ty, parameter);
            result = match (result.kind(self.db), ty.kind(self.db)) {
                (TypeKind::Primitive(a), TypeKind::Primitive(b)) => match numbers::common(*a, *b) {
                    Some(common) => Type::new(self.db, TypeKind::Primitive(common)),
                    None => self.mixing_error(argument, name, *a, *b),
                },
                // Two values of one type parameter that is a number, `max(x, y)` in
                // `def f[T: Number]`, compare as the numbers of each instance do; an instance
                // that makes it complex is an error at its call (the `instances` module).
                _ if result == ty && self.trait_of(ty).is_some_and(Trait::is_numeric) => ty,
                _ => self.several_not_numbers(name, all[0], argument, result, ty),
            };
        }
        result
    }

    /// The type of `argument`, checked before as `ty`, beside a value of the type parameter
    /// `parameter`, or of the number type it stands for in an instance: a number literal takes
    /// that type, and anything else keeps its own. So does a literal with a fraction beside a
    /// whole number, which is no value of that type.
    fn beside_parameter(
        &mut self,
        argument: NodeId,
        ty: Type<'db>,
        parameter: Option<Type<'db>>,
    ) -> Type<'db> {
        let Some(parameter) = parameter else {
            return ty;
        };
        let fraction = matches!(
            ty.kind(self.db),
            TypeKind::Primitive(Primitive::Float(_) | Primitive::Complex(_))
        );
        let whole = matches!(
            parameter.kind(self.db),
            TypeKind::Primitive(Primitive::Integer(_))
        );
        if self.is_number_literal(argument) && !(fraction && whole) {
            return self.expression(argument, Some(parameter));
        }
        ty
    }

    /// Whether `ty` is a number type that a type parameter in scope stands for, in a body
    /// checked for one choice of its type parameters.
    fn stands_in(&self, ty: Type<'db>) -> bool {
        self.is_number(ty) && self.lowerer.fixes(ty)
    }

    /// Reports `name`, an iterator such as `range` or `zip`, called at `node` anywhere but as
    /// what a `for` loop or comprehension walks, which is not built yet (roadmap I.103).
    pub(super) fn iterator_value(&mut self, node: NodeId, name: &str) -> Type<'db> {
        let message = format!("`{name}` outside a `for` loop is not built yet");
        let hint = "loop over it, or make a list: `list(range(n))` (roadmap I.103)";
        self.lowerer
            .error(node, &message, "not built yet", Some(hint))
    }

    /// Types `round(value, digits)`: the result has the type `value` has, and `digits`, the
    /// argument at `node`, must be a whole number, or an error is reported there.
    pub(super) fn round_to_digits(
        &mut self,
        (number, value): (NodeId, Type<'db>),
        (node, digits): (NodeId, Type<'db>),
    ) -> Type<'db> {
        if let Some(refused) = self.no_digits_of(number, value) {
            return refused;
        }
        let integer = matches!(
            digits.kind(self.db),
            TypeKind::Primitive(Primitive::Integer(_))
        );
        if !integer && !relations::is_unknown(self.db, digits) {
            let message = format!(
                "`round` takes a whole number of digits, found `{}`",
                self.show(digits)
            );
            let hint = self.parameter_hint(digits, "i64");
            self.lowerer
                .error(node, &message, "not an integer", hint.as_deref());
        }
        value
    }

    /// Reports `round(number, digits)` of a value that is not a number, of type `value`, and
    /// returns the error type; `None` for a number, and for a type another check judges. An array
    /// and a frame round as a method, which the note writes out (roadmap 1.7.184).
    fn no_digits_of(&mut self, number: NodeId, value: Type<'db>) -> Option<Type<'db>> {
        let method = match value.kind(self.db) {
            TypeKind::Array { .. } | TypeKind::DataFrame { .. } => true,
            TypeKind::Str
            | TypeKind::List(_)
            | TypeKind::Tuple(_)
            | TypeKind::Dict { .. }
            | TypeKind::Struct(_) => false,
            _ => return None,
        };
        let hint = method.then(|| {
            let source = self.quoted_value(number);
            format!("it is a method there, `{source}.round(...)`, as in NumPy and pandas")
        });
        let message = format!("`round` takes a number, found `{}`", self.show(value));
        Some(
            self.lowerer
                .error(number, &message, "not a number", hint.as_deref()),
        )
    }
}
