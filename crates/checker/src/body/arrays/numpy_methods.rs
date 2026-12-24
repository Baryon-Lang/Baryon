//! `NumPy`'s array methods `a.clip(lo, hi)`, `a.round(decimals)` and `a.nonzero()` (roadmap
//! 1.14.12), with `NumPy`'s names and results.
//!
//! - `a.clip(lo, hi)` on an `Array` of numbers of any rank gives a new array of its shape. The
//!   bounds are numbers, by position or as `min=` and `max=`, and either can be left out or
//!   written `None`; a float bound on whole numbers gives an array of `f64`, as `NumPy`
//!   promotes it.
//! - `a.round(decimals)`, or `decimals=`, on an `Array` of numbers of any rank gives a new
//!   array of its type. `a.round()` with no argument is the `arrays` module's.
//! - `a.nonzero()` on an `Array` of numbers or `bool`s of any rank gives a tuple of one
//!   `Array[int, 1]` for each dimension, the positions of the elements that are not zero, as
//!   `NumPy` gives (roadmap 1.14.24).
//!
//! Lowering writes `clip`, `round` and `nonzero` past rank 1 as loop nests and calls `nonzero` in
//! `<std>/arrays.byn`. Complex numbers are not taken: `NumPy` orders them by their real part
//! for `clip`, which no other comparison here does.

use crate::body::Body;
use crate::body::calls::Arguments;
use crate::body::relations;
use syntax::{NodeId, SyntaxKind};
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

    /// `a.clip(lo, hi)`: a lowest and a highest value, each a whole number or a float, by
    /// position or as `min=` and `max=`, as `NumPy` names them, or `lower=` and
    /// `upper=`, as pandas does. Either can be left out or written `None`, which leaves that side
    /// unbounded (roadmap 1.14.23).
    fn clip(
        &mut self,
        node: NodeId,
        (base, element): (Type<'db>, Type<'db>),
        arguments: &Arguments,
    ) -> Type<'db> {
        let Some(bounds) = self.clip_bounds(arguments) else {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`clip` takes a lowest and a highest value, by position or as `min=` and `max=`",
                "wrong arguments",
                Some("for example `a.clip(0.0, 1.0)`, `a.clip(None, 1.0)` or `a.clip(min=0.0)`"),
            );
        };
        let mut float_bound = false;
        // In the order the call computes them, as written (roadmap 1.9.1173).
        for position in self.source_order(&bounds) {
            let Some(bound) = bounds[position] else {
                continue;
            };
            if self.tree.kind(bound) == SyntaxKind::None {
                self.expression(bound, None);
                continue;
            }
            let found = self.expression(bound, Some(element));
            match found.kind(self.db) {
                TypeKind::Primitive(Primitive::Integer(_)) => {}
                TypeKind::Primitive(Primitive::Float(_)) => float_bound = true,
                _ if relations::is_unknown(self.db, found) => {}
                _ => {
                    // A type parameter's value may stand for any type, and its instance is not
                    // converted to the array's element type (roadmap 1.9.444).
                    let message = format!(
                        "a bound of `clip` is a whole number or a float, found `{}`",
                        self.show(found)
                    );
                    let hint = self.parameter_hint(found, &self.show(element));
                    self.lowerer
                        .error(bound, &message, "not a number", hint.as_deref());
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

    /// The lowest and highest value given to `clip`, by position or by the keywords `min` and
    /// `max`, or `None` when there are more than two, a keyword is another name, or a bound is
    /// given twice.
    fn clip_bounds(&self, arguments: &Arguments) -> Option<[Option<NodeId>; 2]> {
        if arguments.positional.len() > 2 {
            return None;
        }
        let mut bounds = [arguments.positional.first(), arguments.positional.get(1)]
            .map(Option::<&NodeId>::copied);
        for &(keyword, value) in &arguments.keywords {
            let slot = match self.tree.text(keyword, self.text) {
                "min" | "lower" => 0,
                "max" | "upper" => 1,
                _ => return None,
            };
            if bounds[slot].replace(value).is_some() {
                return None;
            }
        }
        Some(bounds)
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

    /// `a.nonzero()`: a tuple of one `Array[int, 1]` for each of the array's dimensions.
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
        Type::new(
            self.db,
            TypeKind::Tuple(vec![positions; rank.max(1) as usize]),
        )
    }
}

/// What the three methods take, for messages.
const NUMPY_METHODS: &str = "`clip` and `round` take arrays of whole numbers or floats, and \
                             `nonzero` those and arrays of `bool`s";
