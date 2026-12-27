//! Sums of whole arrays of integers of 8 and 16 bits, added a block at a time.
//!
//! The sum is an `i64` or `u64`. On x86-64 a processor adds two of those at once, or four `i32`s,
//! and has no quick way from 16 bits to 64: 8,000,000 `i16`s took from 3 to 8 ms, more in one
//! program than in another. So a block of [`BLOCK`] elements is added up in an `i32`, which cannot
//! overflow, and each block's sum is added to the whole, in 0.7 ms (roadmap 3.13.54). Masks are
//! left to the plain loop, which counts 8,000,000 `bool`s in 1.5 ms where this one takes 2.1.

use crate::builder::Builder;
use mir::{BinaryOperator, Constant, Local, Operand, Place, Projection, Rvalue, TerminatorKind};
use syntax::NodeId;
use types::{Integer, Primitive, Type, TypeKind};

/// How many elements are added up in an `i32`: 2¹⁵ of at most 2¹⁶ - 1 give less than 2³¹.
const BLOCK: i128 = 1 << 15;

/// The length below which a row is added in 64 bits one by one, which is quicker for so few: 8
/// elements take 1.6 ns, and 7 in a block.
const FEW: i128 = 64;

impl<'db> Builder<'db> {
    /// Whether [`add_in_blocks`](Self::add_in_blocks) adds an array of type `ty` with elements of
    /// type `element`: not a `Fixed` one, which is small, nor a mask.
    pub(crate) fn adds_in_blocks(&self, ty: Type<'db>, element: Type<'db>) -> bool {
        !matches!(ty.kind(self.db), TypeKind::Fixed { .. })
            && element != self.boolean_type()
            && self.is_short(element)
    }

    /// Whether `element` is `bool` or an integer type of at most 16 bits.
    pub(crate) fn is_short(&self, element: Type<'db>) -> bool {
        match element.kind(self.db) {
            TypeKind::Primitive(Primitive::Bool) => true,
            TypeKind::Primitive(Primitive::Integer(integer)) => integer.bits() <= 16,
            _ => false,
        }
    }

    /// Adds every element of the array at `source`, of type `element`, to the 64-bit integer
    /// `total`. `lengths` are the array's. Cost: one pass over the array.
    pub(crate) fn add_in_blocks(
        &mut self,
        total: Local,
        (source, element): (&Place, Type<'db>),
        lengths: &[Operand<'db>],
        node: NodeId,
    ) {
        let Some((row, outer)) = lengths.split_last() else {
            return;
        };
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let int = self.int_type();
        let narrow = TypeKind::Primitive(Primitive::Integer(Integer::I32));
        let narrow = Type::new(self.db, narrow);
        let counted = self.local_type(total);
        self.loop_nest(outer, &mut Vec::new(), node, &mut |builder, indices| {
            let first = builder.zero_index(node);
            let end = builder.temporary(int, node);
            builder.assign(Place::from(end), Rvalue::Use(row.clone()), node);
            let (few, many) = (builder.new_block(), builder.new_block());
            let done = builder.new_block();
            let limit = Operand::Constant(Constant::integer(int, FEW));
            let short = (BinaryOperator::Less, copy(end), &limit);
            builder.branch_if(short, (few, many), node);
            builder.start(few);
            builder.stretch_loop((first, end, 1), node, &mut |builder, index| {
                let mut at = indices.to_vec();
                at.push(index);
                let value = source.clone().project(Projection::Index(at));
                let value = builder.as_term(value, element, counted, node);
                let sum = Rvalue::Binary(BinaryOperator::Add, copy(total), value);
                builder.assign(Place::from(total), sum, node);
            });
            builder.terminate(TerminatorKind::Goto(done), node);
            builder.start(many);
            builder.stretch_loop((first, end, BLOCK), node, &mut |builder, start| {
                let stop = builder.temporary(int, node);
                let size = Operand::Constant(Constant::integer(int, BLOCK));
                let sum = Rvalue::Binary(BinaryOperator::Add, copy(start), size);
                builder.assign(Place::from(stop), sum, node);
                let (shorten, add) = (builder.new_block(), builder.new_block());
                let past = (BinaryOperator::Greater, copy(stop), &copy(end));
                builder.branch_if(past, (shorten, add), node);
                builder.start(shorten);
                builder.assign(Place::from(stop), Rvalue::Use(copy(end)), node);
                builder.terminate(TerminatorKind::Goto(add), node);
                builder.start(add);

                let block = builder.temporary(narrow, node);
                let zero = Operand::Constant(Constant::integer(narrow, 0));
                builder.assign(Place::from(block), Rvalue::Use(zero), node);
                builder.stretch_loop((start, stop, 1), node, &mut |builder, index| {
                    let mut at = indices.to_vec();
                    at.push(index);
                    let value = source.clone().project(Projection::Index(at));
                    let value = builder.as_term(value, element, narrow, node);
                    let sum = Rvalue::Binary(BinaryOperator::Add, copy(block), value);
                    builder.assign(Place::from(block), sum, node);
                });
                // An unsigned block's sum is not negative, so it converts as it is.
                let wide = builder.as_term(Place::from(block), narrow, counted, node);
                let sum = Rvalue::Binary(BinaryOperator::Add, copy(total), wide);
                builder.assign(Place::from(total), sum, node);
            });
            builder.terminate(TerminatorKind::Goto(done), node);
            builder.start(done);
        });
    }
}
