//! The built-ins that reduce or reorder a sequence (roadmap 1.13.13): `sum(values)`,
//! `sum(values, start)`, `min(values)` and `max(values)` of a list or a rank-1 array of numbers,
//! and `sorted(values, reverse=flag)` of a list.
//!
//! `min` and `max` of two or more numbers are the `builtins` module's. These take one sequence.
//! The methods `mask.any()` and `mask.all()` of an array of `bool`s are checked here too.

use super::calls::Arguments;
use super::{Body, numbers, relations};
use crate::traits::Trait;
use syntax::{NodeId, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// The type of `name(values, …)`, where `name` is `sum`, `min` or `max` and `types` are the
    /// arguments' types, positional then keyword, or `None` when the call is not one of these
    /// reductions of a sequence and the caller should check it as before.
    ///
    /// `sum` gives the element type, or the common type of the elements and `start` when one
    /// is given, as `+` mixes them, and counts the `True`s of `bool`s; `min` and `max` give the
    /// element type. The elements may be of a `Float` type parameter, whose start has that type
    /// too. A sequence of anything else, or an array of rank 2 or more, is an error.
    pub(super) fn reduction(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
        types: &[Type<'db>],
    ) -> Option<Type<'db>> {
        let (&sequence, &ty) = (arguments.positional.first()?, types.first()?);
        let element = match ty.kind(self.db) {
            TypeKind::List(element) | TypeKind::Array { element, rank: 1 } => *element,
            TypeKind::Fixed { element, shape } if shape.rank() == 1 => *element,
            TypeKind::Array { .. } | TypeKind::Fixed { .. } => {
                let message = format!("`{name}` of an array of rank 2 or more");
                return Some(self.lowerer.error(
                    sequence,
                    &message,
                    "not rank 1",
                    Some(&format!("reduce every element with `a.{name}()`")),
                ));
            }
            _ if name == "sum" => {
                if relations::is_open(self.db, ty)
                    && !self.scalar_parameter(ty)
                    && !self.outer_kind(ty)
                {
                    return Some(self.lowerer.unknown());
                }
                let message = format!(
                    "`sum` adds a list or an array of numbers, found `{}`",
                    self.show(ty)
                );
                return Some(
                    self.lowerer
                        .error(sequence, &message, "not a sequence", None),
                );
            }
            _ => return None,
        };
        if name != "sum" && types.len() != 1 {
            return None;
        }
        let primitive = match element.kind(self.db) {
            // `sum` adds integers in 64 bits, as `a.sum()` does (decision 0122).
            TypeKind::Primitive(types::Primitive::Integer(integer)) if name == "sum" => {
                types::Primitive::Integer(if integer.is_signed() {
                    types::Integer::I64
                } else {
                    types::Integer::U64
                })
            }
            TypeKind::Primitive(primitive) if numbers::is_number(*primitive) => *primitive,
            // `sum` counts the `True`s, as Python does, for whom a `bool` is 0 or 1.
            TypeKind::Primitive(types::Primitive::Bool) if name == "sum" => {
                types::Primitive::Integer(types::Integer::I64)
            }
            _ if name != "sum" => return Some(self.extreme_of(name, (sequence, ty), element)),
            _ if self.trait_of(element).is_some_and(Trait::is_numeric) => {
                return Some(self.parameter_sum(arguments, types, element));
            }
            _ => return Some(self.not_numbers(sequence, ty)),
        };
        if name != "sum" {
            if self.complex(element).is_some() {
                let message = format!("`{name}` is not defined on complex numbers");
                return Some(self.lowerer.error(
                    sequence,
                    &message,
                    "complex numbers",
                    Some("complex numbers have no order; compare their moduli with `abs(z)`"),
                ));
            }
            return Some(element);
        }
        if self.complex(element).is_some() && !matches!(ty.kind(self.db), TypeKind::List(_)) {
            let is_line = matches!(ty.kind(self.db), TypeKind::Array { rank: 1, .. });
            if is_line && types.len() == 1 && arguments.keywords.is_empty() {
                return Some(self.complex_line_sum(node, sequence, element));
            }
            let message = "`sum` of these complex numbers is not built yet";
            let hint = "add the start to the sum of the array: `start + z.sum()`";
            return Some(
                self.lowerer
                    .error(sequence, message, "complex numbers", Some(hint)),
            );
        }
        let element = Type::new(self.db, TypeKind::Primitive(primitive));
        Some(self.sum_start(node, (arguments, types), primitive, element))
    }

    /// The type of `sum(values)` or `sum(values, start)` whose elements are of the type
    /// parameter `element`, a number: that type. The start has it too, since the number type that
    /// holds both would depend on the instance (roadmap 1.7.32).
    fn parameter_sum(
        &mut self,
        arguments: &Arguments,
        types: &[Type<'db>],
        element: Type<'db>,
    ) -> Type<'db> {
        let keywords = arguments.keywords.iter().map(|&(_, value)| value);
        let given = arguments.positional.iter().copied().chain(keywords);
        for (argument, &start) in given.zip(types).skip(1) {
            if start != element && !relations::is_unknown(self.db, start) {
                let shown = self.show(element);
                let message = format!(
                    "`sum` of `{shown}` values starts from a `{shown}`, found `{}`",
                    self.show(start)
                );
                let hint = format!("convert the start: `{shown}(0)`");
                return self
                    .lowerer
                    .error(argument, &message, "different types", Some(&hint));
            }
        }
        element
    }

    /// The type of `sum(values, start)` whose elements are the number `primitive`, of type
    /// `element`: the common type of the elements and `start`, which is given second or as
    /// `start=`, as in Python. Without a start, the element type.
    fn sum_start(
        &mut self,
        node: NodeId,
        (arguments, types): (&Arguments, &[Type<'db>]),
        primitive: types::Primitive,
        element: Type<'db>,
    ) -> Type<'db> {
        for &(name, _) in &arguments.keywords {
            if self.tree.text(name, self.text) != "start" {
                let message = format!(
                    "`sum` has no parameter `{}`",
                    self.tree.text(name, self.text)
                );
                self.lowerer.error(
                    name,
                    &message,
                    "unknown parameter",
                    Some("`sum` takes the values, then `start=`"),
                );
            }
        }
        let starts = &types[1..];
        let [start] = starts else {
            if starts.is_empty() {
                return element;
            }
            return self.lowerer.error(
                node,
                "`sum` takes one sequence and at most one start",
                "wrong number of arguments",
                Some("write `sum(values)` or `sum(values, start=1.0)`"),
            );
        };
        let at = arguments
            .positional
            .get(1)
            .copied()
            .or_else(|| arguments.keywords.first().map(|&(_, value)| value))
            .unwrap_or(node);
        match start.kind(self.db) {
            TypeKind::Primitive(other) if numbers::is_number(*other) => {
                match numbers::common(primitive, *other) {
                    Some(common) => Type::new(self.db, TypeKind::Primitive(common)),
                    None => self.mixing_error(at, "sum", primitive, *other),
                }
            }
            _ if relations::is_open(self.db, *start) => self.lowerer.unknown(),
            _ => {
                let message = format!("`sum` starts from a number, found `{}`", self.show(*start));
                self.lowerer.error(at, &message, "not a number", None)
            }
        }
    }

    /// The type of `sorted(values)`, `sorted(values, reverse=flag)` or `sorted(values, key=f)`,
    /// a new list of the elements of `values`, whose types are `types`, positional then keyword.
    /// As in Python, `key` and `reverse` are given by keyword; `reverse` is a `bool` and `key` a
    /// function of one element (the `sort_keys` module).
    pub(super) fn sorted(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
        types: &[Type<'db>],
    ) -> Type<'db> {
        let ([sequence], Some(&ty)) = (arguments.positional.as_slice(), types.first()) else {
            return self.lowerer.error(
                node,
                "`sorted` takes one sequence",
                "wrong number of arguments",
                Some("write `sorted(values)` or `sorted(values, reverse=True)`"),
            );
        };
        let mut key = None;
        for (&(name, value), &found) in arguments.keywords.iter().zip(&types[1..]) {
            match self.tree.text(name, self.text) {
                "key" => key = Some((value, found)),
                "reverse" => {
                    let boolean = matches!(
                        found.kind(self.db),
                        TypeKind::Primitive(types::Primitive::Bool)
                    );
                    if !boolean && !relations::is_unknown(self.db, found) {
                        let message =
                            format!("`reverse=` takes a `bool`, found `{}`", self.show(found));
                        let hint = self.parameter_hint(found, "bool");
                        self.lowerer
                            .error(value, &message, "not a `bool`", hint.as_deref());
                    }
                }
                written => {
                    let message = format!("`sorted` has no parameter `{written}`");
                    self.lowerer.error(
                        name,
                        &message,
                        "unknown parameter",
                        Some("`sorted` takes the values, then `key=` and `reverse=`"),
                    );
                }
            }
        }
        match ty.kind(self.db) {
            &TypeKind::List(element) => {
                if let Some(key) = key {
                    return self.sorted_by("sorted", key, element, ty);
                }
                self.sorts(*sequence, "sorted", ty, element);
                ty
            }
            _ if relations::is_open(self.db, ty)
                && !self.scalar_parameter(ty)
                && !self.outer_kind(ty) =>
            {
                self.lowerer.unknown()
            }
            _ => {
                let message = format!(
                    "`sorted` needs a sequence of one type, found `{}`",
                    self.show(ty)
                );
                self.lowerer
                    .error(*sequence, &message, "not a sequence", None)
            }
        }
    }

    /// Reports `sum(values)` of the sequence `sequence`, of type `ty`, whose elements are not
    /// numbers.
    fn not_numbers(&mut self, sequence: NodeId, ty: Type<'db>) -> Type<'db> {
        let message = match (self.tree.kind(sequence), ty.kind(self.db)) {
            // What the elements are made of is reported already.
            (_, &TypeKind::List(element)) if relations::is_unknown(self.db, element) => {
                return self.lowerer.unknown();
            }
            (SyntaxKind::Generator, &TypeKind::List(element)) => {
                format!("`sum` of values of type `{}`", self.show(element))
            }
            _ => format!(
                "`sum` of `{}`, whose elements are not numbers",
                self.show(ty)
            ),
        };
        self.lowerer.error(sequence, &message, "not numbers", None)
    }

    /// A method that sums up a whole array: the statistics `mean`, `var` and `std`, and the
    /// tests `any` and `all`, the method `name` called at `node` with `arguments` on the
    /// array `base` of `element`s.
    pub(super) fn summary(
        &mut self,
        node: NodeId,
        of: (Type<'db>, Type<'db>),
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        if matches!(name, "any" | "all") {
            self.truth_test(node, of, name, arguments)
        } else {
            self.statistic(node, of, name, arguments)
        }
    }

    /// `mask.any()` or `mask.all()`, the method `name` called at `node` with `arguments` on
    /// the array `base` of `element`s: a `bool`, whether any element is `True` or whether
    /// every one is, over the whole array whatever its rank, as in `NumPy`. So `any()` of an
    /// empty array is `False` and `all()` of one is `True`. With `axis=`, one axis or a tuple
    /// of them, and `keepdims=`, it is an array of `bool`s, one for each line, as for `sum`
    /// (the `axes` module, roadmap 1.14.37).
    ///
    /// The elements must be `bool`s. `NumPy` also takes numbers and reads a nonzero one as
    /// true; here that is written as the comparison it means, `(a != 0).any()`.
    fn truth_test(
        &mut self,
        node: NodeId,
        (base, element): (Type<'db>, Type<'db>),
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let boolean = matches!(
            element.kind(self.db),
            TypeKind::Primitive(types::Primitive::Bool)
        );
        if !boolean {
            self.untyped(arguments);
            let message = format!(
                "`{name}` needs an array of `bool`s, found `{}`",
                self.show(base)
            );
            let hint = format!("compare first, for example `(a != 0).{name}()`");
            return self
                .lowerer
                .error(node, &message, "not `bool`s", Some(&hint));
        }
        if arguments.positional.is_empty() && arguments.keywords.is_empty() {
            return element;
        }
        self.axis_or_whole(node, (base, element), name, arguments)
    }
}
