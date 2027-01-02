//! Choosing elements of an `Array` of rank 2 or more with arrays beside other indices (roadmap
//! 1.14.80), as `NumPy` does: `a[rows, 0]`, `a[:, order]`, `a[rows, 1:3]` and, one element for
//! each pair, `a[i, j]`. Reading gives a new array; `a[rows, 0] = value`, one value or an array
//! that broadcasts, and `a[rows, 0] += x` write into `a`.
//!
//! The arrays that choose are rank-1 positions or masks, or lists of either. They go together:
//! each is as long as the others, or 1, and they make one dimension of the result. It stands
//! where the first of them stands, or first when a slice lies between two of them; a single
//! integer counts as one of them for this, which is `NumPy`'s rule. Every slice, and every
//! dimension left out at the end, keeps a dimension of its own.
//!
//! Every position is checked before an element is read or written, so a position out of bounds
//! changes nothing. A mask is turned into the positions where it is `True` first.

use crate::builder::Builder;
use crate::chosen_stores::Source;
use mir::{BinaryOperator, Constant, Local, Operand, Place, Projection, Rvalue, SliceIndex};
use syntax::{Flags, NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

/// How one dimension of the array is read.
enum Along<'db> {
    /// At one index, which makes no dimension.
    At(Local),
    /// From `start` by `step`, along the dimension `axis` of the result.
    Range {
        /// The first index read.
        start: Local,
        /// The distance between two indices read, or `None` for a whole dimension, whose index is
        /// the result's.
        step: Option<Local>,
        /// The dimension of the result.
        axis: usize,
    },
    /// At the positions in an array, along the dimension that the arrays make together.
    Chosen {
        /// The rank-1 `i64` array of positions, all within the dimension.
        by: Place,
        /// 1, or 0 when `by` has one position for all; `None` when it is the only array.
        step: Option<Operand<'db>>,
    },
}

/// What arrays beside other indices choose from an `Array`.
pub(crate) struct Crossing<'db> {
    /// How each dimension of the array is read.
    along: Vec<Along<'db>>,
    /// The result's lengths.
    pub(crate) shape: Vec<Operand<'db>>,
    /// The dimension of the result that the choosing arrays make.
    axis: usize,
}

/// What is done for each element chosen: it gets the element's index in the array and its index in
/// the result.
type Element<'each, 'db> = &'each mut dyn FnMut(&mut Builder<'db>, Vec<Local>, &[Local]);

impl<'db> Builder<'db> {
    /// Whether the subscript `node` chooses from an array with an array or a list beside other
    /// indices, `a[rows, 0]`.
    pub(crate) fn chooses_beside(&self, node: NodeId) -> bool {
        let (Some(array), Some(index)) = (
            self.tree.child(node, Role::Value),
            self.tree.child(node, Role::Index),
        ) else {
            return false;
        };
        self.tree.kind(node) == SyntaxKind::Subscript
            && self.tree.kind(index) == SyntaxKind::Tuple
            && !self.tree.node(index).flags().contains(Flags::PARENTHESIZED)
            && matches!(self.ty(array).kind(self.db), TypeKind::Array { .. })
            && self
                .tree
                .children_with(index, Role::Item)
                .any(|part| self.is_position_array(part))
    }

    /// Whether the index `part` is an array or a list, rather than an integer or a slice.
    fn is_position_array(&self, part: NodeId) -> bool {
        !matches!(self.tree.kind(part), SyntaxKind::Slice | SyntaxKind::None)
            && matches!(
                self.ty(part).kind(self.db),
                TypeKind::Array { .. } | TypeKind::List(_)
            )
    }

    /// `value[index]` of [`chooses_beside`](Self::chooses_beside), into `place`. Cost: one
    /// allocation, one pass over the positions to check them, and one copy of each element.
    pub(crate) fn crossed_selection(
        &mut self,
        place: Place,
        (value, index): (NodeId, NodeId),
        node: NodeId,
    ) {
        let source = self.borrow(value);
        let crossing = self.crossing(&source, self.ty(value), index);
        let result = self.temporary(self.ty(node), node);
        self.gather_crossed(result, &source, &crossing, node);
        self.assign(place, Rvalue::Use(Operand::Move(Place::from(result))), node);
    }

    /// The elements `crossing` chooses from the array at `source`, into the new array `result`.
    pub(crate) fn gather_crossed(
        &mut self,
        result: Local,
        source: &Place,
        crossing: &Crossing<'db>,
        node: NodeId,
    ) {
        let new = Rvalue::NewArray(self.local_type(result), crossing.shape.clone());
        self.assign(Place::from(result), new, node);
        self.each_crossed(crossing, node, &mut |builder, from, at| {
            let read = Operand::Copy(source.clone().project(Projection::Index(from)));
            let to = Place::from(result).project(Projection::Index(at.to_vec()));
            builder.assign(to, Rvalue::Use(read), node);
        });
    }

    /// Writes `source` into the elements `crossing` chooses of the array at `destination`. A
    /// position that repeats keeps the last value written to it.
    pub(crate) fn scatter_crossed(
        &mut self,
        destination: &Place,
        crossing: &Crossing<'db>,
        source: &Source<'db>,
        node: NodeId,
    ) {
        self.each_crossed(crossing, node, &mut |builder, to, at| {
            let value = builder.unit_value(source, at[0], &at[1..], node);
            let to = destination.clone().project(Projection::Index(to));
            builder.assign(to, value, node);
        });
    }

    /// Runs `each` for every element chosen, with its index in the array and its index in the
    /// result, in the result's order. The positions are read in the loop over their dimension,
    /// outside the loops over those after it.
    fn each_crossed(&mut self, crossing: &Crossing<'db>, node: NodeId, each: Element<'_, 'db>) {
        let (outer, inner) = crossing.shape.split_at(crossing.axis + 1);
        self.loop_nest(outer, &mut Vec::new(), node, &mut |builder, before| {
            let chosen = before[crossing.axis];
            let positions: Vec<Option<Local>> = crossing
                .along
                .iter()
                .map(|along| match along {
                    Along::Chosen { by, step } => {
                        let at = match step {
                            Some(step) => builder.product(chosen, step.clone(), node),
                            None => chosen,
                        };
                        let position = by.clone().project(Projection::Index(vec![at]));
                        Some(builder.held(builder.int_type(), Operand::Copy(position), node))
                    }
                    _ => None,
                })
                .collect();
            builder.loop_nest(inner, &mut Vec::new(), node, &mut |builder, after| {
                let mut at = before.to_vec();
                at.extend_from_slice(after);
                let index = crossing
                    .along
                    .iter()
                    .zip(&positions)
                    .map(|(along, position)| match *along {
                        Along::At(index) => index,
                        Along::Range {
                            start,
                            step: Some(step),
                            axis,
                        } => {
                            let step = Operand::Copy(Place::from(step));
                            let distance = builder.product(at[axis], step, node);
                            builder.added(distance, start, node)
                        }
                        Along::Range { axis, .. } => at[axis],
                        Along::Chosen { .. } => position.unwrap_or(chosen),
                    })
                    .collect();
                each(builder, index, &at);
            });
        });
    }

    /// `left * right` of two `int`s, in a local.
    fn product(&mut self, left: Local, right: Operand<'db>, node: NodeId) -> Local {
        let left = Operand::Copy(Place::from(left));
        let result = self.temporary(self.int_type(), node);
        let product = Rvalue::Binary(BinaryOperator::Multiply, left, right);
        self.assign(Place::from(result), product, node);
        result
    }

    /// `left + right` of two `int`s, in a local.
    fn added(&mut self, left: Local, right: Local, node: NodeId) -> Local {
        let [left, right] = [left, right].map(|local| Operand::Copy(Place::from(local)));
        let result = self.temporary(self.int_type(), node);
        let sum = Rvalue::Binary(BinaryOperator::Add, left, right);
        self.assign(Place::from(result), sum, node);
        result
    }

    /// What the indices `index`, of which at least one is an array or a list, choose from the
    /// array at `base` of type `ty`. They are computed in the order they are written, and every
    /// index, range and position is checked. An array that chooses and is a part of `base` is
    /// copied first, so a store does not change it as it reads it.
    pub(crate) fn crossing(&mut self, base: &Place, ty: Type<'db>, index: NodeId) -> Crossing<'db> {
        let parts = self.index_parts(index);
        let (mut along, mut ranges) = (Vec::new(), Vec::new());
        // Where the arrays and integers stand, which decides where their dimension goes.
        let mut pointed = Vec::new();
        let mut counts: Vec<Operand<'db>> = Vec::new();
        for (dimension, &part) in (0_u32..).zip(&parts) {
            if self.is_position_array(part) {
                let length = self.length(base, ty, dimension, part);
                let (by, count) = self.positions(base, (dimension, length), part);
                pointed.push(dimension);
                counts.push(count);
                along.push(Along::Chosen { by, step: None });
            } else if self.takes_range(part) {
                let range = self.slice_range(base, ty, dimension, part);
                let whole = self.tree.children(part).next().is_none()
                    && self.tree.kind(part) == SyntaxKind::Slice;
                along.extend(ranged(&range, whole, &mut ranges));
            } else {
                pointed.push(dimension);
                along.push(Along::At(self.index(base, ty, dimension, part, false)));
            }
        }
        for dimension in (0..self.rank(ty)).skip(parts.len()) {
            let range = self.whole_dimension(base, ty, dimension, index);
            along.extend(ranged(&range, true, &mut ranges));
        }
        let count = self.counted_together(&mut along, &counts, index);
        let (first, last) = (pointed[0], pointed[pointed.len() - 1]);
        let adjacent = (last - first) as usize + 1 == pointed.len();
        let axis = if adjacent { first as usize } else { 0 };
        for one in &mut along {
            if let Along::Range { axis: taken, .. } = one {
                *taken += usize::from(*taken >= axis);
            }
        }
        let mut shape: Vec<Operand<'db>> = ranges
            .into_iter()
            .map(|length| Operand::Copy(Place::from(length)))
            .collect();
        shape.insert(axis, count);
        Crossing { along, shape, axis }
    }

    /// The number of elements that the arrays among `along`, with the lengths `counts`, choose
    /// together: their common length, where a length of 1 serves all. Each array is given the
    /// step it is read with. Other lengths panic, where `NumPy` raises `IndexError`.
    fn counted_together(
        &mut self,
        along: &mut [Along<'db>],
        counts: &[Operand<'db>],
        node: NodeId,
    ) -> Operand<'db> {
        let [first, others @ ..] = counts else {
            return Operand::Constant(Constant::integer(self.int_type(), 1));
        };
        if others.is_empty() {
            return first.clone();
        }
        let (int, boolean) = (self.int_type(), self.boolean_type());
        let count = self.held(int, first.clone(), node);
        let common = Operand::Copy(Place::from(count));
        for other in others {
            let one = Operand::Constant(Constant::integer(int, 1));
            let single = self.temporary(boolean, node);
            let compared = Rvalue::Binary(BinaryOperator::Equal, common.clone(), one);
            self.assign(Place::from(single), compared, node);
            self.when(single, node, &mut |builder| {
                builder.assign(Place::from(count), Rvalue::Use(other.clone()), node);
            });
        }
        let arrays = along.iter_mut().filter_map(|one| match one {
            Along::Chosen { step, .. } => Some(step),
            _ => None,
        });
        for (step, found) in arrays.zip(counts) {
            *step = Some(self.broadcast_step(0, common.clone(), found.clone(), node));
        }
        common
    }

    /// The positions that the array or list `index` chooses along `dimension` of the array at
    /// `base`, which is `length` long, and how many there are: a rank-1 `i64` array, each checked
    /// to lie within the length.
    fn positions(
        &mut self,
        base: &Place,
        (dimension, length): (u32, Operand<'db>),
        index: NodeId,
    ) -> (Place, Operand<'db>) {
        let (mut by, by_type) = self.chooser(index);
        let chosen = self.length(&by, by_type, 0, index);
        if self.element(by_type) == self.boolean_type() {
            self.same_length(dimension, length, chosen.clone(), index);
            return self.set_positions(&by, chosen, index);
        }
        if by.local == base.local {
            by = self.array_copied(&by, by_type, index);
        }
        let chosen = Operand::Copy(Place::from(self.held(self.int_type(), chosen, index)));
        self.loop_nest(
            std::slice::from_ref(&chosen),
            &mut Vec::new(),
            index,
            &mut |builder, at| {
                builder.position_within(&by, at, (dimension, &length), index);
            },
        );
        (by, chosen)
    }

    /// The positions where the mask at `mask`, which is `length` long, is `True`, in a new array
    /// that is dropped when the statement ends, and how many there are.
    fn set_positions(
        &mut self,
        mask: &Place,
        length: Operand<'db>,
        node: NodeId,
    ) -> (Place, Operand<'db>) {
        let int = self.int_type();
        let count = self.count_set(mask, length.clone(), node);
        let (element, rank) = (int, 1);
        let ty = Type::new(self.db, TypeKind::Array { element, rank });
        let positions = self.temporary(ty, node);
        let new = Rvalue::NewArray(ty, vec![count.clone()]);
        self.assign(Place::from(positions), new, node);
        self.drop_later(positions);
        let next = self.held(int, Operand::Constant(Constant::integer(int, 0)), node);
        self.loop_nest(&[length], &mut Vec::new(), node, &mut |builder, at| {
            builder.where_set(mask, at, node, &mut |builder| {
                let to = Place::from(positions).project(Projection::Index(vec![next]));
                let position = Operand::Copy(Place::from(at[0]));
                builder.assign(to, Rvalue::Use(position), node);
                builder.increment(next, node);
            });
        });
        (Place::from(positions), count)
    }
}

/// The dimension `range` keeps, the next one after `ranges`, to which its length is added. The
/// `whole` of a dimension needs no start or step. `None` for an index that is no range.
fn ranged<'db>(range: &SliceIndex, whole: bool, ranges: &mut Vec<Local>) -> Option<Along<'db>> {
    let &SliceIndex::Range {
        start,
        length,
        step,
    } = range
    else {
        return None;
    };
    ranges.push(length);
    Some(Along::Range {
        start,
        step: (!whole).then_some(step),
        axis: ranges.len() - 1,
    })
}
