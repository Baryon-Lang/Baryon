//! `try` with `finally` (language reference, "Errors and panics", "Cleaning up with
//! `finally`"; roadmap 1.7.96): what is known in the block and after it.
//!
//! The block runs on every way out of its `try`: falling through, an error that no clause
//! inside handles, `return`, and a `break` or `continue` of a loop around the statement. So the
//! check has three steps:
//!
//! 1. While the body and the clauses are checked, each way out stops at the innermost
//!    [`Finally`], which keeps the way and what is known where it starts.
//! 2. The block is checked once, from what all the ways agree on: a variable is assigned only
//!    when every way assigned it, and moved when any way moved it.
//! 3. Each way then goes on from outside the statement with what the block changed: an error
//!    reaches the `try` statements around, a `break` its loop, and a `return` the next
//!    `finally` further out or the caller.
//!
//! Lowering builds the ways the same way (its `finally` module).

use super::Body;
use super::flow::{End, Skip, State};
use std::collections::BTreeMap;
use std::ops::Range;
use syntax::{NodeId, Role};
use types::Type;

/// A `try` with `finally` whose body or clauses are being checked.
pub(super) struct Finally<'db> {
    /// The position of its frame in `handled`, `raised` and `try_loops`: a frame of its own,
    /// around that of its `except` clauses, which handles no error. A `try` or a `with` block
    /// is inside the statement when more frames than this were open where it began.
    position: usize,
    /// How many `with` blocks were open when it began.
    blocks: usize,
    /// The first statement of its body, to point at when an error leaves early.
    first: NodeId,
    /// Each way out found so far, with what is known where it starts.
    ways: Vec<(Leaving<'db>, End<'db>)>,
}

/// A way out of a `try` other than falling through.
enum Leaving<'db> {
    /// A call or `raise` fails with one of these errors, which no `try` inside handles.
    Error(Vec<Type<'db>>),
    /// The `break` or `continue` of a loop around the statement.
    Jump(NodeId),
    /// The `return` statement.
    Return(NodeId),
}

impl<'db> Body<'db> {
    /// `try:` with its `except` clauses and its `finally`. Returns whether the statement can
    /// fall through.
    pub(super) fn try_statement(&mut self, statement: NodeId) -> bool {
        if self.tree.child(statement, Role::Finally).is_none() {
            return self.try_clauses(statement);
        }
        self.forget_assigned(statement);
        let entry = self.state.clone();
        let first = self.tree.child(statement, Role::Body).unwrap_or(statement);
        self.finallies.push(Finally {
            position: self.raised.len(),
            blocks: self.block_ends.len(),
            first,
            ways: Vec::new(),
        });
        self.handled.push(Vec::new());
        self.raised.push(BTreeMap::new());
        self.try_loops.push((self.loops.len(), self.held.len()));
        let falls = self.try_clauses(statement);
        self.handled.pop();
        self.raised.pop();
        self.try_loops.pop();
        let ways = self.finallies.pop().map(|finally| finally.ways);
        let (leavings, mut ends): (Vec<_>, Vec<_>) = ways.unwrap_or_default().into_iter().unzip();
        if falls {
            let label = "not assigned when the `try` succeeds";
            ends.push(End {
                state: self.state.clone(),
                skip: Skip { node: first, label },
            });
        }
        self.merge(entry.clone(), &ends);
        let before = self.state.clone();
        // A bare `raise` in the block has no error to name (`raise`).
        self.caught.push((Vec::new(), None, statement));
        let ends_block = self.block(statement, Role::Finally);
        self.caught.pop();
        if !ends_block {
            // The block always raises, or never ends: no way goes past it.
            self.state = entry;
            return false;
        }
        let after = std::mem::replace(&mut self.state, entry.clone());
        let mut ends = ends.into_iter();
        for (leaving, end) in leavings.into_iter().zip(ends.by_ref()) {
            self.past_finally(statement, end.state, &before, &after);
            match leaving {
                Leaving::Error(errors) => self.raise_here(&errors),
                Leaving::Jump(jump) => self.jump(jump),
                Leaving::Return(node) => self.leave_function(node),
            }
        }
        match ends.next() {
            Some(end) => self.past_finally(statement, end.state, &before, &after),
            None => self.state = entry,
        }
        falls
    }

    /// Sets what is known past the `finally` block of `statement` on the way that reached the
    /// block with `state`. The block was checked once for all ways, from `before` to `after`,
    /// so what it assigned, moved or narrowed is the difference between the two.
    fn past_finally(
        &mut self,
        statement: NodeId,
        state: State<'db>,
        before: &State<'db>,
        after: &State<'db>,
    ) {
        self.state = state;
        let block: Vec<NodeId> = self.tree.children_with(statement, Role::Finally).collect();
        for node in block {
            self.forget_assigned(node);
        }
        let state = &mut self.state;
        state
            .narrowed
            .extend(after.narrowed.iter().map(|(&binding, &ty)| (binding, ty)));
        state.assigned.extend(after.assigned.iter().copied());
        for (&binding, &skip) in &after.skipped {
            state.skipped.entry(binding).or_insert(skip);
        }
        let assigned = &state.assigned;
        state
            .skipped
            .retain(|binding, _| !assigned.contains(binding));
        // The block made whole again each variable it assigned, and moved those it moved.
        state
            .moved
            .retain(|binding, _| after.moved.contains_key(binding));
        for (&binding, &site) in &after.moved {
            if before.moved.get(&binding) != Some(&site) {
                state.moved.insert(binding, site);
            }
        }
    }

    /// The innermost `try` with `finally` among the frames `tries`, as its place in
    /// `finallies` and its position: an error raised inside those frames reaches it first.
    pub(super) fn finally_among(&self, tries: &Range<usize>) -> Option<(usize, usize)> {
        self.finallies
            .iter()
            .enumerate()
            .rev()
            .map(|(index, finally)| (index, finally.position))
            .find(|(_, position)| tries.contains(position))
    }

    /// Records that one of `errors`, raised here, leaves the `finallies` entry `index`, unless
    /// each is handled by one of the frames `inside` it.
    pub(super) fn fails_through(
        &mut self,
        index: usize,
        inside: Range<usize>,
        errors: &[Type<'db>],
    ) {
        let frames = self.handled.get(inside).unwrap_or_default();
        let leaving: Vec<Type<'db>> = errors
            .iter()
            .filter(|error| !frames.iter().any(|frame| frame.contains(error)))
            .copied()
            .collect();
        if !leaving.is_empty() {
            let skip = Skip {
                node: self.finallies[index].first,
                label: "not assigned when an error stops the `try` first",
            };
            self.leave_finally(index, Leaving::Error(leaving), skip);
        }
    }

    /// Records the `break` or `continue` `statement` with the innermost `finally`, when that
    /// is inside the jump's loop, which began inside `tries` frames. Returns whether it is.
    pub(super) fn jumps_through(&mut self, statement: NodeId, tries: usize) -> bool {
        let Some(index) = self.finallies.len().checked_sub(1) else {
            return false;
        };
        if self.finallies[index].position < tries {
            return false;
        }
        self.block_end_raises(self.finallies[index].blocks);
        let skip = Skip {
            node: statement,
            label: "not assigned when this leaves the `try`",
        };
        self.leave_finally(index, Leaving::Jump(statement), skip);
        true
    }

    /// The way out of the function from the `return` `statement`, once its value is computed:
    /// through the ends of the `with` blocks and the `finally` blocks around it, innermost
    /// first, then to the caller, where `__init__` must have set every field.
    pub(super) fn leave_function(&mut self, statement: NodeId) {
        let Some(index) = self.finallies.len().checked_sub(1) else {
            self.block_end_raises(0);
            return self.initializer_end(statement);
        };
        self.block_end_raises(self.finallies[index].blocks);
        let skip = Skip {
            node: statement,
            label: "not assigned when this `return` leaves the `try`",
        };
        self.leave_finally(index, Leaving::Return(statement), skip);
    }

    /// Adds the way out `leaving`, from here, to the `finallies` entry `index`. The loops and
    /// `with` blocks inside the statement end on that way, so what they lent or hold is gone.
    fn leave_finally(&mut self, index: usize, leaving: Leaving<'db>, skip: Skip) {
        let ended = self.ended_inside(self.finallies[index].position);
        let mut state = self.state.clone();
        state.moved.extend(ended);
        self.finallies[index]
            .ways
            .push((leaving, End { state, skip }));
    }

    /// The variables that hold nothing once control leaves the frame `index` of `try_loops`
    /// from here, each with the mark a read of it reports: those that borrow an element of a
    /// loop inside the frame, and those the end of a `with` block inside it consumes.
    pub(super) fn ended_inside(&mut self, index: usize) -> Vec<(NodeId, NodeId)> {
        let (loops, held) = self.try_loops[index];
        let mut ended = Vec::new();
        let elements = self.loops.iter().skip(loops);
        for &(binding, name) in elements.flat_map(|found| &found.elements) {
            ended.push((binding, name));
            self.loop_ends.insert(name);
        }
        let blocks = self.held.iter().skip(held);
        for (binding, target) in blocks.filter_map(super::managers::Held::consumed) {
            ended.push((binding, target));
            self.with_ends.insert(target);
        }
        ended
    }
}
