//! `NumPy`'s array methods `a.clip(lo, hi)`, `a.round(decimals)` and `a.nonzero()` (roadmap
//! 1.14.12), with `NumPy`'s names and results.
//!
//! - `a.clip(lo, hi)` on an `Array` of numbers of any rank gives a new array of its shape. The
//!   bounds are numbers; a float bound on whole numbers gives an array of `f64`, as `NumPy`
//!   promotes it.
//! - `a.round(decimals)`, or `decimals=`, on an `Array` of numbers of any rank gives a new
//!   array of its type. `a.round()` with no argument is the `arrays` module's.
//! - `a.nonzero()` on a rank-1 `Array` of numbers or `bool`s gives a tuple of one
//!   `Array[int, 1]`, the positions of the elements that are not zero, as `NumPy` gives.
//!
//! Lowering writes `clip` and `round` as loop nests and calls `nonzero` in
//! `<std>/arrays.byn`. Complex numbers are not taken: `NumPy` orders them by their real part
//! for `clip`, which no other comparison here does.

use crate::body::Body;
use crate::body::calls::Arguments;
use crate::body::relations;
use syntax::NodeId;
use types::{Float, Integer, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// The `NumPy` method `name`, `clip`, `round` with `decimals` or `nonzero`, of the `Array`
    /// `base` of `element`s, called with `arguments`.
    pub(in crate::body) fn numpy_method(
        &mut self,
        node: NodeId,
        name: &str,
        (base, element): (Type<'db>, Type<'db>),
        arguments: &Arguments,
    ) -> Type<'db> {
        let primitive = match element.kind(self.db) {
            TypeKind::Primitive(primitive) => Some(*primitive),
            _ => None,
        };
        let numbers = matches!(primitive, Some(Primitive::Integer(_) | Primitive::Float(_)));
        let flags = matches!(primitive, Some(Primitive::Bool));
        let accepted = numbers || (name == "nonzero" && flags);
        if !accepted {
            self.untyped(arguments);
            let wanted = if name == "nonzero" {
                "numbers or `bool`s"
            } else {
                "whole numbers or floats"
            };
            let message = format!("`{name}` needs {wanted}, found `{}`", self.show(base));
            return self
                .lowerer
                .error(node, &message, "not numbers", Some(NUMPY_METHODS));
        }
        match name {
            "clip" => self.clip(node, (base, element), arguments),
            "round" => self.round_to(node, base, arguments),
            _ => self.nonzero(node, base, arguments),
        }
    }

    /// `a.clip(lo, hi)`: two bounds, each a whole number or a float.
    fn clip(
        &mut self,
        node: NodeId,
        (base, element): (Type<'db>, Type<'db>),
        arguments: &Arguments,
    ) -> Type<'db> {
        let ([low, high], []) = (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) else {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`clip` takes two bounds, the lowest and the highest value",
                "wrong arguments",
                Some("for example `a.clip(0.0, 1.0)`"),
            );
        };
        let mut float_bound = false;
        for bound in [*low, *high] {
            let found = self.expression(bound, Some(element));
            match found.kind(self.db) {
                TypeKind::Primitive(Primitive::Integer(_)) => {}
                TypeKind::Primitive(Primitive::Float(_)) => float_bound = true,
                _ if relations::is_open(self.db, found) => {}
                _ => {
                    let message = format!(
                        "a bound of `clip` is a whole number or a float, found `{}`",
                        self.show(found)
                    );
                    self.lowerer.error(bound, &message, "not a number", None);
                }
            }
        }
        let TypeKind::Array { element, rank } = *base.kind(self.db) else {
            return base;
        };
        let whole = matches!(
            element.kind(self.db),
            TypeKind::Primitive(Primitive::Integer(_))
        );
        if whole && float_bound {
            let float = Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)));
            return Type::new(
                self.db,
                TypeKind::Array {
                    element: float,
                    rank,
                },
            );
        }
        base
    }

    /// `a.round(decimals)` or `a.round(decimals=d)`: `decimals` is a whole number.
    fn round_to(&mut self, node: NodeId, base: Type<'db>, arguments: &Arguments) -> Type<'db> {
        let decimals = match (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            (&[decimals], []) => Some(decimals),
            (&[], &[(keyword, decimals)]) if self.tree.text(keyword, self.text) == "decimals" => {
                Some(decimals)
            }
            _ => None,
        };
        let Some(decimals) = decimals else {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`round` takes one whole number, the decimal places to keep",
                "wrong arguments",
                Some("for example `a.round(2)`, or `a.round(-1)` for tens"),
            );
        };
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        let found = self.expression(decimals, Some(int));
        self.expect(decimals, int, found, "the decimal places are");
        base
    }

    /// `a.nonzero()`, on a rank-1 array only.
    fn nonzero(&mut self, node: NodeId, base: Type<'db>, arguments: &Arguments) -> Type<'db> {
        let rank = match base.kind(self.db) {
            TypeKind::Array { rank, .. } => *rank,
            _ => 0,
        };
        if !arguments.positional.is_empty() || !arguments.keywords.is_empty() {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`nonzero` takes no arguments",
                "wrong arguments",
                None,
            );
        }
        if rank != 1 {
            let message = format!(
                "`nonzero` is built for one dimension only, found `{}`",
                self.show(base)
            );
            return self.lowerer.error(
                node,
                &message,
                "not rank 1",
                Some("loop over the rows and call `nonzero` on each"),
            );
        }
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        let positions = Type::new(
            self.db,
            TypeKind::Array {
                element: int,
                rank: 1,
            },
        );
        Type::new(self.db, TypeKind::Tuple(vec![positions]))
    }
}

/// What the three methods take, for messages.
const NUMPY_METHODS: &str = "`clip` and `round` take arrays of whole numbers or floats, and \
                             `nonzero` those and arrays of `bool`s";
