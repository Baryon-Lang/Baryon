//! List comprehensions (language reference, "Lists"): `[value for target in iterator if
//! condition]`, with any number of `for` clauses, each with any number of `if` conditions.
//!
//! A comprehension is the loops it reads as. `[x * x for x in xs if x > 0]` starts an empty list,
//! loops over `xs` as a `for` statement does, skips a pass whose condition is false, and appends
//! each value. A second `for` clause is a loop inside the first, as in Python, so
//! `[(i, j) for i in range(n) for j in range(i)]` makes the pairs with `j < i`, row by row.
//!
//! Each clause loops the way the `loops` module lowers a `for` statement: over `range`, an array,
//! a list, a tuple, a `str`, an iterator or a struct with a length and an index, and `enumerate`,
//! `zip` and `reversed` of them. `simd(range(…))` runs as its plain `range`, since `simd` only asks for
//! vectorizing and a comprehension has no sum whose order it could change. `prange` is a
//! statement's parallel loop, so the checker rejects a comprehension over it and lowering never
//! sees one. The temporaries a pass makes are dropped when the pass ends, so a pass that builds
//! text or a list frees it before the next.
//!
//! The same loops run a generator expression given to `sum`, `any` or `all` (roadmap 1.7.70):
//! what the innermost loop does with each value is the caller's, an [`Inner`], and `any` and
//! `all` leave every loop at the first value that settles them.

use crate::builder::Builder;
use crate::loops::Pass;
use mir::{Argument, Builtin, Callee, Local, Place, Rvalue, TerminatorKind};
use syntax::{NodeId, Role};
use types::{Type, TypeKind};

/// What the innermost loop of a comprehension or a generator does with one value, from the
/// current block, inside a scope of its own.
pub(crate) type Inner<'inner, 'db> = &'inner mut dyn FnMut(&mut Builder<'db>);

/// When the loops of a generator stop before their end: when the `bool` in `found`, which the
/// innermost loop writes, is `stop`, which then becomes `answer` too.
#[derive(Clone, Copy)]
pub(crate) struct Settled {
    /// What the last value was.
    pub(crate) found: Local,
    /// The result: `not stop` until a value settles it.
    pub(crate) answer: Local,
    /// The value that settles it, `True` for `any` and `False` for `all`.
    pub(crate) stop: bool,
}

impl<'db> Builder<'db> {
    /// The list comprehension `node` into `place`: an empty list, then one loop per `for`
    /// clause, outermost first, that appends the value on every pass whose conditions hold.
    ///
    /// Cost: one pass of the loops, and the appends' amortized growth of the list's buffer.
    pub(crate) fn list_comprehension(&mut self, place: &Place, node: NodeId) {
        let ty = self.ty(node);
        if self.list_element(ty, node).is_none() {
            return;
        }
        self.assign(place.clone(), Rvalue::Aggregate(ty, Vec::new()), node);
        self.each_value(node, None, &mut |builder| {
            builder.append_value(place, ty, node);
        });
    }

    /// The dict comprehension `{k: v for ...}`, or the set comprehension `{x for ...}`, into
    /// `place`: an empty `dict` or set, then, inside the innermost loop, the entry for each key
    /// and value set as `d[k] = v` sets it, so a key produced twice keeps its first place and its
    /// last value, as in Python, or each value added when it is new.
    pub(crate) fn dict_comprehension(&mut self, place: &Place, node: NodeId) {
        let ty = self.ty(node);
        self.assign(place.clone(), Rvalue::Aggregate(ty, Vec::new()), node);
        self.each_value(node, None, &mut |builder| {
            if ty.set_item(builder.db).is_none() {
                return builder.dict_comprehension_entry(place, node);
            }
            if let Some(value) = builder.tree.child(node, Role::Value) {
                builder.add_element(place, ty, value, node);
            }
        });
    }

    /// The loops of the comprehension or generator `node`, running `inner` for each value, until
    /// `settled` says to stop.
    pub(crate) fn each_value(
        &mut self,
        node: NodeId,
        settled: Option<Settled>,
        inner: Inner<'_, 'db>,
    ) {
        let clauses: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        self.clauses(&clauses, settled, inner);
    }

    /// The loops of `clauses`, the `for` clauses of a comprehension from the current one in,
    /// running `inner` inside the innermost.
    ///
    /// With `settled`, each loop looks at its `bool` after each pass, once the pass's
    /// temporaries are dropped, and leaves as a `break` does. An outer loop sees it settled by
    /// the loop inside it and leaves in turn.
    fn clauses(&mut self, clauses: &[NodeId], settled: Option<Settled>, inner: Inner<'_, 'db>) {
        let Some((&clause, rest)) = clauses.split_first() else {
            return inner(self);
        };
        let (Some(target), Some(iterator)) = (
            self.tree.child(clause, Role::Target),
            self.tree.child(clause, Role::Iterator),
        ) else {
            return;
        };
        // `simd` only asks for a vectorized loop, and a comprehension sums into nothing, so its
        // range runs as a plain one: the same values in the same order.
        let iterator = self.simd_range(iterator).unwrap_or(iterator);
        let pass: Pass<'_, 'db> = &mut |builder, next, end| {
            let conditions: Vec<NodeId> = builder
                .tree
                .children_with(clause, Role::Condition)
                .collect();
            for condition in conditions {
                let holds = builder.condition(condition);
                let passed = builder.new_block();
                builder.branch(holds, (passed, next), condition);
                builder.start(passed);
            }
            builder.enter();
            builder.clauses(rest, settled, inner);
            builder.leave(clause);
            match settled {
                Some(settled) if !builder.is_dead() => {
                    // The innermost loop tests its value; a loop around it, the answer so far.
                    let tested = if rest.is_empty() {
                        settled.found
                    } else {
                        settled.answer
                    };
                    builder.leave_when_settled(tested, settled, (next, end), clause);
                }
                _ => builder.jump(&mut Some(next), clause),
            }
        };
        if self.is_range(iterator) {
            self.range_loop(clause, target, iterator, pass);
        } else if self.is_dict_loop(iterator) {
            self.dict_loop(clause, target, iterator, pass);
        } else if !self.user_loop(clause, target, iterator, &mut *pass) {
            self.collection_loop(clause, target, iterator, pass);
        }
    }

    /// Appends the value of the comprehension `node`, converted to the element type of `ty`, to
    /// the list at `place`: [`Builtin::Append`] with the list `InOut` and the value `Owned`.
    fn append_value(&mut self, place: &Place, ty: Type<'db>, node: NodeId) {
        let (Some(value), &TypeKind::List(element)) =
            (self.tree.child(node, Role::Value), ty.kind(self.db))
        else {
            return;
        };
        let value = self.operand_as(value, element);
        let nothing = self.temporary(Type::new(self.db, TypeKind::None), node);
        self.then(node, |next| TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::Append),
            arguments: vec![Argument::InOut(place.clone()), Argument::Owned(value)],
            destination: Place::from(nothing),
            target: next,
            error: None,
        });
    }
}
