//! Reductions along one axis (roadmap 3.9): `a.sum(axis=k)`, `a.min(axis=k)` and
//! `a.max(axis=k)` on an `Array` or a `Fixed` array, with `NumPy`'s names and results.
//!
//! The axis is a constant whole number, written as a literal, a negated literal or the name of a
//! `Final` constant, since the result's rank depends on it. As in `NumPy`, `-1` is the last axis
//! and an axis outside the array's rank is an error. The result drops that axis: an
//! `Array[T, R - 1]`, a `Fixed` array without that length, or one `T` when the array has rank 1,
//! the same as `a.sum()`. A sum of `bool` elements counts the `True` ones, an `int`, along an
//! axis or not, as in `NumPy`.

use super::Body;
use super::calls::Arguments;
use syntax::{NodeId, Operator, SyntaxKind};
use types::{Integer, Primitive, Shape, Type, TypeKind, Value};

/// What a reduction along an axis takes, for its messages.
const AXIS: &str = "the axis is a constant whole number, such as `a.sum(axis=0)` or \
                    `a.max(axis=-1)` for the last";

impl<'db> Body<'db> {
    /// The axis argument of `a.sum(...)`, `a.min(...)` or `a.max(...)`: one positional
    /// argument or one `axis=` keyword. `None` when there is none, or when the arguments are
    /// anything else, which [`axis_reduction`](Self::axis_reduction) then reports.
    pub(super) fn axis_argument(&self, arguments: &Arguments) -> Option<NodeId> {
        match (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            ([axis], []) => Some(*axis),
            ([], [(name, axis)]) if self.tree.text(*name, self.text) == "axis" => Some(*axis),
            _ => None,
        }
    }

    /// `a.sum(axis=k)`, `a.min(axis=k)` or `a.max(axis=k)` on `base`, an array with `element`
    /// type, called `name`: the array of reductions along axis `k`. `axis` is the argument
    /// [`axis_argument`](Self::axis_argument) found, or `None` for other arguments.
    pub(super) fn axis_reduction(
        &mut self,
        node: NodeId,
        (base, element): (Type<'db>, Type<'db>),
        name: &str,
        axis: Option<NodeId>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let Some(axis) = axis else {
            self.untyped(arguments);
            let message = format!("`{name}` takes no arguments or one axis");
            return self
                .lowerer
                .error(node, &message, "wrong arguments", Some(AXIS));
        };
        let rank = match base.kind(self.db) {
            TypeKind::Array { rank, .. } => i64::from(*rank),
            TypeKind::Fixed { shape, .. } => i64::try_from(shape.rank()).unwrap_or(i64::MAX),
            _ => {
                self.expression(axis, None);
                return self.lowerer.unknown();
            }
        };
        let shown = format!(
            "`{}`, which has {rank} {}",
            self.show(base),
            axes_word(rank)
        );
        let position = match self.constant_axis(axis, rank, &shown, AXIS) {
            Ok(position) => position,
            Err(failed) => return failed,
        };
        let lengths = match base.kind(self.db) {
            TypeKind::Fixed { shape, .. } => Some(shape.lengths().to_vec()),
            _ => None,
        };
        if rank == 1 {
            return element;
        }
        let kind = match lengths {
            Some(mut lengths) => {
                lengths.remove(position);
                match Shape::new(lengths) {
                    Some(shape) => TypeKind::Fixed { element, shape },
                    None => return self.lowerer.unknown(),
                }
            }
            None => TypeKind::Array {
                element,
                rank: u32::try_from(rank - 1).unwrap_or(1),
            },
        };
        Type::new(self.db, kind)
    }

    /// The axis `axis` of something with `rank` axes, from 0, after checking that it is a
    /// constant whole number, a literal, a negated literal or a `Final` constant, with -1 the
    /// last axis, as `NumPy` counts. `shown` names what has the axes in a message, and `wanted`
    /// is the hint for an axis that is not a constant. Every error is reported here, and its
    /// type is the `Err`.
    pub(super) fn constant_axis(
        &mut self,
        axis: NodeId,
        rank: i64,
        shown: &str,
        wanted: &str,
    ) -> Result<usize, Type<'db>> {
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        let found = self.expression(axis, Some(int));
        self.expect(axis, int, found, "an axis is");
        let written = matches!(self.tree.kind(axis), SyntaxKind::Integer | SyntaxKind::Name)
            || (self.tree.kind(axis) == SyntaxKind::UnaryOperation
                && self.tree.node(axis).operator() == Operator::Negate);
        if !written {
            return Err(self.lowerer.error(
                axis,
                "the axis must be written as a constant",
                "not a constant",
                Some(wanted),
            ));
        }
        let Some(Value::Integer(given)) = self.lowerer.evaluate(axis) else {
            return Err(self.lowerer.unknown());
        };
        let position = if given < 0 { given + rank } else { given };
        if let Some(position) = Some(position)
            .filter(|position| (0..rank).contains(position))
            .and_then(|position| usize::try_from(position).ok())
        {
            return Ok(position);
        }
        let message = format!("axis {given} is out of range for {shown}");
        let hint = format!(
            "an array of rank {rank} has axes 0 to {}, or -{rank} to -1 counted from the last",
            rank - 1
        );
        Err(self
            .lowerer
            .error(axis, &message, "no such axis", Some(&hint)))
    }

    /// The type a sum of elements of type `element` gives: `int` for `bool`, counting the `True`
    /// elements as `NumPy` does (roadmap 1.9.36), and `element` itself otherwise. `min` and
    /// `max` keep the element type.
    pub(super) fn summed(&self, element: Type<'db>) -> Type<'db> {
        if matches!(element.kind(self.db), TypeKind::Primitive(Primitive::Bool)) {
            Type::new(
                self.db,
                TypeKind::Primitive(Primitive::Integer(Integer::I64)),
            )
        } else {
            element
        }
    }
}

/// "axis" or "axes", for `rank` of them in a message.
pub(super) fn axes_word(rank: i64) -> &'static str {
    if rank == 1 { "axis" } else { "axes" }
}
