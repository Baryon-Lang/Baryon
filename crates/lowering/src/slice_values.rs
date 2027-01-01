//! The `slice` type (decision 0101, roadmap 3.34.3): the range `1:3` as a value, and a `slice`
//! value as an index.
//!
//! The library's file `builtins` defines `slice` as a copy struct of three `int | None` fields,
//! `start`, `stop` and `step`. A range in the index of a struct of the program's own builds one.
//! A `slice` that indexes a list, a `str` or an array is worked out while the program runs, by
//! the rules a written range follows (the `slices` module) with two differences, since nothing
//! about it is known before: each part may be `None`, for its default, and any negative `start`
//! or `stop` counts back from the end, as only a literal does in a written range. One that
//! indexes an array of `str`, an array with missing values or a frame chooses the positions that a
//! written range there chooses, with its bounds stopped at the ends (the `frame_rows` module).

use crate::builder::Builder;
use crate::slices::{Bounds, Given};
use mir::{
    BinaryOperator, Check, Constant, ConstantValue, Local, Operand, Place, Projection, Rvalue,
    SliceIndex, TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

/// The library file that defines `slice`.
const BUILTINS: &str = "<std>/builtins.byn";

/// The position of the field `start` of a `slice`.
const START: u32 = 0;
/// The position of its field `stop`.
const STOP: u32 = 1;
/// The position of its field `step`.
const STEP: u32 = 2;

impl<'db> Builder<'db> {
    /// Whether the index `node` takes a range of a dimension: `1:3` as written, or a value of
    /// the library's type `slice`.
    pub(crate) fn takes_range(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Slice || self.is_slice(self.ty(node))
    }

    /// Whether `ty` is the library's `slice`.
    fn is_slice(&self, ty: Type<'db>) -> bool {
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return false;
        };
        let source = nominal.file.source(self.db);
        let name = || {
            let tree = self.db.parse(nominal.file).tree();
            tree.text(nominal.name, source.text())
        };
        source.name() == BUILTINS && name() == "slice"
    }

    /// The range `node`, `1:3` or `::2`, as a `slice` into `place`: each part written, computed
    /// from left to right, and `None` for each part left out. A computed `start` or `stop` that
    /// is negative panics, as it does in the range of an array: only a literal counts from the
    /// end, so the method that takes the `slice` can read a negative bound as one that does.
    pub(crate) fn slice_value(&mut self, place: Place, node: NodeId) {
        let ty = self.ty(node);
        let (int, absent) = (self.int_type(), Type::new(self.db, TypeKind::None));
        let part = Type::new(self.db, TypeKind::Optional(int));
        let fields = [Role::Lower, Role::Upper, Role::Step]
            .map(|role| {
                if let Some(written) = self.tree.child(node, role) {
                    let value = self.operand_as(written, int);
                    if role != Role::Step && self.signed_constant(written).is_none() {
                        let bound = self.held(int, value, written);
                        self.non_negative(bound, Check::NonNegativeBound, written);
                        let value = Operand::Copy(Place::from(bound));
                        return self.convert(value, int, part, written);
                    }
                    return self.convert(value, int, part, written);
                }
                let left_out = Operand::Constant(Constant {
                    ty: absent,
                    value: ConstantValue::None,
                });
                self.convert(left_out, absent, part, node)
            })
            .to_vec();
        self.assign(place, Rvalue::Aggregate(ty, fields), node);
    }

    /// The range the `slice` value `node` takes of dimension `dimension` of something of length
    /// `length`, checked to lie within it, as
    /// [`range_within`](Self::range_within) gives for a written range.
    ///
    /// The way the range walks is known only from its step, so the program branches on it: each
    /// branch fills in the defaults for its own direction.
    pub(crate) fn range_of_value(
        &mut self,
        length: &Operand<'db>,
        dimension: u32,
        node: NodeId,
    ) -> SliceIndex {
        let int = self.int_type();
        let constant = |value| Operand::Constant(Constant::integer(int, value));
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let value = self.borrow(node);
        let stride = self.temporary(int, node);
        self.assign(Place::from(stride), Rvalue::Use(constant(1)), node);
        self.where_given(&value, STEP, node, |builder, given| {
            builder.assign(Place::from(stride), Rvalue::Use(given), node);
        });
        let nonzero = self.compare_locals(BinaryOperator::NotEqual, stride, None, node);
        self.then(node, |target| TerminatorKind::Assert {
            condition: copy(nonzero),
            check: Check::NonZeroStep { slice: true },
            target,
        });
        // The bounds the program gave, counted from the start; 0, which is always inside, for
        // one it left out, so that the check at the end passes it.
        let checked = Bounds {
            start: self.bound_given(&value, START, length, node),
            stop: self.bound_given(&value, STOP, length, node),
            length: self.temporary(int, node),
            step: stride,
        };
        let bounds = Bounds {
            start: self.temporary(int, node),
            stop: self.temporary(int, node),
            length: checked.length,
            step: stride,
        };
        let backwards = self.compare_locals(BinaryOperator::Less, stride, None, node);
        let (back, forth, join) = (self.new_block(), self.new_block(), self.new_block());
        self.branch(copy(backwards), (back, forth), node);
        for (block, backwards) in [(back, true), (forth, false)] {
            self.start(block);
            let last = Rvalue::Binary(BinaryOperator::Subtract, length.clone(), constant(1));
            // Backwards, the default stop is before the first element, which no bound names.
            let (first, end) = if backwards {
                (last, constant(-1))
            } else {
                (Rvalue::Use(constant(0)), length.clone())
            };
            let (start, stop) = (self.temporary(int, node), self.temporary(int, node));
            self.assign(Place::from(start), first, node);
            self.assign(Place::from(stop), Rvalue::Use(end), node);
            for (field, local, given) in [(START, start, checked.start), (STOP, stop, checked.stop)]
            {
                self.where_given(&value, field, node, |builder, _| {
                    builder.assign(Place::from(local), Rvalue::Use(copy(given)), node);
                });
            }
            let given = Given {
                start: Some(copy(start)),
                stop: Some(copy(stop)),
            };
            self.directed(backwards, &bounds, &given, length, false, node);
            self.terminate(TerminatorKind::Goto(join), node);
        }
        self.start(join);
        let given = Given {
            start: Some(copy(checked.start)),
            stop: Some(copy(checked.stop)),
        };
        if let Some(fits) = self.inside_range(&checked, &given, length, true, node) {
            self.assert_range(dimension, fits, &bounds, length, node);
        }
        SliceIndex::Range {
            start: bounds.start,
            length: bounds.length,
            step: stride,
        }
    }

    /// The `start`, `stop` and `step` of the `slice` value `node`, with 0, 0 and 1 for a part that
    /// is `None`, and whether the first two are given: what
    /// [`slice_positions`](Self::slice_positions) takes, which counts a negative bound from the
    /// end itself.
    pub(crate) fn parts_of_value(&mut self, node: NodeId) -> ([Local; 3], [Operand<'db>; 2]) {
        let int = self.int_type();
        let value = self.borrow(node);
        let parts = [(START, 0), (STOP, 0), (STEP, 1)].map(|(field, default)| {
            let absent = Operand::Constant(Constant::integer(int, default));
            let part = self.held(int, absent, node);
            self.where_given(&value, field, node, |builder, given| {
                builder.assign(Place::from(part), Rvalue::Use(given), node);
            });
            part
        });
        let given = [START, STOP].map(|field| {
            let part = value.clone().project(Projection::Field(field));
            self.is_present(&part, node)
        });
        (parts, given)
    }

    /// The `i64` local holding the bound at position `field` of the `slice` at `value`, a
    /// negative one counted back from `length`; 0 when it is `None`.
    fn bound_given(
        &mut self,
        value: &Place,
        field: u32,
        length: &Operand<'db>,
        node: NodeId,
    ) -> Local {
        let int = self.int_type();
        let bound = self.temporary(int, node);
        let zero = Operand::Constant(Constant::integer(int, 0));
        self.assign(Place::from(bound), Rvalue::Use(zero), node);
        self.where_given(value, field, node, |builder, given| {
            builder.assign(Place::from(bound), Rvalue::Use(given), node);
            let negative = builder.compare_locals(BinaryOperator::Less, bound, None, node);
            let (counted, done) = (builder.new_block(), builder.new_block());
            let negative = Operand::Copy(Place::from(negative));
            builder.branch(negative, (counted, done), node);
            builder.start(counted);
            let from_end = Rvalue::Binary(
                BinaryOperator::Add,
                Operand::Copy(Place::from(bound)),
                length.clone(),
            );
            builder.assign(Place::from(bound), from_end, node);
            builder.terminate(TerminatorKind::Goto(done), node);
            builder.start(done);
        });
        bound
    }

    /// Builds what `with` does with the part at position `field` of the `slice` at `value`, run
    /// only where the part is not `None`.
    fn where_given(
        &mut self,
        value: &Place,
        field: u32,
        node: NodeId,
        with: impl FnOnce(&mut Self, Operand<'db>),
    ) {
        let part = value.clone().project(Projection::Field(field));
        let present = self.is_present(&part, node);
        let (given, done) = (self.new_block(), self.new_block());
        self.branch(present, (given, done), node);
        self.start(given);
        with(self, Operand::Copy(part.project(Projection::Value)));
        self.terminate(TerminatorKind::Goto(done), node);
        self.start(done);
    }
}
