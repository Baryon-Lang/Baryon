//! `and`, `or` and chains of comparisons, `a < b < c`: each link is computed only when the ones
//! before it did not decide the result, which a working place holds while the chain runs. One
//! link's comparison is in the `operators` module.

use crate::builder::Builder;
use crate::operators::comparison;
use mir::{Operand, Place, Rvalue, TerminatorKind};
use syntax::{NodeId, Operator, Role};

impl<'db> Builder<'db> {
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

    /// A comparison chain, `a < b <= c`, into `place`: each link is computed only when the ones
    /// before it held, and each operand is computed once.
    pub(crate) fn compare(&mut self, target: &Place, node: NodeId) {
        let Some(mut left) = self.tree.child(node, Role::Left) else {
            return;
        };
        let comparators: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        let place = &self.working_place(target, comparators.len(), node);
        let reads_again = comparators.len() > 1
            && comparators.iter().any(|&link| {
                let operator = self.tree.node(link).operator();
                self.is_operator_call(link) || comparison(operator).is_none()
            });
        let mut evaluated = Vec::new();
        let mut join = None;
        let mut previous: Option<Operand<'db>> = None;
        for (index, comparator) in comparators.into_iter().enumerate() {
            let Some(right) = self.tree.child(comparator, Role::Right) else {
                return;
            };
            if index > 0 {
                let next = self.new_block();
                let end = *join.get_or_insert_with(|| self.new_block());
                self.terminate(
                    TerminatorKind::Branch {
                        condition: Operand::Copy(place.clone()),
                        then: next,
                        otherwise: end,
                    },
                    comparator,
                );
                self.start(next);
            }
            // An operand that two links read is computed once, before the first of them (the
            // `evaluation_order` module), where a link does not hand it to the next.
            if reads_again {
                let operands = if index == 0 {
                    vec![left, right]
                } else {
                    vec![right]
                };
                evaluated.extend(self.evaluate_in_order(&operands));
            }
            let operator = self.tree.node(comparator).operator();
            previous = self.comparison(place.clone(), operator, left, right, previous, comparator);
            left = right;
        }
        self.forget_evaluated(&evaluated);
        if let Some(end) = join {
            self.terminate(TerminatorKind::Goto(end), node);
            self.start(end);
        }
        self.finish_working(target, place, node);
    }
}
