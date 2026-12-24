//! Reductions along one axis (roadmap 3.9): `a.sum(axis=k)`, `a.min(axis=k)` and
//! `a.max(axis=k)` on an `Array` or a `Fixed` array, with `NumPy`'s names and results.
//!
//! The axis can also be a tuple of axes written out, `a.sum(axis=(0, 2))`, each entry a
//! constant as one axis is and no axis named twice (roadmap 1.14.19). The result drops every
//! axis named, and is one element when all are.
//!
//! The axis is a constant whole number, written as a literal, a negated literal or the name of a
//! `Final` constant, since the result's rank depends on it. As in `NumPy`, `-1` is the last axis
//! and an axis outside the array's rank is an error. The result drops that axis: an
//! `Array[T, R - 1]`, a `Fixed` array without that length, or one `T` when the array has rank 1,
//! the same as `a.sum()`. A sum of `bool` elements counts the `True` ones, an `int`, along an
//! axis or not, as in `NumPy`.
//!
//! `keepdims=True` (roadmap 1.14.19) keeps each reduced axis with length 1, as `NumPy`'s does, so
//! the result has the array's rank and broadcasts against it. It is written `True` or `False`,
//! for the same reason the axis is a constant, and it is built for an `Array`.

use super::Body;
use super::calls::Arguments;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Integer, Primitive, Shape, Type, TypeKind, Value};

/// What a reduction along an axis takes, for its messages.
const AXIS: &str = "the axis is a constant whole number, such as `a.sum(axis=0)` or \
                    `a.max(axis=-1)` for the last";

impl<'db> Body<'db> {
    /// The axis and `keepdims` arguments of `a.sum(...)`, `a.min(...)` or `a.max(...)`, each
    /// `None` when not given: at most one positional argument, the axis, and the keywords `axis`
    /// and `keepdims`. `None` for any other arguments.
    fn reduction_arguments(
        &self,
        arguments: &Arguments,
    ) -> Option<(Option<NodeId>, Option<NodeId>)> {
        let mut axis = match arguments.positional.as_slice() {
            [] => None,
            [axis] => Some(*axis),
            _ => return None,
        };
        let mut keepdims = None;
        for &(keyword, value) in &arguments.keywords {
            match self.tree.text(keyword, self.text) {
                "axis" if axis.is_none() => axis = Some(value),
                "keepdims" if keepdims.is_none() => keepdims = Some(value),
                _ => return None,
            }
        }
        Some((axis, keepdims))
    }

    /// `a.sum(...)`, `a.min(...)` or `a.max(...)` with arguments, on `base`, an array whose
    /// reduction has the type `element`, called `name`: along an axis, with `keepdims`, or both.
    pub(super) fn axis_or_whole(
        &mut self,
        node: NodeId,
        (base, element): (Type<'db>, Type<'db>),
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let Some((axis, keepdims)) = self.reduction_arguments(arguments) else {
            return self.axis_reduction(node, (base, element), name, None, arguments);
        };
        let reduced = match axis {
            Some(_) => self.axis_reduction(node, (base, element), name, axis, arguments),
            None => element,
        };
        self.kept(base, reduced, keepdims)
    }

    /// The type of a reduction of the array `base` once `keepdims`, the argument of that name if
    /// there is one, is applied to `reduced`, the type without it. `keepdims=True` gives an
    /// `Array` of `base`'s rank, each reduced axis kept with length 1; `False`, or no argument,
    /// gives `reduced`.
    pub(super) fn kept(
        &mut self,
        base: Type<'db>,
        reduced: Type<'db>,
        keepdims: Option<NodeId>,
    ) -> Type<'db> {
        let Some(keepdims) = keepdims else {
            return reduced;
        };
        let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        self.expression(keepdims, Some(boolean));
        let element = match reduced.kind(self.db) {
            TypeKind::Unknown => return reduced,
            TypeKind::Array { element, .. } => *element,
            _ => reduced,
        };
        match (self.tree.kind(keepdims), base.kind(self.db)) {
            (SyntaxKind::False, _) => reduced,
            (SyntaxKind::True, TypeKind::Array { rank, .. }) => {
                let rank = *rank;
                Type::new(self.db, TypeKind::Array { element, rank })
            }
            (SyntaxKind::True, _) => {
                let message = format!("`keepdims=True` on `{}` is not built", self.show(base));
                self.lowerer.error(
                    keepdims,
                    &message,
                    "not an `Array`",
                    Some("a `Fixed` array reduces without `keepdims`, or with `keepdims=False`"),
                )
            }
            _ => self.lowerer.error(
                keepdims,
                "`keepdims` must be written `True` or `False`",
                "not `True` or `False`",
                Some("the result's rank depends on `keepdims`, so the compiler must know it"),
            ),
        }
    }

    /// `a.sum(axis=k)`, `a.min(axis=k)` or `a.max(axis=k)` on `base`, an array with `element`
    /// type, called `name`: the array of reductions along axis `k`. `axis` is the axis argument,
    /// or `None` for arguments the method does not take, which this reports.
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
        let positions = match self.axis_positions(axis, rank, &shown) {
            Ok(positions) => positions,
            Err(failed) => return failed,
        };
        let left = rank - i64::try_from(positions.len()).unwrap_or(rank);
        if left == 0 {
            return element;
        }
        let kind = match base.kind(self.db) {
            TypeKind::Fixed { shape, .. } => {
                let lengths = shape.lengths().iter().enumerate();
                let lengths = lengths.filter(|(axis, _)| !positions.contains(axis));
                match Shape::new(lengths.map(|(_, length)| *length).collect()) {
                    Some(shape) => TypeKind::Fixed { element, shape },
                    None => return self.lowerer.unknown(),
                }
            }
            _ => TypeKind::Array {
                element,
                rank: u32::try_from(left).unwrap_or(1),
            },
        };
        Type::new(self.db, kind)
    }

    /// The axes the argument `axis` names in something with `rank` axes that `shown` names in a
    /// message: one constant, or a tuple of them written out, `(0, 1)`, as `NumPy` takes
    /// (roadmap 1.14.19). A tuple names each axis once and at least one. Every error is
    /// reported here, and its type is the `Err`.
    fn axis_positions(
        &mut self,
        axis: NodeId,
        rank: i64,
        shown: &str,
    ) -> Result<Vec<usize>, Type<'db>> {
        if self.tree.kind(axis) != SyntaxKind::Tuple {
            return Ok(vec![self.constant_axis(axis, rank, shown, AXIS)?]);
        }
        let entries: Vec<NodeId> = self.tree.children_with(axis, Role::Item).collect();
        let mut positions = Vec::new();
        let mut failed = None;
        for &entry in &entries {
            match self.constant_axis(entry, rank, shown, AXIS) {
                Ok(position) if positions.contains(&position) => {
                    failed = Some(self.lowerer.error(
                        entry,
                        &format!("axis {position} is named twice"),
                        "named before",
                        Some("a tuple of axes names each axis once, as in NumPy"),
                    ));
                }
                Ok(position) => positions.push(position),
                Err(error) => failed = Some(error),
            }
        }
        if entries.is_empty() {
            failed = Some(self.lowerer.error(
                axis,
                "a tuple of axes must name an axis",
                "no axes",
                Some("leave the axis out to reduce the whole array"),
            ));
        }
        failed.map_or(Ok(positions), Err)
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

    /// The type a sum or a product of elements of type `element` gives: `int` for `bool`,
    /// counting the `True` elements (roadmap 1.9.36), and for a signed integer, `u64` for an
    /// unsigned one, so that the sum of a 16-bit image does not wrap round, all as in `NumPy`
    /// (decision 0122); and `element` itself otherwise. `min` and `max` keep the element type.
    pub(super) fn summed(&self, element: Type<'db>) -> Type<'db> {
        let wide = match element.kind(self.db) {
            TypeKind::Primitive(Primitive::Bool) => Integer::I64,
            TypeKind::Primitive(Primitive::Integer(integer)) if integer.is_signed() => Integer::I64,
            TypeKind::Primitive(Primitive::Integer(_)) => Integer::U64,
            _ => return element,
        };
        Type::new(self.db, TypeKind::Primitive(Primitive::Integer(wide)))
    }
}

/// "axis" or "axes", for `rank` of them in a message.
pub(super) fn axes_word(rank: i64) -> &'static str {
    if rank == 1 { "axis" } else { "axes" }
}
