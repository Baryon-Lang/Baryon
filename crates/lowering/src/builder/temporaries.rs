//! The temporaries of the function being lowered: making them, and dropping each one that owns
//! memory when its statement ends, right after the call that consumes it, or on an early exit.
//! A child of `builder` so it can reach the builder's private state.

use super::Builder;
use mir::{Local, LocalKind, Place, StatementKind};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Mode, Type, TypeKind};

impl<'db> Builder<'db> {
    /// A new temporary of type `ty`, for the value of `node`.
    pub(crate) fn temporary(&mut self, ty: Type<'db>, node: NodeId) -> Local {
        self.body
            .push_local(ty, LocalKind::Temporary, self.tree.span(node))
    }

    /// Marks the temporary `local` to be dropped when the current statement ends, if its type
    /// owns memory.
    pub(crate) fn drop_later(&mut self, local: Local) {
        if self.needs_drop(self.local_type(local))
            && let Some(scope) = self.temporaries.last_mut()
        {
            scope.push(local);
        }
    }

    /// Computes `node` into the temporary `local` and marks it to be dropped when the statement
    /// ends. A value that can raise part way through being built is marked first, so the error
    /// drops what was built (roadmap 1.9.108); any other is marked after, the order fusion
    /// expects.
    pub(crate) fn build_temporary(&mut self, local: Local, ty: Type<'db>, node: NodeId) {
        if self.raises_while_built(node) {
            self.drop_later(local);
            self.write(Place::from(local), ty, node);
        } else {
            self.write(Place::from(local), ty, node);
            self.drop_later(local);
        }
    }

    /// Whether building `node` can raise after part of it is built, as a dict display whose
    /// second value raises: a call inside it declares errors, or a comprehension in it goes over
    /// a class's iterator, whose `__next__` may raise. `node` raising itself does not count,
    /// since a call that fails leaves its destination unwritten.
    pub(crate) fn raises_while_built(&self, node: NodeId) -> bool {
        self.tree
            .children(node)
            .any(|child| self.raises_within(child))
    }

    /// Whether computing `node`, or anything inside it, can raise: see
    /// [`raises_while_built`](Self::raises_while_built).
    fn raises_within(&self, node: NodeId) -> bool {
        let over_class = || {
            self.tree.kind(node) == SyntaxKind::Comprehension
                && self
                    .tree
                    .child(node, Role::Iterator)
                    .is_some_and(|iterator| {
                        matches!(self.ty(iterator).kind(self.db), TypeKind::Struct(_))
                    })
        };
        !self.typed.errors(node).is_empty() || over_class() || self.raises_while_built(node)
    }

    /// Starts a statement, or a condition, whose owning temporaries are dropped when it ends.
    pub(crate) fn enter(&mut self) {
        self.temporaries.push(Vec::new());
    }

    /// Ends what [`enter`](Self::enter) started, for `node`: drops its owning temporaries, the
    /// last made first, unless control cannot get here, when the exit that left already dropped
    /// them.
    pub(crate) fn leave(&mut self, node: NodeId) {
        let locals = self.temporaries.pop().unwrap_or_default();
        if !self.dead {
            for local in locals.into_iter().rev() {
                self.push(StatementKind::Drop(Place::from(local)), node);
            }
        }
    }

    /// Drops the owning temporary `local` now, for `node`, rather than when its statement ends.
    /// A whole-array sum drops its temporary right after the call that sums it, so array
    /// expansion finds the three statements it fuses together, even when the sum is an argument
    /// of a longer statement, `print((a * b).sum())`.
    pub(crate) fn drop_now(&mut self, local: Local, node: NodeId) {
        for scope in &mut self.temporaries {
            scope.retain(|&temporary| temporary != local);
        }
        self.push(StatementKind::Drop(Place::from(local)), node);
    }

    /// Stops treating the owning temporary `local` as one to drop when its statement ends,
    /// because the code that follows moves it, after a call that may fail has run.
    pub(crate) fn forget_temporary(&mut self, local: Local) {
        for scope in &mut self.temporaries {
            scope.retain(|&temporary| temporary != local);
        }
    }

    /// Ends what [`enter`](Self::enter) started without dropping its temporaries, which the
    /// code that follows moves: what a temporary needs while calls that may fail run, and no
    /// longer after (the `managers` module).
    pub(crate) fn forget(&mut self) {
        self.temporaries.pop();
    }

    /// Whether [`drop_all`](Self::drop_all) would drop `local`: a variable or `Owned` parameter
    /// that owns memory, or an owning temporary of a statement being lowered.
    pub(crate) fn dropped_on_exit(&self, local: Local) -> bool {
        self.temporaries
            .iter()
            .flatten()
            .any(|&temporary| temporary == local)
            || self.owners().contains(&local)
    }

    /// How many temporary scopes are open, for [`drop_temporaries`](Self::drop_temporaries).
    pub(crate) fn depth(&self) -> usize {
        self.temporaries.len()
    }

    /// Drops the owning temporaries of every scope past the first `depth`, innermost first, for
    /// a jump out of those scopes to `node`'s handler. The scopes stay open: the code after the
    /// jump is unreachable, and each scope still ends where it was entered.
    pub(crate) fn drop_temporaries(&mut self, depth: usize, node: NodeId) {
        let temporaries: Vec<Local> = self
            .temporaries
            .get(depth..)
            .unwrap_or_default()
            .iter()
            .flatten()
            .rev()
            .copied()
            .collect();
        for local in temporaries {
            self.push(StatementKind::Drop(Place::from(local)), node);
        }
    }

    /// Before leaving the function at `node`: drops the owning temporaries of every statement
    /// being lowered, then every variable and `Owned` parameter that owns memory, the last
    /// declared first. Borrowed parameters belong to the caller.
    pub(crate) fn drop_all(&mut self, node: NodeId) {
        let temporaries: Vec<Local> = self.temporaries.iter().flatten().rev().copied().collect();
        for local in temporaries {
            self.push(StatementKind::Drop(Place::from(local)), node);
        }
        for local in self.owners() {
            self.push(StatementKind::Drop(Place::from(local)), node);
        }
    }

    /// Every variable and `Owned` parameter that owns memory, the last declared first.
    fn owners(&self) -> Vec<Local> {
        (1..self.body.locals.len())
            .rev()
            .map(Local::new)
            .filter(|&local| {
                let declaration = &self.body.locals[local.index()];
                let owner = match &declaration.kind {
                    LocalKind::Parameter { mode, .. } => *mode == Mode::Owned,
                    LocalKind::Variable { .. } => true,
                    LocalKind::Return | LocalKind::Temporary => false,
                };
                owner && self.needs_drop(declaration.ty)
            })
            .collect()
    }
}
