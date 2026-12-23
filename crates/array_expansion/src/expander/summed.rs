//! Sums a whole-array expression without storing it (decision 0041): `(a * b).sum()` of floats.
//!
//! Lowering writes `e.sum()` as `t = e`, a call of [`Builtin::Sum`] on `t`, and a drop of `t`.
//! When nothing else names `t`, the expression is expanded as any other, with the same length
//! checks and broadcasting, but each element goes into a buffer of 128 elements instead of `t`.
//! The loop nest walks the elements in row-major order, the order `Sum` takes `t`'s, and at the
//! end of each leaf of `NumPy`'s pairwise tree the buffer is summed by `Sum` and the leaf's sum
//! kept. The runtime then adds the leaf sums in the tree's order, so the result has the bits
//! `Sum` of `t` would have.
//!
//! Cost: one pass over the operands, one runtime call per leaf of 64 to 128 elements, and one
//! array of one leaf sum per leaf, where storing `t` writes and reads every element once more.

use super::{Broadcast, Expander};
use crate::leaves::{ArrayLeaf, fused};
use mir::{
    Argument, BinaryOperator, BlockId, Body, Builtin, Callee, ConstantValue, Elementwise, Local,
    LocalKind, Operand, Place, Projection, Rvalue, SliceIndex, StatementKind, TerminatorKind,
};
use source::Span;
use types::{Primitive, Shape, Type, TypeKind};

/// The number of elements the buffer holds: the largest leaf of the pairwise tree.
pub(super) const LEAF: u64 = 128;

/// A whole-array expression whose result is only summed, or only scanned for its smallest or
/// largest element: what [`summed`] found.
pub(crate) struct Summed<'db> {
    /// Where the result goes: the destination of the call.
    pub(crate) destination: Place,
    /// The block the call continues to, which drops the temporary.
    pub(crate) target: BlockId,
    /// The position of that drop in the target block.
    pub(crate) drop: usize,
    /// The expression's element type: a float, an integer or `bool`.
    pub(crate) element: Type<'db>,
    /// The type of the buffer one leaf's values are written into, for a float sum, or one run's,
    /// for an extreme: a `Fixed` vector of 128 elements of the element type.
    pub(crate) buffer: Type<'db>,
    /// `Less` for a call of [`Builtin::Min`] and `Greater` for one of [`Builtin::Max`]; `None` for
    /// a sum.
    pub(crate) extreme: Option<BinaryOperator>,
    /// The axis a call of [`Builtin::SumAlong`] sums along; `None` for [`Builtin::Sum`].
    pub(crate) axis: Option<u32>,
    /// The call's span, which an integer sum's overflow checks report, as lowering's own loop
    /// reported them.
    pub(crate) span: Span,
}

/// Whether the statement at `position`, the last of `block`, assigns a whole-array expression
/// of real numbers or `bool`s to a temporary that the block's call of [`Builtin::Sum`],
/// [`Builtin::SumAlong`], [`Builtin::Min`] or [`Builtin::Max`] reads and its target drops, with
/// nothing else naming it.
pub(crate) fn summed<'db>(
    db: &'db dyn salsa::Database,
    body: &Body<'db>,
    block: usize,
    position: usize,
) -> Option<Summed<'db>> {
    let data = &body.blocks[block];
    if position + 1 != data.statements.len() {
        return None;
    }
    let StatementKind::Assign(stored, Rvalue::Elementwise(_)) = &data.statements[position].kind
    else {
        return None;
    };
    let declaration = body.locals.get(stored.local.index())?;
    let TypeKind::Array { element, rank } = declaration.ty.kind(db) else {
        return None;
    };
    let real = matches!(
        element.kind(db),
        TypeKind::Primitive(Primitive::Float(_) | Primitive::Integer(_) | Primitive::Bool)
    );
    if !real || declaration.kind != LocalKind::Temporary || !stored.projections.is_empty() {
        return None;
    }
    let buffer = Type::new(
        db,
        TypeKind::Fixed {
            element: *element,
            shape: Shape::new(vec![LEAF])?,
        },
    );
    let TerminatorKind::Call {
        callee: Callee::Builtin(builtin),
        arguments,
        destination,
        target,
        error: None,
    } = &data.terminator.kind
    else {
        return None;
    };
    let number = !matches!(element.kind(db), TypeKind::Primitive(Primitive::Bool));
    let extreme = match builtin {
        Builtin::Min if number => Some(BinaryOperator::Less),
        Builtin::Max if number => Some(BinaryOperator::Greater),
        _ => None,
    };
    let summed_array = Argument::Borrow(stored.clone());
    let axis = match (builtin, arguments.as_slice()) {
        (Builtin::Sum, [only]) if *only == summed_array => None,
        (_, [only]) if extreme.is_some() && *only == summed_array => None,
        (Builtin::SumAlong, [array, Argument::Owned(Operand::Constant(axis))])
            if *array == summed_array =>
        {
            let ConstantValue::Integer(axis) = axis.value else {
                return None;
            };
            Some(
                u32::try_from(axis)
                    .ok()
                    .filter(|axis| *axis < *rank && *rank > 1)?,
            )
        }
        _ => return None,
    };
    let drop = body.blocks[target.index()]
        .statements
        .iter()
        .position(|statement| statement.kind == StatementKind::Drop(stored.clone()))?;
    let mentions: usize = body
        .blocks
        .iter()
        .map(|data| {
            data.statements
                .iter()
                .flat_map(|statement| statement.kind.locals())
                .chain(data.terminator.kind.locals())
                .filter(|local| *local == stored.local)
                .count()
        })
        .sum();
    (mentions == 3).then(|| Summed {
        destination: destination.clone(),
        target: *target,
        drop,
        element: *element,
        buffer,
        extreme,
        axis,
        span: data.terminator.span,
    })
}

impl<'db> Expander<'_, '_, 'db> {
    /// Writes the sum of `tree` in one pass, as the module documentation describes, for the call
    /// as `summed` found it. `leaves` are the expression's array leaves. An integer sum, and a sum
    /// along an axis, are written by the `exact` module, and an extreme by the `extreme` module.
    pub(crate) fn sum(
        mut self,
        tree: &Elementwise<'db>,
        leaves: &[ArrayLeaf<'db>],
        summed: Summed<'db>,
    ) {
        let float = matches!(
            summed.element.kind(self.db),
            TypeKind::Primitive(Primitive::Float(_))
        );
        if let Some(test) = summed.extreme {
            return self.extreme(tree, leaves, (&summed, test));
        }
        if summed.axis.is_some() {
            return self.sum_along(tree, leaves, &summed);
        }
        if !float {
            return self.sum_exact(tree, leaves, &summed);
        }
        let Summed {
            destination,
            target,
            element,
            buffer,
            ..
        } = summed;
        let mut broadcast = Broadcast::default();
        for (subexpression, span) in fused(tree) {
            self.fused_lengths(subexpression, span, &mut broadcast);
        }
        let lengths = self.broadcast(tree, None, &mut broadcast);
        let count = self.multiply_count(&lengths);
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let number = self.local(self.i64);
        self.call(
            Callee::Builtin(Builtin::PairwiseLeaves),
            vec![Argument::Owned(copy(count))],
            Place::from(number),
        );
        let sums_type = Type::new(self.db, TypeKind::Array { element, rank: 1 });
        let sums = self.local(sums_type);
        self.assign(
            Place::from(sums),
            Rvalue::NewArray(sums_type, vec![copy(number)]),
        );
        let buffer = self.local(buffer);
        let [filled, done, leaf, end, zero, one] = [0; 6].map(|_| self.local(self.i64));
        for (local, value) in [(filled, 0), (done, 0), (leaf, 0), (zero, 0), (one, 1)] {
            self.assign(Place::from(local), Rvalue::Use(self.constant(value)));
        }
        let arguments = vec![Argument::Owned(copy(count)), Argument::Owned(copy(done))];
        self.call(
            Callee::Builtin(Builtin::PairwiseLeafEnd),
            arguments,
            Place::from(end),
        );
        let state = OnePass {
            buffer,
            sums,
            filled,
            done,
            leaf,
            end,
            count,
            zero,
            one,
            element,
        };
        self.versioned(&broadcast, |this, scaled| {
            let Some((last, outer)) = lengths.split_last() else {
                return;
            };
            this.loop_nest(outer, |this, indices| {
                this.row(&state, last.clone(), |this, column| {
                    let mut all = indices.to_vec();
                    all.push(column);
                    let (value, _) = this.element(tree, leaves, &all, (&broadcast, scaled));
                    value
                });
            });
        });
        let written = view(sums, zero, leaf, one);
        self.call(
            Callee::Builtin(Builtin::PairwiseCombine),
            vec![Argument::Owned(copy(count)), Argument::Borrow(written)],
            destination,
        );
        self.push(StatementKind::Drop(Place::from(sums)));
        self.drop_moved(leaves);
        self.finish(TerminatorKind::Goto(target), target);
    }

    /// The number of elements of the broadcast of `lengths`, their product, into a new `i64`
    /// local. A product past `i64` would wrap to a small or negative count, and the pass would
    /// write past the buffer it sized from it (roadmap 1.9.883, Neon's issue #1340), so each
    /// step is checked, and on overflow a new array of `i64::MAX` elements is asked for: no
    /// memory holds that many, so the runtime panics, in a release build too, before the pass.
    fn multiply_count(&mut self, lengths: &[Operand<'db>]) -> Local {
        let bool = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        let count = self.local(self.i64);
        let overflowed = self.local(bool);
        self.assign(Place::from(count), Rvalue::Use(self.constant(1)));
        self.assign(
            Place::from(overflowed),
            Rvalue::Use(Operand::Constant(mir::Constant {
                ty: bool,
                value: ConstantValue::Bool(false),
            })),
        );
        let pair = self.local(Type::new(self.db, TypeKind::Tuple(vec![self.i64, bool])));
        for length in lengths {
            self.assign(
                Place::from(pair),
                Rvalue::CheckedBinary(
                    BinaryOperator::Multiply,
                    Operand::Copy(Place::from(count)),
                    length.clone(),
                ),
            );
            let product = Operand::Copy(Place::from(pair).project(Projection::Field(0)));
            self.assign(Place::from(count), Rvalue::Use(product));
            let flag = Operand::Copy(Place::from(pair).project(Projection::Field(1)));
            self.assign(
                Place::from(overflowed),
                Rvalue::Binary(
                    BinaryOperator::BitOr,
                    Operand::Copy(Place::from(overflowed)),
                    flag,
                ),
            );
        }
        let (too_large, next) = (self.new_block(), self.new_block());
        self.finish(
            TerminatorKind::Switch {
                value: Operand::Copy(Place::from(overflowed)),
                cases: vec![(1, too_large)],
                otherwise: next,
            },
            too_large,
        );
        let probe_type = Type::new(
            self.db,
            TypeKind::Array {
                element: self.i64,
                rank: 1,
            },
        );
        let probe = self.local(probe_type);
        let most = self.constant(i128::from(i64::MAX));
        self.assign(Place::from(probe), Rvalue::NewArray(probe_type, vec![most]));
        self.push(StatementKind::Drop(Place::from(probe)));
        self.finish(TerminatorKind::Goto(next), next);
        count
    }

    /// Writes one row of `length` values into the buffer, `value` giving the value in each
    /// column, in runs that end at the row's end or a leaf's, whichever comes first. A run's loop
    /// has no branch, so it vectorizes as a stored expression's does. When a run ends a leaf,
    /// the buffer is summed into the next leaf sum and emptied.
    fn row(
        &mut self,
        state: &OnePass<'db>,
        length: Operand<'db>,
        value: impl FnOnce(&mut Self, Local) -> Operand<'db>,
    ) {
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let column = self.local(self.i64);
        let (header, exit) = self.open_loop(column, length.clone());
        // The run: up to the row's end, or the leaf's if that comes first.
        let run = self.local(self.i64);
        let room = self.local(self.i64);
        self.assign(
            Place::from(run),
            Rvalue::Binary(BinaryOperator::Subtract, length, copy(column)),
        );
        self.assign(
            Place::from(room),
            Rvalue::Binary(BinaryOperator::Subtract, copy(state.end), copy(state.done)),
        );
        let shorter = self.local(self.bool());
        self.assign(
            Place::from(shorter),
            Rvalue::Binary(BinaryOperator::Less, copy(room), copy(run)),
        );
        let (cut, start) = (self.new_block(), self.new_block());
        self.finish(
            TerminatorKind::Branch {
                condition: copy(shorter),
                then: cut,
                otherwise: start,
            },
            cut,
        );
        self.assign(Place::from(run), Rvalue::Use(copy(room)));
        self.finish(TerminatorKind::Goto(start), start);
        self.loop_nest(&[copy(run)], |this, step| {
            let at = this.local(this.i64);
            this.assign(
                Place::from(at),
                Rvalue::Binary(BinaryOperator::Add, copy(column), copy(step[0])),
            );
            let slot = this.local(this.i64);
            this.assign(
                Place::from(slot),
                Rvalue::Binary(BinaryOperator::Add, copy(state.filled), copy(step[0])),
            );
            let element = value(this, at);
            let place = Place::from(state.buffer).project(Projection::Index(vec![slot]));
            this.assign(place, Rvalue::Use(element));
        });
        for counter in [state.filled, state.done, column] {
            self.assign(
                Place::from(counter),
                Rvalue::Binary(BinaryOperator::Add, copy(counter), copy(run)),
            );
        }
        let full = self.local(self.bool());
        self.assign(
            Place::from(full),
            Rvalue::Binary(BinaryOperator::Equal, copy(state.done), copy(state.end)),
        );
        let flush = self.new_block();
        self.finish(
            TerminatorKind::Branch {
                condition: copy(full),
                then: flush,
                otherwise: header,
            },
            flush,
        );
        let total = self.local(state.element);
        let values = view(state.buffer, state.zero, state.filled, state.one);
        self.call(
            Callee::Builtin(Builtin::Sum),
            vec![Argument::Borrow(values)],
            Place::from(total),
        );
        let slot = Place::from(state.sums).project(Projection::Index(vec![state.leaf]));
        self.assign(slot, Rvalue::Use(copy(total)));
        self.assign(
            Place::from(state.leaf),
            Rvalue::Binary(BinaryOperator::Add, copy(state.leaf), self.constant(1)),
        );
        self.assign(Place::from(state.filled), Rvalue::Use(self.constant(0)));
        let arguments = vec![
            Argument::Owned(copy(state.count)),
            Argument::Owned(copy(state.done)),
        ];
        self.call(
            Callee::Builtin(Builtin::PairwiseLeafEnd),
            arguments,
            Place::from(state.end),
        );
        self.finish(TerminatorKind::Goto(header), exit);
    }
}

/// The locals a one-pass sum keeps its state in.
struct OnePass<'db> {
    /// The `Fixed` vector of 128 elements the current leaf's values are written into.
    buffer: Local,
    /// The new array of leaf sums, one per leaf.
    sums: Local,
    /// How many values the buffer holds.
    filled: Local,
    /// How many values have been written in all.
    done: Local,
    /// How many leaf sums have been kept.
    leaf: Local,
    /// Where the current leaf ends, counted in values.
    end: Local,
    /// How many values there are.
    count: Local,
    /// The constant 0, a view's start.
    zero: Local,
    /// The constant 1, a view's step.
    one: Local,
    /// The float type of the values.
    element: Type<'db>,
}

/// The view of `length` elements of the rank-1 array or `Fixed` vector `local`, from `start` by
/// `step`.
fn view(local: Local, start: Local, length: Local, step: Local) -> Place {
    Place::from(local).project(Projection::Slice(vec![SliceIndex::Range {
        start,
        length,
        step,
    }]))
}
