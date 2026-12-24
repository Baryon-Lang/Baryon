//! `try` with `finally` (language reference, "Errors and panics", "Cleaning up with `finally`";
//! roadmap 1.7.96): the block runs on every way out of its `try`.
//!
//! The block is built once, however many ways lead to it, so a `try` around twenty calls that can
//! fail does not hold twenty copies of it. Each way out other than falling through,
//! a [`Leaving`], does three things ([`run_finally`](Builder::run_finally)):
//!
//! 1. it stores what it carries, the error or the value `return` computed, in a local of the
//!    statement, and drops the temporaries made since the `try` began;
//! 2. it stores its number in the `which` local;
//! 3. it jumps to the block.
//!
//! After the block, a [`Switch`](mir::TerminatorKind::Switch) on `which` takes each way on from
//! where it left, now outside the statement: an error to the `except` that catches it or to the
//! caller, `break` and `continue` to their loop, `return` to the caller, and falling through to
//! the next statement. A `with` block or another `finally` further out runs in its turn, since
//! the way goes on as if it started there.
//!
//! An error raised in the block replaces the one it interrupts, as in Python: what the ways
//! carry is dropped like any temporary of the block. A panic stops the program where it is and
//! runs no `finally` (decision 0005).

use crate::builder::Builder;
use crate::managers::Exit;
use mir::{BlockId, Constant, Local, Operand, Place, Rvalue, TerminatorKind};
use syntax::{NodeId, Role};
use types::Type;

/// A `try` with `finally` whose body or clauses are being lowered.
pub(crate) struct Finally<'db> {
    /// The block `finally` starts in.
    block: BlockId,
    /// Says which way led to the block: 0 for falling through, otherwise 1 more than the
    /// position in `ways`.
    which: Local,
    /// How many temporary scopes were open when the statement began.
    depth: usize,
    /// Each way out that leads to the block, once, with what it carries in a local of the
    /// statement, and the first statement or call that takes it.
    ways: Vec<(Leaving<'db>, NodeId)>,
}

/// A way out of a block other than falling through.
#[derive(Clone, Copy)]
pub(crate) enum Leaving<'db> {
    /// An error of this type, held in this local.
    Error(Type<'db>, Local),
    /// `return`, with the value in this local, if it has one.
    Return(Option<Local>),
    /// `break`.
    Break,
    /// `continue`.
    Continue,
}

impl Leaving<'_> {
    /// Whether `other` goes the same way: an error of the same type, or the same statement.
    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Leaving::Error(ty, _), Leaving::Error(other, _)) => ty == other,
            (Leaving::Return(_), Leaving::Return(_))
            | (Leaving::Break, Leaving::Break)
            | (Leaving::Continue, Leaving::Continue) => true,
            _ => false,
        }
    }

    /// The local that holds what the way carries, if anything.
    fn carried(&self) -> Option<Local> {
        match *self {
            Leaving::Error(_, local) => Some(local),
            Leaving::Return(value) => value,
            Leaving::Break | Leaving::Continue => None,
        }
    }

    /// The same way with what it carries in `local`.
    fn carrying(self, local: Local) -> Self {
        match self {
            Leaving::Error(ty, _) => Leaving::Error(ty, local),
            Leaving::Return(_) => Leaving::Return(Some(local)),
            other => other,
        }
    }
}

impl<'db> Builder<'db> {
    /// `try:` with its `except` clauses and its `finally`.
    pub(crate) fn try_statement(&mut self, statement: NodeId) {
        if self.tree.child(statement, Role::Finally).is_none() {
            return self.try_clauses(statement);
        }
        let block = self.new_block();
        let which = self.temporary(self.int_type(), statement);
        self.exits.push(Exit::finally(
            self.finallies.len(),
            self.loops.len(),
            self.handlers.len(),
        ));
        self.finallies.push(Finally {
            block,
            which,
            depth: self.depth(),
            ways: Vec::new(),
        });
        self.try_clauses(statement);
        self.exits.pop();
        let ways = self.finallies.pop().map(|finally| finally.ways);
        let ways = ways.unwrap_or_default();
        let falls = !self.is_dead();
        if !falls && ways.is_empty() {
            // The `try` never ends, so nothing runs the block.
            return;
        }
        if falls {
            if !ways.is_empty() {
                self.store_which(which, 0, statement);
            }
            self.terminate(TerminatorKind::Goto(block), statement);
        }
        self.start(block);
        self.enter();
        for local in ways.iter().filter_map(|(leaving, _)| leaving.carried()) {
            self.drop_later(local);
        }
        self.block(statement, Role::Finally);
        // Each way on moves what it carries.
        self.forget();
        if !self.is_dead() && !ways.is_empty() {
            self.go_on(which, falls, &ways, statement);
        }
    }

    /// After the `finally` block of `statement`: each of `ways` goes on from outside the
    /// statement, and falling through, when it `falls`, to what follows it.
    fn go_on(
        &mut self,
        which: Local,
        falls: bool,
        ways: &[(Leaving<'db>, NodeId)],
        statement: NodeId,
    ) {
        let next = self.new_block();
        let mut blocks = vec![next];
        blocks.extend(ways.iter().map(|_| self.new_block()));
        self.switch(which, &blocks, statement);
        for (&block, &(leaving, node)) in blocks[1..].iter().zip(ways) {
            self.start(block);
            match leaving {
                Leaving::Error(ty, local) => {
                    self.fail(Operand::Move(Place::from(local)), ty, node);
                }
                Leaving::Return(value) => {
                    self.enter();
                    if let Some(value) = value {
                        self.drop_later(value);
                    }
                    self.return_held(value, node);
                }
                Leaving::Break | Leaving::Continue => self.leave_pass(node),
            }
        }
        self.join(falls.then_some(next));
    }

    /// Takes the way out `leaving`, from `node`, to the `finally` block at `position` in
    /// `finallies`, which goes on from there. The caller has left the blocks inside, and moves
    /// what `leaving` carries.
    pub(crate) fn run_finally(&mut self, position: usize, leaving: Leaving<'db>, node: NodeId) {
        let finally = &self.finallies[position];
        let (block, which, depth) = (finally.block, finally.which, finally.depth);
        let known = finally.ways.iter().position(|(way, _)| way.same(&leaving));
        let number = if let Some(number) = known {
            number
        } else {
            let own = leaving
                .carried()
                .map(|local| self.temporary(self.local_type(local), node));
            let way = own.map_or(leaving, |local| leaving.carrying(local));
            let ways = &mut self.finallies[position].ways;
            ways.push((way, node));
            ways.len() - 1
        };
        // Stored before the temporaries are dropped, since it may be one of them.
        let own = self.finallies[position].ways[number].0.carried();
        if let (Some(own), Some(local)) = (own, leaving.carried()) {
            let value = Rvalue::Use(Operand::Move(Place::from(local)));
            self.assign(Place::from(own), value, node);
        }
        self.drop_temporaries(depth, node);
        self.store_which(which, number + 1, node);
        self.terminate(TerminatorKind::Goto(block), node);
    }

    /// Stores the way out `number` in `which`.
    fn store_which(&mut self, which: Local, number: usize, node: NodeId) {
        let number = i128::try_from(number).unwrap_or(i128::MAX);
        let constant = Constant::integer(self.int_type(), number);
        self.assign(
            Place::from(which),
            Rvalue::Use(Operand::Constant(constant)),
            node,
        );
    }
}
