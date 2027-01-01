//! Sharing the drops before one that may panic.
//!
//! A drop that runs a `__del__` or closes a file names its line in a backtrace when it panics, so
//! each exit keeps one of its own. What an exit drops before it is the same as in the others, and
//! a `main` that holds a window and much else would free all that once for each call that can fail
//! (roadmap 2.78). So the exits share those drops too: each first writes down which one it is, and
//! after the shared drops a switch leads back to its own.

use super::{End, Sharing, Step, grouped};
use mir::{
    BasicBlock, BlockId, Constant, LocalKind, Operand, Place, Rvalue, Statement, StatementKind,
    Terminator, TerminatorKind,
};
use types::Type;

/// How many drops must go away for a switch to be worth it: each drop is some ten instructions,
/// and a switch with its blocks is about as long as two.
const WORTH: usize = 8;

impl<'db> Sharing<'_, 'db> {
    /// Takes the drop that names its line off the end of blocks that are otherwise alike before
    /// it, so that [`round`](Self::round) can join the rest. `integer` is the type of the number
    /// that tells the blocks apart. Returns whether it found any.
    pub(super) fn part(&mut self, integer: Type<'db>) -> bool {
        let blocks = (0..self.body.blocks.len()).filter(|&index| self.end(index).is_some());
        let groups: Vec<Vec<usize>> = grouped(blocks, |index| {
            let Some(Step::Drop(place, Some(_))) = self.steps[index].last() else {
                return None;
            };
            self.end(index).map(|end: End| (end, place.clone()))
        });
        let mut found = false;
        for group in groups {
            // Blocks that have nothing in common before the drop gain nothing.
            let alike = grouped(group, |index| {
                let steps = &self.steps[index];
                steps.len().checked_sub(2).map(|at| steps[at].clone())
            });
            let (mut chosen, mut saved) = (Vec::new(), 0);
            for blocks in alike.into_iter().filter(|blocks| blocks.len() > 1) {
                saved += (blocks.len() - 1) * self.common(&blocks);
                chosen.extend(blocks);
            }
            if saved >= WORTH {
                self.part_from(&chosen, integer);
                found = true;
            }
        }
        found
    }

    /// How many steps before the last one all of `blocks` have in common.
    fn common(&self, blocks: &[usize]) -> usize {
        let before = |index: usize| self.steps[index].iter().rev().skip(1);
        let first = blocks[0];
        blocks.iter().fold(self.steps[first].len(), |length, &it| {
            let pairs = before(first).zip(before(it)).take(length);
            pairs.take_while(|(one, other)| one == other).count()
        })
    }

    /// Gives the last step of each of `blocks`, which go the same way, a block of its own, reached
    /// through one switch on the number that the block sets before its steps.
    fn part_from(&mut self, blocks: &[usize], integer: Type<'db>) {
        let which = self
            .body
            .push_local(integer, LocalKind::Temporary, self.body.span);
        let mut own: Vec<(i128, BlockId)> = Vec::new();
        for (&index, number) in blocks.iter().zip(0..) {
            own.push((number, BlockId::new(self.split(index, 1))));
            let steps = self.steps[index].len();
            let block = &mut self.body.blocks[index];
            let number = Operand::Constant(Constant::integer(integer, number));
            let set = Statement {
                kind: StatementKind::Assign(which.into(), Rvalue::Use(number)),
                span: block.terminator.span,
            };
            block.statements.insert(block.statements.len() - steps, set);
        }
        let Some((_, otherwise)) = own.pop() else {
            return;
        };
        self.steps.push(Vec::new());
        let switch = BlockId::new(self.body.blocks.len());
        self.body.blocks.push(BasicBlock {
            statements: Vec::new(),
            terminator: Terminator {
                kind: TerminatorKind::Switch {
                    value: Operand::Copy(Place::from(which)),
                    cases: own,
                    otherwise,
                },
                span: self.body.span,
            },
        });
        for &index in blocks {
            self.go_to(index, 1, switch);
        }
    }
}
