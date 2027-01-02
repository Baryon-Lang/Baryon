//! Whole-array arithmetic and the matrix product (language reference, "Arrays"):
//!
//! - Arithmetic works element by element on two arrays, or on an array and a number; the number
//!   mixing rules apply to the elements. Two arrays broadcast as `NumPy`'s do (roadmap 3.9): the
//!   result has the higher rank of the two, and for `Fixed` arrays each dimension, lined up from
//!   the last, must have the same length in both or 1 in one, which is checked here. `Array`
//!   lengths are checked when the line runs.
//! - A comparison, `a > b` or `a == 2.0`, compares element by element and gives an array of
//!   `bool`s of the broadcast shape, as `NumPy`'s does (roadmap 3.13.1). `&`, `|`, `^` and `~`
//!   combine such arrays, and integer arrays, element by element. `<<` and `>>` are not
//!   element-wise, and are an error on an array.
//! - A call of an `@elementwise` library function with an array argument (decision 0073) gives
//!   an array of the shape its array arguments broadcast to, as `+` gives, whose element is
//!   what the function returns.
//! - `a @ b` is the matrix product of two rank-2 arrays, of a matrix and a vector, or of a
//!   vector and a matrix.

use super::Body;
use crate::traits::Trait;
use syntax::{NodeId, Operator};
use types::{Callee, Primitive, Shape, Type, TypeKind};

impl<'db> Body<'db> {
    /// Whether `target` is a library function marked `@elementwise`.
    pub(super) fn is_elementwise(&self, target: &Callee<'db>) -> bool {
        matches!(target, Callee::Function(item)
            if crate::elementwise::is_elementwise(self.db, item.file(self.db), item.name(self.db)))
    }

    /// The element type of an array, or `ty` itself for anything else.
    pub(super) fn element_of(&self, ty: Type<'db>) -> Type<'db> {
        match ty.kind(self.db) {
            TypeKind::Array { element, .. } | TypeKind::Fixed { element, .. } => *element,
            _ => ty,
        }
    }

    /// The type of a call that gives `returns` for numbers, given arguments of types `found`:
    /// `returns` itself unless the function is `@elementwise`, `each`, and an argument is an
    /// array; then an array of `returns` of the shape the array arguments broadcast to.
    pub(super) fn applied(
        &mut self,
        node: NodeId,
        callee: &str,
        returns: Type<'db>,
        found: &[Type<'db>],
        each: bool,
    ) -> Type<'db> {
        let arrays: Vec<Type<'db>> = found
            .iter()
            .copied()
            .filter(|&ty| self.is_any_array(ty))
            .collect();
        let Some((&first, rest)) = arrays.split_first().filter(|_| each) else {
            return returns;
        };
        let mut shape = first;
        for &next in rest {
            shape = self
                .array_operation(node, callee, shape, next, |_, _, _| returns)
                .unwrap_or(shape);
        }
        let kind = match shape.kind(self.db) {
            &TypeKind::Array { rank, .. } => TypeKind::Array {
                element: returns,
                rank,
            },
            TypeKind::Fixed { shape, .. } => TypeKind::Fixed {
                element: returns,
                shape: shape.clone(),
            },
            _ => return shape,
        };
        Type::new(self.db, kind)
    }

    /// `left op right` where at least one side is an array, or `None` when neither is.
    pub(super) fn array_arithmetic(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Type<'db>,
        right: Type<'db>,
    ) -> Option<Type<'db>> {
        let symbol = operator.symbol();
        if operator == Operator::MatrixMultiply {
            return Some(self.matrix_product(node, left, right));
        }
        if matches!(operator, Operator::LeftShift | Operator::RightShift)
            && (self.is_any_array(left) || self.is_any_array(right))
        {
            return Some(self.array_shift(node, symbol));
        }
        if !matches!(
            operator,
            Operator::Add
                | Operator::Subtract
                | Operator::Multiply
                | Operator::Divide
                | Operator::FloorDivide
                | Operator::Modulo
                | Operator::Power
                | Operator::BitAnd
                | Operator::BitOr
                | Operator::BitXor
        ) {
            return None;
        }
        self.array_operation(node, symbol, left, right, |body, a, b| {
            body.combine(node, operator, a, b)
        })
    }

    /// Reports `<<` or `>>`, `symbol`, with an array on either side (roadmap 1.9.64). The
    /// language reference lists the element-wise operators, and the shifts are not among them:
    /// building them element by element, as `NumPy` does, is idea I.69.
    fn array_shift(&mut self, node: NodeId, symbol: &str) -> Type<'db> {
        let message = format!("`{symbol}` does not apply to arrays");
        self.lowerer.error(
            node,
            &message,
            "an array",
            Some("a shift applies to single whole numbers: shift each element in a loop"),
        )
    }

    /// `left operator right` for a comparison where at least one side is an array, or `None`
    /// when neither is: an array of `bool`s, one per pair of elements, of the shape the two
    /// broadcast to. The elements must compare as two single values would.
    pub(super) fn array_comparison(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Type<'db>,
        right: Type<'db>,
    ) -> Option<Type<'db>> {
        let symbol = operator.symbol();
        self.array_operation(node, symbol, left, right, |body, a, b| {
            if !body.compares_no_structs(node, symbol, (a, b)) {
                body.comparable(node, operator, a, b);
            }
            Type::new(body.db, TypeKind::Primitive(Primitive::Bool))
        })
    }

    /// The type of an element-by-element operation, `symbol`, on `left` and `right`, where at
    /// least one is an array, or `None` when neither is. `element` gives the result's element
    /// type from the two operands' and reports elements that do not combine.
    pub(super) fn array_operation(
        &mut self,
        node: NodeId,
        symbol: &str,
        left: Type<'db>,
        right: Type<'db>,
        mut element: impl FnMut(&mut Self, Type<'db>, Type<'db>) -> Type<'db>,
    ) -> Option<Type<'db>> {
        use TypeKind::{Array, Fixed};
        if self.works_on_no_vectors(node, symbol, (left, right)) {
            return Some(self.lowerer.unknown());
        }
        let scalar = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Primitive(_));
        let result = match (left.kind(self.db), right.kind(self.db)) {
            (
                Array {
                    element: a,
                    rank: m,
                },
                Array {
                    element: b,
                    rank: n,
                },
            ) => {
                let (a, b, rank) = (*a, *b, *m.max(n));
                let element = element(self, a, b);
                Array { element, rank }
            }
            (
                Fixed {
                    element: a,
                    shape: s,
                },
                Fixed {
                    element: b,
                    shape: t,
                },
            ) => {
                let Some(shape) = broadcast(s, t) else {
                    return Some(self.shape_error(node, symbol, left, right));
                };
                let (a, b) = (*a, *b);
                let element = element(self, a, b);
                Fixed { element, shape }
            }
            (Array { element: a, rank }, _) if scalar(right) => {
                let (a, rank) = (*a, *rank);
                let element = element(self, a, right);
                Array { element, rank }
            }
            (_, Array { element: b, rank }) if scalar(left) => {
                let (b, rank) = (*b, *rank);
                let element = element(self, left, b);
                Array { element, rank }
            }
            (Fixed { element: a, shape }, _) if scalar(right) => {
                let (a, shape) = (*a, shape.clone());
                let element = element(self, a, right);
                Fixed { element, shape }
            }
            (_, Fixed { element: b, shape }) if scalar(left) => {
                let (b, shape) = (*b, shape.clone());
                let element = element(self, left, b);
                Fixed { element, shape }
            }
            (Array { .. } | Fixed { .. }, _) | (_, Array { .. } | Fixed { .. }) => {
                return Some(self.shape_error(node, symbol, left, right));
            }
            _ => return None,
        };
        Some(Type::new(self.db, result))
    }

    /// Whether both types are `Array`s whose element is one type parameter bounded by `Float`, so
    /// every instance multiplies matrices of `f32` or of `f64` (roadmap 3.10.16).
    pub(super) fn float_arrays(&self, left: Type<'db>, right: Type<'db>) -> bool {
        match (left.kind(self.db), right.kind(self.db)) {
            (TypeKind::Array { element, .. }, TypeKind::Array { element: other, .. }) => {
                element == other && self.trait_of(*element) == Some(Trait::Float)
            }
            _ => false,
        }
    }

    /// `a @ b`: the matrix product of two matrices, of a matrix and a vector, or of a vector
    /// and a matrix.
    pub(super) fn matrix_product(
        &mut self,
        node: NodeId,
        left: Type<'db>,
        right: Type<'db>,
    ) -> Type<'db> {
        use TypeKind::{Array, Fixed};
        if self.works_on_no_vectors(node, "@", (left, right)) {
            return self.lowerer.unknown();
        }
        let product = match (left.kind(self.db), right.kind(self.db)) {
            (
                Array {
                    element: a,
                    rank: 2,
                },
                Array { element: b, rank },
            ) if *rank <= 2 => {
                let (a, b, rank) = (*a, *b, *rank);
                let element = self.combine(node, Operator::Multiply, a, b);
                Some(Array { element, rank })
            }
            (
                Array {
                    element: a,
                    rank: 1,
                },
                Array {
                    element: b,
                    rank: 2,
                },
            ) => {
                let (a, b) = (*a, *b);
                let element = self.combine(node, Operator::Multiply, a, b);
                Some(Array { element, rank: 1 })
            }
            (
                Fixed {
                    element: a,
                    shape: s,
                },
                Fixed {
                    element: b,
                    shape: t,
                },
            ) if s.rank() <= 2
                && t.rank() <= 2
                && s.rank() + t.rank() >= 3
                && s.lengths()[s.rank() - 1] == t.lengths()[0] =>
            {
                let mut lengths = s.lengths()[..s.rank() - 1].to_vec();
                lengths.extend_from_slice(&t.lengths()[1..]);
                let (a, b) = (*a, *b);
                let element = self.combine(node, Operator::Multiply, a, b);
                Shape::new(lengths).map(|shape| Fixed { element, shape })
            }
            _ => None,
        };
        match product {
            Some(kind) => Type::new(self.db, kind),
            None => self.shape_error(node, "@", left, right),
        }
    }

    /// `a.dot(b)` of two vectors of one type: the type of their elements. `bool`s are refused,
    /// as `@` refuses them: `NumPy` gives a `bool` there, true where any pair is.
    pub(super) fn dot_product(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        element: Type<'db>,
        other: NodeId,
    ) -> Type<'db> {
        let found = self.expression(other, Some(base));
        self.expect(other, base, found, "the dot product needs");
        if !matches!(base.kind(self.db), TypeKind::Array { rank: 1, .. })
            && !matches!(base.kind(self.db), TypeKind::Fixed { shape, .. } if shape.rank() == 1)
        {
            let message = format!("`dot` needs a vector, found `{}`", self.show(base));
            let hint = "for a matrix product, use `@`";
            return self.lowerer.error(node, &message, "not rank 1", Some(hint));
        }
        if matches!(element.kind(self.db), TypeKind::Primitive(Primitive::Bool)) {
            let message = "`dot` needs numbers, found an array of `bool`s";
            let hint = "`(a & b).any()` tells whether both are true anywhere, and \
                        `(a & b).sum()` counts where";
            return self.lowerer.error(node, message, "not numbers", Some(hint));
        }
        element
    }

    /// Reports two operands whose ranks or shapes do not match.
    fn shape_error(
        &mut self,
        node: NodeId,
        symbol: &str,
        left: Type<'db>,
        right: Type<'db>,
    ) -> Type<'db> {
        let message = format!(
            "`{symbol}` cannot combine `{}` and `{}`",
            self.show(left),
            self.show(right)
        );
        let fixed = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Fixed { .. });
        let array = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Array { .. });
        let hint = if symbol == "@" {
            "`@` multiplies a matrix by a matrix or a vector whose lengths match"
        } else if fixed(left) && fixed(right) {
            "two `Fixed` arrays combine when, in each dimension counted from the last, their lengths are equal or one of them is 1"
        } else if (fixed(left) || array(left)) && (fixed(right) || array(right)) {
            "an `Array` and a `Fixed` array do not combine"
        } else {
            "combine two arrays, or an array and a single number"
        };
        self.lowerer
            .error(node, &message, "shapes do not match", Some(hint))
    }
}

/// The shape two `Fixed` shapes broadcast to, as `NumPy` broadcasts: lined up from the last
/// dimension, each pair of lengths is equal or one of them is 1, and a missing dimension counts
/// as 1. `None` when they do not broadcast.
fn broadcast(left: &Shape, right: &Shape) -> Option<Shape> {
    let (left, right) = (left.lengths(), right.lengths());
    let rank = left.len().max(right.len());
    let length = |lengths: &[u64], dimension: usize| {
        (dimension + lengths.len())
            .checked_sub(rank)
            .map_or(1, |position| lengths[position])
    };
    let mut lengths = Vec::with_capacity(rank);
    for dimension in 0..rank {
        let (a, b) = (length(left, dimension), length(right, dimension));
        lengths.push(match (a, b) {
            _ if a == b => a,
            (1, other) | (other, 1) => other,
            _ => return None,
        });
    }
    Shape::new(lengths)
}
