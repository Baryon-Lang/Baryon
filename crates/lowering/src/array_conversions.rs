//! `a.astype(dtype)`, the elements of an array converted to another number type (language
//! reference, "Converting elements" in the chapter on ranges of arrays, roadmap 1.14.7).
//!
//! A conversion to a float type is written as a whole-array expression, which array expansion
//! joins with the expression or the reduction that reads it, so `mask.astype(f64).sum()` stores no
//! array (roadmap 3.13.54). The others, to an integer or to a shorter float, are a loop nest that
//! stores a new array.

use crate::builder::Builder;
use mir::{BinaryOperator, Elementwise, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// `a.astype(dtype)` on an `Array`, into `place`: a new array of `a`'s lengths, then a loop
    /// nest that converts each element as the call `dtype(x)` does (decision 0014), so a value
    /// the new type cannot hold panics. The same type is a copy, as `NumPy` copies. A conversion
    /// that [`as_floats`](Self::as_floats) can write is a whole-array expression instead, so
    /// `a.astype(f64).sum()` stores no array.
    pub(crate) fn array_astype(&mut self, place: Place, array: NodeId, node: NodeId) {
        let (from, to) = (self.ty(array), self.ty(node));
        let target = self.element(to);
        if self.element(from) == target {
            return self.array_copy(place, array, node);
        }
        let source = self.borrow(array);
        if let Some(floats) = self.as_floats(&source, self.element(from), target) {
            return self.assign(place, Rvalue::Elementwise(Box::new(floats)), node);
        }
        let lengths: Vec<Operand<'db>> = (0..self.rank(from))
            .map(|dimension| self.length(&source, from, dimension, node))
            .collect();
        let result = self.temporary(to, node);
        self.assign(
            Place::from(result),
            Rvalue::NewArray(to, lengths.clone()),
            node,
        );
        self.loop_nest(&lengths, &mut Vec::new(), node, &mut |builder, indices| {
            let index = Projection::Index(indices.to_vec());
            let value = Operand::Copy(source.clone().project(index.clone()));
            let converted = Rvalue::Convert(value, target);
            builder.assign(Place::from(result).project(index), converted, node);
        });
        let moved = self.take(Place::from(result), to);
        self.assign(place, Rvalue::Use(moved), node);
    }

    /// The elements of the array at `source`, of type `from`, as the float type `to`, written as
    /// the whole-array expression `1.0 * a`: array expansion converts each element to the type of
    /// the `1.0`, and multiplying by it changes no value. An expression is what array expansion
    /// can join with the one that reads it, without storing it (decision 0041). `None` for a
    /// conversion the product does not make: to an integer, or from a float to a shorter one.
    pub(crate) fn as_floats(
        &self,
        source: &Place,
        from: Type<'db>,
        to: Type<'db>,
    ) -> Option<Elementwise<'db>> {
        let TypeKind::Primitive(Primitive::Float(wide)) = to.kind(self.db) else {
            return None;
        };
        let holds = match from.kind(self.db) {
            TypeKind::Primitive(Primitive::Bool | Primitive::Integer(_)) => true,
            TypeKind::Primitive(Primitive::Float(short)) => short.bits() < wide.bits(),
            _ => false,
        };
        holds.then(|| {
            Elementwise::Binary(
                BinaryOperator::Multiply,
                Box::new(Elementwise::Leaf(Operand::Constant(
                    self.number_constant(to, 1),
                ))),
                Box::new(Elementwise::Leaf(Operand::Copy(source.clone()))),
            )
        })
    }
}
