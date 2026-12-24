//! `for` loops over anything, and `enumerate` of what a loop goes through one value after another:
//! a `dict` or one of its views, a file, and an iterator class.
//!
//! `for i, (key, value) in enumerate(d.items()): body` lowers to the loop over `d.items()` with a
//! count beside it:
//!
//! ```text
//! count = start
//! for (key, value) in d.items():
//!     i = count
//!     count = count + 1
//!     body
//! ```
//!
//! The count goes up before the body runs, so a `continue` skips nothing. `enumerate` of a list,
//! an array or anything else read by position is the `iterators` module's.

use crate::builder::Builder;
use crate::loops::Pass;
use mir::{BinaryOperator, Constant, Operand, Place, Rvalue};
use syntax::{NodeId, Role};
use types::{StandardType, TypeKind};

impl<'db> Builder<'db> {
    /// The loop of `statement`, a `for` statement or a comprehension's `for` clause, over
    /// `iterator`, whatever it is: each pass binds `target`, then runs `pass`.
    pub(crate) fn loop_over(
        &mut self,
        statement: NodeId,
        target: NodeId,
        iterator: NodeId,
        pass: Pass<'_, 'db>,
    ) {
        if let Some((sequence, start)) = self.numbered_sequence(iterator) {
            self.numbered_loop(statement, target, (sequence, start), pass);
        } else if self.is_range(iterator) || self.simd_range(iterator).is_some() {
            self.range_loop(statement, target, iterator, pass);
        } else if self.is_dict_loop(iterator) {
            self.dict_loop(statement, target, iterator, pass);
        } else {
            let bind = &mut |builder: &mut Self, given, element| {
                builder.bind_given(target, given, element);
            };
            if !self.user_loop(statement, iterator, bind, &mut *pass) {
                self.collection_loop(statement, target, iterator, pass);
            }
        }
    }

    /// The loop over `sequence` with a count from `start`, 0 when there is none, beside it. The
    /// checker lets through only a `target` of two parts, a name for the count and the target of
    /// the sequence's own loop.
    ///
    /// Cost: the loop over `sequence`, and one addition a pass.
    fn numbered_loop(
        &mut self,
        statement: NodeId,
        target: NodeId,
        (sequence, start): (NodeId, Option<NodeId>),
        pass: Pass<'_, 'db>,
    ) {
        let parts: Vec<NodeId> = self.tree.children_with(target, Role::Item).collect();
        let &[number, element] = parts.as_slice() else {
            return self.unsupported(target, "this loop target");
        };
        let int = self.int_type();
        let constant = |value| Operand::Constant(Constant::integer(int, value));
        let count = Place::from(self.temporary(int, sequence));
        match start {
            Some(start) => self.write(count.clone(), int, start),
            None => self.assign(count.clone(), Rvalue::Use(constant(0)), sequence),
        }
        let numbered: Pass<'_, 'db> = &mut |builder, next, end| {
            builder.assign_part(number, count.clone(), int);
            let more = Rvalue::Binary(
                BinaryOperator::Add,
                Operand::Copy(count.clone()),
                constant(1),
            );
            builder.assign(count.clone(), more, sequence);
            pass(builder, next, end);
        };
        self.loop_over(statement, element, sequence, numbered);
    }

    /// The sequence and the start of `iterator`, a call of `enumerate` over a `dict` or one of its
    /// views, a file or an iterator class; `None` for any other iterator.
    fn numbered_sequence(&self, iterator: NodeId) -> Option<(NodeId, Option<NodeId>)> {
        if self.builtin_called(iterator) != Some("enumerate") {
            return None;
        }
        let (positional, keywords) = self.call_arguments(iterator);
        let (&sequence, starts) = positional.split_first()?;
        let start = starts.first().copied();
        let start = start.or_else(|| keywords.first().map(|&(_, value)| value));
        let ty = self.ty(sequence);
        let one_by_one = self.is_dict_loop(sequence)
            || matches!(ty.kind(self.db), TypeKind::Standard(StandardType::File))
            || self.dunder(ty, "__next__").is_some()
            || self.dunder(ty, "__iter__").is_some();
        one_by_one.then_some((sequence, start))
    }
}
