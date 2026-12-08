//! `and` and `or`, and the working place a chain of links keeps its result in while it runs,
//! which chained comparisons share (the `operators` module).

use crate::builder::Builder;
use mir::{Operand, Place, Rvalue, TerminatorKind};
use syntax::{NodeId, Operator, Role};

impl Builder<'_> {
    /// `a and b` and `a or b`, into `target`: each operand is computed only when the ones before
    /// it did not decide the result.
    pub(crate) fn boolean(&mut self, target: &Place, node: NodeId) {
        let is_and = self.tree.node(node).operator() == Operator::And;
        let items: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        let place = &self.working_place(target, items.len(), node);
        let boolean = self.boolean_type();
        let mut join = None;
        for (index, item) in items.into_iter().enumerate() {
            if index > 0 {
                let next = self.new_block();
                let end = *join.get_or_insert_with(|| self.new_block());
                let (then, otherwise) = if is_and { (next, end) } else { (end, next) };
                self.terminate(
                    TerminatorKind::Branch {
                        condition: Operand::Copy(place.clone()),
                        then,
                        otherwise,
                    },
                    item,
                );
                self.start(next);
            }
            self.write(place.clone(), boolean, item);
        }
        if let Some(end) = join {
            self.terminate(TerminatorKind::Goto(end), node);
            self.start(end);
        }
        self.finish_working(target, place, node);
    }

    /// Where a chain of `parts` links, `a and b` or `lo < x < hi`, keeps its result while it
    /// runs: a new `bool` temporary when there is more than one link and `target` is in a
    /// variable or parameter, which a later link may read, as `found = hit or found` does
    /// (roadmap 1.9.167); otherwise `target` itself, which no operand can name.
    pub(crate) fn working_place(&mut self, target: &Place, parts: usize, node: NodeId) -> Place {
        if parts > 1 && !self.local_name(target.local).is_empty() {
            Place::from(self.temporary(self.boolean_type(), node))
        } else {
            target.clone()
        }
    }

    /// Copies the result of a chain from `working` into `target` once every link has run,
    /// unless they are the same place.
    pub(crate) fn finish_working(&mut self, target: &Place, working: &Place, node: NodeId) {
        if working != target {
            self.assign(
                target.clone(),
                Rvalue::Use(Operand::Copy(working.clone())),
                node,
            );
        }
    }
}
