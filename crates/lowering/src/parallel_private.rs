//! The variables a `prange` or `simd` loop body assigns afresh although they were first bound
//! before the loop, such as the second of two loops that both say `for i in prange(n):`,
//! `x = 3` in a loop after an earlier loop's `x = 2`, or a `case w:` capture of a `w` an `if`
//! before the loop assigns.
//!
//! Lowering keys a variable by its first binding in the function, so such a variable looks
//! bound before the loop, as a shared one does. The checker shares only the variables
//! definitely assigned when the loop starts, minus the loop's own variable (its `parallel`
//! module), and these are not: a variable it shares may be assigned in the body only as a
//! reduction, `x = min(x, e)` or `x = max(x, e)`, so any other assignment to a name bound
//! before the loop names a variable private to each iteration. The outlined body gives each one
//! a local of its own, as it does a variable first bound inside it (roadmap 1.9.976).

use crate::builder::Builder;
use database::Definition;
use mir::ReductionOperator;
use std::collections::BTreeSet;
use syntax::{NodeId, Role, SyntaxKind};

impl Builder<'_> {
    /// The bindings, from before the loop `statement`, of the variables its body or its own
    /// target assigns afresh: each iteration's own.
    pub(crate) fn rebound(&self, statement: NodeId) -> BTreeSet<NodeId> {
        let loop_start = self.tree.span(statement).start();
        let mut nodes = Vec::new();
        self.descendants(statement, &mut nodes);
        let mut names = Vec::new();
        for &node in &nodes {
            match self.tree.kind(node) {
                SyntaxKind::AugmentedAssign | SyntaxKind::Delete => {}
                SyntaxKind::Assign if self.reduces_itself(node) => {}
                // A `case` capture, `case w:` or `case [*rest]:`, binds its name as an
                // assignment does (roadmap 1.9.859); left out, a capture of a name the code
                // before the loop assigns on some path wrote and freed that one variable from
                // every worker.
                SyntaxKind::ExceptHandler | SyntaxKind::PatternAs | SyntaxKind::PatternStar => {
                    names.extend(self.tree.children_with(node, Role::Name));
                }
                SyntaxKind::PatternMapping => {
                    names.extend(self.tree.children_with(node, Role::Rest));
                }
                _ => {
                    for target in self.tree.children_with(node, Role::Target) {
                        self.target_names(target, &mut names);
                    }
                }
            }
        }
        names
            .into_iter()
            .filter_map(|name| match self.definition(name) {
                Some(&Definition::Local(binding))
                    if self.tree.span(binding).start() < loop_start =>
                {
                    Some(binding)
                }
                _ => None,
            })
            .collect()
    }

    /// Adds to `names` each name the assignment target `target` binds: the name itself, or
    /// each name a tuple or list target unpacks into. An element or field target binds none.
    fn target_names(&self, target: NodeId, names: &mut Vec<NodeId>) {
        match self.tree.kind(target) {
            SyntaxKind::Name => names.push(target),
            SyntaxKind::Tuple | SyntaxKind::List | SyntaxKind::Starred => {
                for child in self.tree.children(target) {
                    self.target_names(child, names);
                }
            }
            _ => {}
        }
    }

    /// Whether the assignment `statement` is `x = min(x, e)` or `x = max(x, e)`: the one
    /// assignment the checker allows to a shared variable, which reduces into it.
    fn reduces_itself(&self, statement: NodeId) -> bool {
        let targets: Vec<NodeId> = self.tree.children_with(statement, Role::Target).collect();
        let [target] = targets.as_slice() else {
            return false;
        };
        let first = self
            .tree
            .child(statement, Role::Value)
            .and_then(|value| self.tree.child(value, Role::Arguments))
            .and_then(|arguments| self.tree.children_with(arguments, Role::Item).next());
        self.min_max_reduction(statement).is_some()
            && first.is_some_and(|first| {
                self.tree.kind(first) == SyntaxKind::Name
                    && self.definition(first).is_some()
                    && self.definition(first) == self.definition(*target)
            })
    }

    /// The reduction `x = min(x, …)` or `x = max(x, …)` makes, from the assignment
    /// `statement`; `None` when its value is not a call of `min` or `max`.
    pub(crate) fn min_max_reduction(&self, statement: NodeId) -> Option<ReductionOperator> {
        let value = self.tree.child(statement, Role::Value)?;
        let function = self.tree.child(value, Role::Function)?;
        match self.definition(function)? {
            Definition::Builtin("min") => Some(ReductionOperator::Min),
            Definition::Builtin("max") => Some(ReductionOperator::Max),
            _ => None,
        }
    }

    /// Whether the name `target` names a variable bound before the `prange` loop that begins
    /// at `loop_start`, and so shared by its iterations, unless the loop assigns it afresh
    /// and so it is in `rebound`.
    pub(crate) fn is_shared_name(
        &self,
        target: NodeId,
        loop_start: u32,
        rebound: &BTreeSet<NodeId>,
    ) -> bool {
        matches!(self.definition(target), Some(&Definition::Local(binding))
            if self.tree.span(binding).start() < loop_start && !rebound.contains(&binding))
    }
}
