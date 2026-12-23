//! Turning a body's blocks and jumps into SPIR-V's structured control flow.
//!
//! SPIR-V does not take a free graph of blocks. Every branch names the *merge block* where its
//! arms meet, every loop names its merge block and its *continue block*, and an arm may leave
//! only to its own merge block, or to the merge or continue block of the innermost loop around
//! it, or by returning. The mid-level IR has none of that, only jumps, but they all come from
//! Baryon's `if`, `match`, `while` and `for`, so the shape can be found again.
//!
//! The method is Norman Ramsey's ("Beyond Relooper", 2022): walk the tree of dominators, write
//! a block reached by one jump where that jump is, and write a block reached by several after
//! the construct their paths come out of. One case needs more: two paths that come out of one
//! construct and then go to different blocks. Each such path stores where it is going in a
//! variable first, and the code after the construct tests it. Baryon's plain loops and branches
//! never need the variable; a `break` out of a loop whose `while` test also ends it, with
//! different blocks after each, does.

use crate::Unsupported;
use crate::code::BlockIndex;
use crate::function::Function;
use crate::module::Id;
use crate::opcode::Opcode;
use std::collections::{BTreeMap, BTreeSet};

/// Where control is going when it comes out of a construct: each block it may be heading for,
/// with the written blocks that jumped there. Empty when control never comes out.
pub(crate) type Pending = BTreeMap<usize, Vec<BlockIndex>>;

/// A loop being written.
pub(crate) struct Loop {
    /// The block it starts at.
    header: usize,
    /// Where a `continue` goes.
    again: Id,
    /// Where a `break` goes.
    after: Id,
    /// The blocks the loop's own blocks jumped out to.
    exits: Pending,
}

/// Adds the jumps of `more` to `pending`.
fn join(pending: &mut Pending, more: Pending) {
    for (target, from) in more {
        pending.entry(target).or_default().extend(from);
    }
}

impl Function<'_, '_, '_> {
    /// Writes the whole body, from its entry block.
    pub(crate) fn blocks(&mut self) -> Result<(), Unsupported> {
        let pending = self.tree(0)?;
        assert!(
            pending.is_empty(),
            "every path of a body ends in a return or an unreachable block"
        );
        Ok(())
    }

    /// Writes `block` and every block it dominates into the open block, and returns where
    /// control goes from the block left open, which is ended already when it goes nowhere.
    fn tree(&mut self, block: usize) -> Result<Pending, Unsupported> {
        let members = self.graph.members(block).clone();
        if members.is_empty() {
            return self.node(block);
        }
        let header = self.kernel.module.id();
        let start = self.kernel.module.id();
        let again = self.kernel.module.id();
        let after = self.kernel.module.id();
        self.code.branch(header);
        self.code.open(header);
        self.code
            .end(Opcode::LoopMerge, &[after.word(), again.word(), 0]);
        self.code.branch(start);
        self.code.open(start);
        self.loops.push(Loop {
            header: block,
            again,
            after,
            exits: Pending::new(),
        });
        let pending = self.node(block)?;
        assert!(
            pending.is_empty(),
            "a loop's body leaves only through its loop"
        );
        let exits = self.loops.pop().map(|finished| finished.exits);
        self.code.open(again);
        self.code.branch(header);
        self.code.open(after);
        let exits = exits.unwrap_or_default();
        if exits.is_empty() {
            self.code.end(Opcode::Unreachable, &[]);
            return Ok(exits);
        }
        let within = self.loops.last().map(|open| open.header);
        let graph = &self.graph;
        let children = graph.children(&members, |child| {
            within.is_none_or(|header| graph.members(header).contains(&child))
        });
        self.after(exits, &children)
    }

    /// Writes `block`'s own code, then the blocks where the paths out of it meet again.
    fn node(&mut self, block: usize) -> Result<Pending, Unsupported> {
        let pending = self.block(block)?;
        let within = self.loops.last().map(|open| open.header);
        let graph = &self.graph;
        let children = graph.children(&BTreeSet::from([block]), |child| {
            graph.merges(child)
                && within.is_none_or(|header| graph.members(header).contains(&child))
        });
        self.after(pending, &children)
    }

    /// Writes each of `children` where control reaches it, after a construct that `pending`
    /// comes out of.
    fn after(&mut self, mut pending: Pending, children: &[usize]) -> Result<Pending, Unsupported> {
        if pending.is_empty() {
            return Ok(pending);
        }
        for &child in children {
            let Some(from) = pending.remove(&child) else {
                continue;
            };
            if pending.is_empty() {
                pending = self.tree(child)?;
                if pending.is_empty() {
                    return Ok(pending);
                }
                continue;
            }
            let going = self.choose(child, &from, &pending);
            let [then, merge] = [self.kernel.module.id(), self.kernel.module.id()];
            self.code.select_branch(going, then, merge, merge);
            self.code.open(then);
            let more = self.tree(child)?;
            if !more.is_empty() {
                self.code.branch(merge);
                join(&mut pending, more);
            }
            self.code.open(merge);
        }
        Ok(self.leave(pending))
    }

    /// The condition that control is heading for `target`, whose jumps are `from`, rather than
    /// for one of `others`: every jump stores its target first.
    fn choose(&mut self, target: usize, from: &[BlockIndex], others: &Pending) -> Id {
        let word = self.kernel.module.integer(32);
        let selector = match self.selector {
            Some(selector) => selector,
            None => self.code.variable(&mut self.kernel.module, word),
        };
        self.selector = Some(selector);
        let all = others
            .iter()
            .map(|(&target, from)| (target, from.as_slice()));
        for (target, from) in all.chain([(target, from)]) {
            let number = self.kernel.module.constant(32, target as u64);
            for &block in from {
                if self.stored.insert(block) {
                    let operands = [selector.word(), number.word()];
                    self.code.act_in(block, Opcode::Store, &operands);
                }
            }
        }
        let number = self.kernel.module.constant(32, target as u64);
        let stored = self.emit(Opcode::Load, word, &[selector]);
        let condition = self.kernel.module.bool();
        self.emit(Opcode::IEqual, condition, &[stored, number])
    }

    /// Settles jumps that the open block makes on their behalf: those that go to the innermost
    /// loop's header or out of it are made now, and the others stay pending.
    fn leave(&mut self, mut pending: Pending) -> Pending {
        let settled: Vec<usize> = pending
            .keys()
            .copied()
            .filter(|&target| self.loop_jump(target).is_some())
            .collect();
        for target in settled {
            let Some(from) = pending.remove(&target) else {
                continue;
            };
            if pending.is_empty() {
                self.jump_for(target, from);
                return pending;
            }
            let going = self.choose(target, &from, &pending);
            let [then, merge] = [self.kernel.module.id(), self.kernel.module.id()];
            self.code.select_branch(going, then, merge, merge);
            self.code.open(then);
            self.jump_for(target, from);
            self.code.open(merge);
        }
        pending
    }

    /// Where a jump to `target` goes when the innermost loop decides it: its continue block, or
    /// its merge block for a target outside it. `None` for a target inside the loop, or when
    /// there is no loop.
    fn loop_jump(&self, target: usize) -> Option<Id> {
        let open = self.loops.last()?;
        if target == open.header {
            Some(open.again)
        } else if self.graph.members(open.header).contains(&target) {
            None
        } else {
            Some(open.after)
        }
    }

    /// Ends the open block with a jump to `target` through the innermost loop, for the jumps
    /// `from`, which already stored their target if the code after the loop will test it.
    fn jump_for(&mut self, target: usize, mut from: Vec<BlockIndex>) {
        let Some(label) = self.loop_jump(target) else {
            return;
        };
        from.push(self.code.current());
        self.code.branch(label);
        if let Some(open) = self.loops.last_mut()
            && target != open.header
        {
            open.exits.entry(target).or_default().extend(from);
        }
    }

    /// Goes from the open block to `target`: writes it here when this is the only way to it,
    /// and otherwise jumps through the innermost loop or leaves the jump pending.
    pub(crate) fn go(&mut self, target: usize) -> Result<Pending, Unsupported> {
        if self.loop_jump(target).is_some() {
            self.jump_for(target, Vec::new());
            Ok(Pending::new())
        } else if self.graph.merges(target) {
            Ok(Pending::from([(target, vec![self.code.current()])]))
        } else {
            self.tree(target)
        }
    }

    /// Branches on `condition` from the open block to the blocks `then` and `otherwise`, and
    /// leaves the block where they meet open, unless neither gets there.
    pub(crate) fn fork(
        &mut self,
        condition: Id,
        then: usize,
        otherwise: usize,
    ) -> Result<Pending, Unsupported> {
        self.fork_to(condition, then, |function| function.go(otherwise))
    }

    /// Branches to the block of the first of `cases` whose number `value`, `bits` wide, is, or
    /// to `otherwise` when it is none of them, as [`fork`](Self::fork) does.
    pub(crate) fn switch(
        &mut self,
        value: Id,
        bits: u32,
        cases: &[(u64, usize)],
        otherwise: usize,
    ) -> Result<Pending, Unsupported> {
        let [(number, target), rest @ ..] = cases else {
            return self.go(otherwise);
        };
        let number = self.kernel.module.constant(bits, *number);
        let condition = self.kernel.module.bool();
        let chosen = self.emit(Opcode::IEqual, condition, &[value, number]);
        self.fork_to(chosen, *target, |function| {
            function.switch(value, bits, rest, otherwise)
        })
    }

    /// Branches on `condition` to the block `then` or to what `otherwise` writes into the
    /// block it finds open, as [`fork`](Self::fork) says.
    fn fork_to(
        &mut self,
        condition: Id,
        then: usize,
        otherwise: impl FnOnce(&mut Self) -> Result<Pending, Unsupported>,
    ) -> Result<Pending, Unsupported> {
        let labels = [self.kernel.module.id(), self.kernel.module.id()];
        let merge = self.kernel.module.id();
        self.code
            .select_branch(condition, labels[0], labels[1], merge);
        let mut pending = Pending::new();
        self.code.open(labels[0]);
        let more = self.go(then)?;
        if !more.is_empty() {
            self.code.branch(merge);
            join(&mut pending, more);
        }
        self.code.open(labels[1]);
        let more = otherwise(self)?;
        if !more.is_empty() {
            self.code.branch(merge);
            join(&mut pending, more);
        }
        self.code.open(merge);
        if pending.is_empty() {
            self.code.end(Opcode::Unreachable, &[]);
        }
        Ok(pending)
    }
}
