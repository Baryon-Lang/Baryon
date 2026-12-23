//! Which mathematical calls of a loop give every iteration the same result.

use mir::{Argument, Body, Builtin, Callee, Local, Operand, Rvalue, StatementKind, TerminatorKind};
use std::collections::BTreeSet;

/// What gives a local its value.
#[derive(Clone, Copy, PartialEq)]
enum Set<'b, 'db> {
    /// An assignment of this value.
    Value(&'b Rvalue<'db>),
    /// A call of this function with these arguments.
    Call(&'b Callee<'db>, &'b [Argument<'db>]),
}

/// The search for calls whose arguments a loop does not change.
///
/// It looks at numbers in locals only. A value read from memory, such as a field or an element,
/// counts as changing, since LLVM may not know that nothing in the loop writes there.
pub(crate) struct Unchanging<'b, 'db> {
    /// The body that holds the loop.
    body: &'b Body<'db>,
    /// The loop's blocks, by index.
    blocks: &'b BTreeSet<usize>,
    /// The locals being looked at: one that needs itself changes.
    pending: BTreeSet<Local>,
}

impl<'b, 'db> Unchanging<'b, 'db> {
    /// The search in the loop of `blocks` of `body`.
    pub(crate) fn new(body: &'b Body<'db>, blocks: &'b BTreeSet<usize>) -> Self {
        Self {
            body,
            blocks,
            pending: BTreeSet::new(),
        }
    }

    /// Whether `terminator` calls a mathematical function of arguments the loop does not change.
    ///
    /// Cost: a look at the body's statements for each local the arguments are computed from.
    pub(crate) fn terminator(&mut self, terminator: &'b TerminatorKind<'db>) -> bool {
        match terminator {
            TerminatorKind::Call {
                callee, arguments, ..
            } => self.call(callee, arguments),
            _ => false,
        }
    }

    /// Whether a call of `callee` with `arguments` is one that [`Self::terminator`] looks for.
    fn call(&mut self, callee: &'b Callee<'db>, arguments: &'b [Argument<'db>]) -> bool {
        matches!(callee, Callee::Builtin(Builtin::Math(_)))
            && arguments.iter().all(|argument| match argument {
                Argument::Owned(operand) => self.operand(operand),
                _ => false,
            })
    }

    /// Whether the loop does not change `operand`.
    fn operand(&mut self, operand: &'b Operand<'db>) -> bool {
        match operand {
            Operand::Copy(place) | Operand::Move(place) => {
                place.projections.is_empty() && self.local(place.local)
            }
            Operand::Constant(_) => true,
        }
    }

    /// Whether `local` holds one value for the whole loop: nothing in the loop sets it, or only
    /// one statement or call of the body does, from values that hold too. One written the same way
    /// elsewhere is no other, since a loop written twice, with and without its checks, sets its
    /// locals twice.
    fn local(&mut self, local: Local) -> bool {
        if !self.pending.insert(local) {
            return false;
        }
        let body = self.body;
        let mut inside = Vec::new();
        let mut outside = Vec::new();
        for (index, block) in body.blocks.iter().enumerate() {
            let sets = if self.blocks.contains(&index) {
                &mut inside
            } else {
                &mut outside
            };
            for statement in &block.statements {
                match &statement.kind {
                    StatementKind::Assign(place, value) if place.local == local => {
                        sets.push(place.projections.is_empty().then_some(Set::Value(value)));
                    }
                    StatementKind::Accumulate { place, .. } if place.local == local => {
                        sets.push(None);
                    }
                    _ => {}
                }
            }
            if let TerminatorKind::Call {
                destination,
                callee,
                arguments,
                ..
            } = &block.terminator.kind
                && destination.local == local
            {
                sets.push(Some(Set::Call(callee, arguments)));
            }
        }
        let holds = match inside[..] {
            [] => true,
            [Some(set)] => {
                outside.iter().all(|other| *other == Some(set))
                    && match set {
                        Set::Value(value) => self.value(value),
                        Set::Call(callee, arguments) => self.call(callee, arguments),
                    }
            }
            _ => false,
        };
        self.pending.remove(&local);
        holds
    }

    /// Whether `value` is arithmetic on operands the loop does not change.
    fn value(&mut self, value: &'b Rvalue<'db>) -> bool {
        match value {
            Rvalue::Use(from) | Rvalue::Unary(_, from) | Rvalue::Convert(from, _) => {
                self.operand(from)
            }
            Rvalue::Binary(_, left, right) => self.operand(left) && self.operand(right),
            _ => false,
        }
    }
}
