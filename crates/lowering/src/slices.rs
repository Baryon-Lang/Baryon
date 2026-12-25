//! Slices (language reference, "Arrays", "Slicing", and "Values and references", "Slices"):
//! `a[i:j]`, `a[i:j:k]` and `grid[:, k]` as views, places that end in a
//! [`Slice`](mir::Projection::Slice) step, with the checks that keep each range inside its
//! dimension.
//!
//! A view is a borrow, so it is used where a borrow can be:
//!
//! - **Read**: borrowed by a call, read element by element as a leaf of a whole-array
//!   expression, or copied into a new array where a value is needed, as `a[1:n].copy()` would.
//! - **Passed `InOut`**: the elements are copied into a new array, the call changes that, and
//!   the elements are copied back into the view after it returns or raises. The callee may
//!   assign its parameter a new array, which a view could not take without freeing memory it
//!   does not own; copying back checks the new array has the view's shape, so a change of shape
//!   panics. The copies cost one pass over the view each way. Once every function is known,
//!   `monomorphize::lend_views` takes them out where the callee keeps its array.
//! - **Assigned into**: `a[1:n] = value` and `a[1:n] += value` write the view's elements in
//!   place, as one whole-array expression whose destination is the view. A number on the right
//!   goes to every element.
//!
//! A range is lowered to its first index, its number of elements and its step. Python's rules
//! give the defaults: from 0 to the length, or from the last element back through the first for
//! a negative step. A negative literal counts from the end. Each bound the program writes must
//! lie from 0 to the length, the range's first element must be inside the dimension when it
//! takes any, and a step that is not a constant must not be 0.

use crate::builder::Builder;
use mir::{
    BinaryOperator, Check, Constant, Elementwise, Local, Operand, Place, Projection, Rvalue,
    SliceIndex, TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

/// The bounds of a range the program wrote, each an `i64` operand; `None` for one it left out.
pub(crate) struct Given<'db> {
    /// Where the range starts.
    pub(crate) start: Option<Operand<'db>>,
    /// Where it stops.
    pub(crate) stop: Option<Operand<'db>>,
}

/// One range's bounds as lowering works them out, each an `i64` local.
pub(crate) struct Bounds {
    /// The first index taken.
    pub(crate) start: Local,
    /// Where the range stops: the first index not taken.
    pub(crate) stop: Local,
    /// The number of elements taken.
    pub(crate) length: Local,
    /// The distance from one element taken to the next.
    pub(crate) step: Local,
}

impl<'db> Builder<'db> {
    /// The view `node` names, `value[indices]` with at least one index a slice or `None`, a new
    /// axis of length 1 (roadmap 3.9), or fewer indices than dimensions: the array's place followed
    /// by a [`Slice`](Projection::Slice) step, after the checks of every index and range: an index
    /// is not checked when `unchecked`, written `value.unchecked[...]`, as for an element (decision
    /// 0010), and a range is clamped either way. `None` after an error.
    pub(crate) fn view(
        &mut self,
        node: NodeId,
        (value, unchecked): (NodeId, bool),
        indices: &[NodeId],
    ) -> Option<Place> {
        let ty = self.ty(value);
        let device = matches!(ty.kind(self.db), TypeKind::DeviceArray { .. });
        if !device && !self.is_array(ty) {
            self.unsupported(node, "slices of lists and strings");
            return None;
        }
        let base = self.borrow(value);
        let mut dimensions = Vec::with_capacity(indices.len());
        // The dimension of the base the next index or range takes; a new axis takes none.
        let mut dimension = 0u32;
        for &index in indices {
            dimensions.push(match self.tree.kind(index) {
                SyntaxKind::None => SliceIndex::NewAxis,
                _ if self.takes_range(index) => self.slice_range(&base, ty, dimension, index),
                _ => SliceIndex::Index(self.index(&base, ty, dimension, index, unchecked)),
            });
            if dimensions.last().is_some_and(SliceIndex::of_base) {
                dimension += 1;
            }
        }
        // Dimensions left out at the end are read whole, `m[0]` as `m[0, :]` (roadmap 1.14.39).
        for dimension in dimension..self.rank(ty) {
            dimensions.push(self.whole_dimension(&base, ty, dimension, node));
        }
        Some(base.project(Projection::Slice(dimensions)))
    }

    /// The range `slice`, `start:stop:step`, of dimension `dimension` of the array at `array`
    /// of type `ty`, checked to lie within the dimension.
    pub(crate) fn slice_range(
        &mut self,
        array: &Place,
        ty: Type<'db>,
        dimension: u32,
        slice: NodeId,
    ) -> SliceIndex {
        let length = self.length(array, ty, dimension, slice);
        self.range_within(&length, dimension, slice)
    }

    /// The range `slice`, `start:stop:step`, of dimension `dimension` of something of length
    /// `length`, an array or a `str`, checked to lie within it, or the range a `slice` value there
    /// takes ([`range_of_value`](Self::range_of_value)). `start`, `stop` and `step`
    /// are computed in that order first, as Python computes them: the range needs the step
    /// first (roadmap 1.9.1138, the `evaluation_order` module).
    pub(crate) fn range_within(
        &mut self,
        length: &Operand<'db>,
        dimension: u32,
        slice: NodeId,
    ) -> SliceIndex {
        if self.tree.kind(slice) != SyntaxKind::Slice {
            let evaluated = self.evaluate_in_order(&[slice]);
            let range = self.range_of_value(length, dimension, slice);
            self.forget_evaluated(&evaluated);
            return range;
        }
        let parts: Vec<NodeId> = self.tree.children(slice).collect();
        let evaluated = self.evaluate_in_order(&parts);
        let range = self.range_after_parts(length, dimension, slice);
        self.forget_evaluated(&evaluated);
        range
    }

    /// [`range_within`](Self::range_within) once the parts of `slice` that run code are
    /// computed.
    fn range_after_parts(
        &mut self,
        length: &Operand<'db>,
        dimension: u32,
        slice: NodeId,
    ) -> SliceIndex {
        let int = self.int_type();
        let child = |role| self.tree.child(slice, role);
        let (lower, upper, step_node) = (child(Role::Lower), child(Role::Upper), child(Role::Step));
        let step = self.temporary(int, slice);
        let constant_step = step_node.map_or(Some(1), |node| self.signed_constant(node));
        let step_value = match (step_node, constant_step) {
            (_, Some(constant)) => Operand::Constant(Constant::integer(int, constant)),
            (Some(node), None) => self.operand_as(node, int),
            (None, None) => Operand::Constant(Constant::integer(int, 1)),
        };
        self.assign(Place::from(step), Rvalue::Use(step_value), slice);
        if constant_step.is_none_or(|constant| constant == 0) {
            let nonzero = self.compare_locals(BinaryOperator::NotEqual, step, None, slice);
            self.then(slice, |target| TerminatorKind::Assert {
                condition: Operand::Copy(Place::from(nonzero)),
                check: Check::NonZeroStep { slice: true },
                target,
            });
        }
        let bounds = Bounds {
            start: self.temporary(int, slice),
            stop: self.temporary(int, slice),
            length: self.temporary(int, slice),
            step,
        };
        let given = Given {
            start: lower.map(|node| self.bound(node, length)),
            stop: upper.map(|node| self.bound(node, length)),
        };
        if let Some(constant) = constant_step {
            self.directed(
                constant < 0,
                &bounds,
                &given,
                length,
                constant.abs() == 1,
                slice,
            );
        } else {
            let backwards = self.compare_locals(BinaryOperator::Less, step, None, slice);
            let (back, forth, join) = (self.new_block(), self.new_block(), self.new_block());
            self.terminate(
                TerminatorKind::Branch {
                    condition: Operand::Copy(Place::from(backwards)),
                    then: back,
                    otherwise: forth,
                },
                slice,
            );
            for (block, backwards) in [(back, true), (forth, false)] {
                self.start(block);
                self.directed(backwards, &bounds, &given, length, false, slice);
                self.terminate(TerminatorKind::Goto(join), slice);
            }
            self.start(join);
        }
        let may_go_back = constant_step.is_none_or(|constant| constant < 0);
        if let Some(inside) = self.inside_range(&bounds, &given, length, may_go_back, slice) {
            self.assert_range(dimension, inside, &bounds, length, slice);
        }
        SliceIndex::Range {
            start: bounds.start,
            length: bounds.length,
            step: bounds.step,
        }
    }

    /// The value of the bound `node` of a range as an `i64` operand, a negative literal
    /// counted back from `length`.
    fn bound(&mut self, node: NodeId, length: &Operand<'db>) -> Operand<'db> {
        let int = self.int_type();
        let Some(from_end) = self.negative_literal(node) else {
            return self.operand_as(node, int);
        };
        let local = self.temporary(int, node);
        self.assign(
            Place::from(local),
            Rvalue::Binary(
                BinaryOperator::Subtract,
                length.clone(),
                Operand::Constant(Constant::integer(int, from_end)),
            ),
            node,
        );
        Operand::Copy(Place::from(local))
    }

    /// The value of the integer literal `node`, or of `-k` for a literal `k`.
    pub(crate) fn signed_constant(&self, node: NodeId) -> Option<i128> {
        self.negative_literal(node)
            .map(|value| -value)
            .or_else(|| self.constant_integer(node))
    }

    /// Fills `bounds` for a range that walks forwards, or `backwards`: the defaults of the
    /// bounds the program left out, and the number of elements, `ceil(distance / |step|)` or 0.
    /// A `unit` step, 1 or -1 as a constant, takes every element, so the count is the distance.
    pub(crate) fn directed(
        &mut self,
        backwards: bool,
        bounds: &Bounds,
        given: &Given<'db>,
        length: &Operand<'db>,
        unit: bool,
        node: NodeId,
    ) {
        let int = self.int_type();
        let constant = |value| Operand::Constant(Constant::integer(int, value));
        let last = || {
            Rvalue::Binary(
                BinaryOperator::Subtract,
                length.clone(),
                Operand::Constant(Constant::integer(int, 1)),
            )
        };
        let start_value = match (&given.start, backwards) {
            (Some(written), _) => Rvalue::Use(written.clone()),
            (None, false) => Rvalue::Use(constant(0)),
            (None, true) => last(),
        };
        self.assign(Place::from(bounds.start), start_value, node);
        let stop_value = match (&given.stop, backwards) {
            (Some(written), _) => written.clone(),
            (None, false) => length.clone(),
            // Before the first element, which no bound the program writes can name.
            (None, true) => constant(-1),
        };
        self.assign(Place::from(bounds.stop), Rvalue::Use(stop_value), node);
        // distance = stop - start forwards, start - stop backwards; magnitude = |step|.
        let (from, to) = if backwards {
            (bounds.stop, bounds.start)
        } else {
            (bounds.start, bounds.stop)
        };
        let copy = |local: Local| Operand::Copy(Place::from(local));
        self.assign(
            Place::from(bounds.length),
            Rvalue::Binary(BinaryOperator::Subtract, copy(to), copy(from)),
            node,
        );
        if !unit {
            // ceil(distance / |step|), without forming |step| or `distance + |step| - 1`,
            // which overflow for a step of `i64`'s minimum or near its maximum (roadmap
            // 1.9.191): forwards (distance - 1) // step + 1, which is 0 or less when the
            // distance is; backwards -(distance // step), as `step` is negative. The step
            // check has run, so `step` is not 0.
            let quotient = self.temporary(int, node);
            if backwards {
                self.assign(
                    Place::from(quotient),
                    Rvalue::Binary(
                        BinaryOperator::FloorDivide,
                        copy(bounds.length),
                        copy(bounds.step),
                    ),
                    node,
                );
                self.assign(
                    Place::from(bounds.length),
                    Rvalue::Binary(BinaryOperator::Subtract, constant(0), copy(quotient)),
                    node,
                );
            } else {
                self.assign(
                    Place::from(quotient),
                    Rvalue::Binary(BinaryOperator::Subtract, copy(bounds.length), constant(1)),
                    node,
                );
                self.assign(
                    Place::from(quotient),
                    Rvalue::Binary(
                        BinaryOperator::FloorDivide,
                        copy(quotient),
                        copy(bounds.step),
                    ),
                    node,
                );
                self.assign(
                    Place::from(bounds.length),
                    Rvalue::Binary(BinaryOperator::Add, copy(quotient), constant(1)),
                    node,
                );
            }
        }
        // A range that ends before it starts takes nothing.
        let negative = self.compare_locals(BinaryOperator::Less, bounds.length, None, node);
        let (empty, done) = (self.new_block(), self.new_block());
        self.terminate(
            TerminatorKind::Branch {
                condition: Operand::Copy(Place::from(negative)),
                then: empty,
                otherwise: done,
            },
            node,
        );
        self.start(empty);
        self.assign(Place::from(bounds.length), Rvalue::Use(constant(0)), node);
        self.terminate(TerminatorKind::Goto(done), node);
        self.start(done);
    }

    /// Whether each bound the program wrote lies from 0 to `length`, and, when the step
    /// may be negative and the start was written, whether a range taking any element
    /// starts inside the dimension, as a `bool` local; `None` when nothing was written. The
    /// defaults need no check: they lie inside by construction.
    pub(crate) fn inside_range(
        &mut self,
        bounds: &Bounds,
        given: &Given<'db>,
        length: &Operand<'db>,
        may_go_back: bool,
        node: NodeId,
    ) -> Option<Local> {
        let mut conditions = Vec::new();
        for (bound, local) in [(&given.start, bounds.start), (&given.stop, bounds.stop)] {
            if bound.is_some() {
                conditions.push(self.compare_locals(
                    BinaryOperator::GreaterEqual,
                    local,
                    None,
                    node,
                ));
                conditions.push(self.compare_locals(
                    BinaryOperator::LessEqual,
                    local,
                    Some(length.clone()),
                    node,
                ));
            }
        }
        if given.start.is_some() && may_go_back {
            // Taking nothing, or starting below the length.
            let empty = self.compare_locals(BinaryOperator::Equal, bounds.length, None, node);
            let inside = self.compare_locals(
                BinaryOperator::Less,
                bounds.start,
                Some(length.clone()),
                node,
            );
            let either = self.temporary(self.boolean_type(), node);
            self.assign(
                Place::from(either),
                Rvalue::Binary(
                    BinaryOperator::BitOr,
                    Operand::Copy(Place::from(empty)),
                    Operand::Copy(Place::from(inside)),
                ),
                node,
            );
            conditions.push(either);
        }
        let (&first, rest) = conditions.split_first()?;
        for &condition in rest {
            self.assign(
                Place::from(first),
                Rvalue::Binary(
                    BinaryOperator::BitAnd,
                    Operand::Copy(Place::from(first)),
                    Operand::Copy(Place::from(condition)),
                ),
                node,
            );
        }
        Some(first)
    }

    /// Panics unless `inside`, what [`inside_range`](Self::inside_range) gave, holds, naming the
    /// range `bounds` of dimension `dimension`, which has length `length`.
    pub(crate) fn assert_range(
        &mut self,
        dimension: u32,
        inside: Local,
        bounds: &Bounds,
        length: &Operand<'db>,
        node: NodeId,
    ) {
        self.then(node, |target| TerminatorKind::Assert {
            condition: Operand::Copy(Place::from(inside)),
            check: Check::SliceInBounds {
                dimension,
                start: Operand::Copy(Place::from(bounds.start)),
                stop: Operand::Copy(Place::from(bounds.stop)),
                length: length.clone(),
            },
            target,
        });
    }

    /// A new `bool` local holding `local operator right`, `right` being 0 when `None`.
    pub(crate) fn compare_locals(
        &mut self,
        operator: BinaryOperator,
        local: Local,
        right: Option<Operand<'db>>,
        node: NodeId,
    ) -> Local {
        let right =
            right.unwrap_or_else(|| Operand::Constant(Constant::integer(self.int_type(), 0)));
        let result = self.temporary(self.boolean_type(), node);
        self.assign(
            Place::from(result),
            Rvalue::Binary(operator, Operand::Copy(Place::from(local)), right),
            node,
        );
        result
    }

    /// A new array of type `ty` holding a copy of the elements of `view`, for a place that
    /// needs a value. The caller drops or moves it.
    pub(crate) fn copy_view(&mut self, view: Place, ty: Type<'db>, node: NodeId) -> Local {
        let copy = self.temporary(ty, node);
        self.assign(
            Place::from(copy),
            Rvalue::Elementwise(Box::new(Elementwise::Leaf(Operand::Copy(view)))),
            node,
        );
        copy
    }

    /// `view = value`: writes `value`, an array or a number for every element, into the
    /// elements of `view` in place.
    pub(crate) fn store_view(&mut self, view: Place, ty: Type<'db>, value: NodeId) {
        if let Some(tree) = self.tree_of(value, self.element(ty)) {
            self.assign(view, Rvalue::Elementwise(Box::new(tree)), value);
        }
    }

    /// Whether the assignment target `target` is part of an array's memory, `a[1:]`, `a[i, :]`
    /// or `a.T`, rather than a whole array that a variable, a field, or an element of a list
    /// or a dict owns.
    pub(crate) fn is_view_target(&self, target: NodeId) -> bool {
        if !self.is_array(self.ty(target)) {
            return false;
        }
        match self.tree.kind(target) {
            SyntaxKind::Subscript => self
                .tree
                .child(target, Role::Value)
                .map(|value| self.unchecked_base(value).unwrap_or(value))
                .is_some_and(|array| self.is_array(self.ty(array))),
            _ => self.is_array_view(target),
        }
    }

    /// `target = value` where `target` is a view whose bounds or indices call a function,
    /// `a[start():stop()] = value()`. The value is built in place, element by element, so the
    /// parts of it that run code are computed first, as Python computes the value before the
    /// target (roadmap 1.9.468, issue #1620). Before, the bounds ran first.
    pub(crate) fn view_value_first(&mut self, target: NodeId, value: NodeId) {
        let early = self.evaluate_in_order(&[value]);
        if let Some((place, ty)) = self.target(target) {
            self.store_view(place, ty, value);
        }
        self.forget_evaluated(&early);
    }

    /// `view op= value`: `view = view op value`, written in place.
    pub(crate) fn augmented_view(
        &mut self,
        view: Place,
        ty: Type<'db>,
        operator: BinaryOperator,
        value: NodeId,
        node: NodeId,
    ) {
        if self.refused_vectors(self.element(ty), node) {
            return;
        }
        if let Some(right) = self.right_tree(operator, value, self.element(ty)) {
            self.update_view(view, operator, right, node);
        }
    }

    /// `view = view op right`, written in place.
    pub(crate) fn update_view(
        &mut self,
        view: Place,
        operator: BinaryOperator,
        right: Elementwise<'db>,
        node: NodeId,
    ) {
        let tree = Elementwise::Binary(
            operator,
            Box::new(Elementwise::Leaf(Operand::Copy(view.clone()))),
            Box::new(right),
        );
        self.assign(view, Rvalue::Elementwise(Box::new(tree)), node);
    }
}
