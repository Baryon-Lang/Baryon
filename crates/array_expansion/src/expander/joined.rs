//! One loop in place of a nest where the elements lie next to each other.
//!
//! A nest over an array of a thousand rows of three runs its innermost loop a thousand times for
//! three elements, too few for LLVM to compute several at once. When every array of the statement
//! lies in one piece, row after row, the nest visits memory as one loop over all the elements
//! does. So it gets other lengths when the program runs: 1 for each outer dimension, and the
//! number of elements for the innermost. No loop is written twice, the elements are computed in
//! the same order, and an overflow stops the program at the same one.

use super::Expander;
use crate::leaves::ArrayLeaf;
use crate::place_types::Shape;
use mir::{BinaryOperator, Constant, Operand, Place, Rvalue};
use types::{Type, TypeKind};

impl<'db> Expander<'_, '_, 'db> {
    /// The lengths for the plain nest that fills `target`, of the shape `lengths`, from `leaves`:
    /// `lengths` themselves, or, where the arrays turn out to lie in one piece, the ones that make
    /// the innermost loop run over every element.
    ///
    /// Cost: a few comparisons before the nest for each array and dimension, and none for one
    /// dimension or where an array is `Fixed` or has fewer dimensions than the result.
    pub(super) fn joined_lengths(
        &mut self,
        lengths: &[Operand<'db>],
        leaves: &[ArrayLeaf<'db>],
        target: &Place,
    ) -> Vec<Operand<'db>> {
        let rank = lengths.len();
        let mut arrays = vec![target];
        for leaf in leaves {
            if !arrays.contains(&&leaf.place) {
                arrays.push(&leaf.place);
            }
        }
        let joinable = arrays.iter().all(|place| {
            let array = self.place_type(place).and_then(|ty| self.types.array(ty));
            array.is_some_and(|(element, shape)| {
                matches!(element.kind(self.db), TypeKind::Primitive(_))
                    && matches!(shape, Shape::Runtime(own) if own as usize == rank)
            })
        });
        if rank < 2 || !joinable {
            return lengths.to_vec();
        }
        // The stride each dimension has in an array in one piece.
        let mut stride = Operand::Constant(Constant::integer(self.i64, 1));
        let mut joined: Option<Operand<'db>> = None;
        for (dimension, length) in lengths.iter().enumerate().rev() {
            let dimension = u32::try_from(dimension).unwrap_or(u32::MAX);
            for place in &arrays {
                let own = self.local(self.i64);
                self.assign(own.into(), Rvalue::Stride((*place).clone(), dimension));
                let bool = self.bool();
                let own = Operand::Copy(own.into());
                let mut fits = self.computed(BinaryOperator::Equal, own, stride.clone(), bool);
                if let Some(others) = joined {
                    fits = self.computed(BinaryOperator::BitAnd, others, fits, bool);
                }
                joined = Some(fits);
            }
            stride = self.computed(BinaryOperator::Multiply, stride, length.clone(), self.i64);
        }
        let Some(joined) = joined else {
            return lengths.to_vec();
        };
        let chosen: Vec<_> = lengths.iter().map(|_| self.local(self.i64)).collect();
        let (outer, last) = (rank - 1, stride);
        let one = Operand::Constant(Constant::integer(self.i64, 1));
        self.choose(
            joined,
            |this| {
                for local in &chosen[..outer] {
                    this.assign((*local).into(), Rvalue::Use(one.clone()));
                }
                this.assign(chosen[outer].into(), Rvalue::Use(last));
            },
            |this| {
                for (local, length) in chosen.iter().zip(lengths) {
                    this.assign((*local).into(), Rvalue::Use(length.clone()));
                }
            },
        );
        chosen
            .into_iter()
            .map(|local| Operand::Copy(local.into()))
            .collect()
    }

    /// `left operator right`, of type `ty`, in a new local.
    fn computed(
        &mut self,
        operator: BinaryOperator,
        left: Operand<'db>,
        right: Operand<'db>,
        ty: Type<'db>,
    ) -> Operand<'db> {
        let result = self.local(ty);
        self.assign(result.into(), Rvalue::Binary(operator, left, right));
        Operand::Copy(result.into())
    }
}
