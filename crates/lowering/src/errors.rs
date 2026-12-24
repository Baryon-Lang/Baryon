//! Errors (language reference, "Errors and panics"; decisions 0005 and 0018): a call that can
//! fail gets an error edge, `raise` fails, and `try` with its `except` clauses catches.
//!
//! An error never unwinds. Each place an error can start, a fallible call's error edge or a
//! `raise`, goes to one of two places, decided here while lowering:
//!
//! - the `except` clause of the innermost enclosing `try` that names the error's type: the
//!   error is stored where the clause keeps it, the temporaries made since the `try` began are
//!   dropped, and control jumps to the clause's body;
//! - otherwise the caller: everything the function owns is dropped, and a
//!   [`Raise`](mir::TerminatorKind::Raise) returns the error.
//!
//! At an error edge the error local holds one of the callee's errors. A callee with one error
//! type needs no test; with several, a [`Switch`](mir::TerminatorKind::Switch) on its
//! [`ErrorIndex`](mir::Rvalue::ErrorIndex) picks the block for each, and each block reads the
//! error with the [`Error`](mir::Projection::Error) projection.

use crate::builder::{Builder, Clause, Handler};
use crate::finally::Leaving;
use database::Definition;
use mir::{
    BlockId, Constant, ErrorEdge, Local, Operand, Place, Projection, Rvalue, TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Nominal, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The error edge for a call `node` that can fail with `errors`: a new local to receive the
    /// error and a new block to go to. `None` for a call that cannot fail.
    pub(crate) fn error_edge(&mut self, errors: &[Type<'db>], node: NodeId) -> Option<ErrorEdge> {
        if errors.is_empty() {
            return None;
        }
        let nothing = Type::new(self.db, TypeKind::None);
        let ty = Type::new(
            self.db,
            TypeKind::Fallible {
                value: nothing,
                errors: errors.to_vec(),
            },
        );
        Some(ErrorEdge {
            error: self.temporary(ty, node),
            target: self.new_block(),
        })
    }

    /// The code at a call's error edge, in the edge's block: each error the call can fail with
    /// goes where [`fail`](Self::fail) sends it.
    pub(crate) fn dispatch(&mut self, edge: &ErrorEdge, errors: &[Type<'db>], node: NodeId) {
        self.dispatch_except(edge, errors, node, None);
    }

    /// [`dispatch`](Self::dispatch), except that the error type `stop.0` goes to the block
    /// `stop.1` instead: how a loop over a class's `__next__` ends at `StopIteration`
    /// (decision 0053). The stopping error has no fields, so it needs no drop.
    pub(crate) fn dispatch_except(
        &mut self,
        edge: &ErrorEdge,
        errors: &[Type<'db>],
        node: NodeId,
        stop: Option<(Type<'db>, BlockId)>,
    ) {
        self.start(edge.target);
        let place = Place::from(edge.error);
        let error = |position: usize| {
            let position = u32::try_from(position).unwrap_or(u32::MAX);
            Operand::Move(place.clone().project(Projection::Error(position)))
        };
        let fail = |builder: &mut Self, position: usize, ty: Type<'db>| match stop {
            Some((stopping, block)) if stopping == ty => {
                builder.terminate(TerminatorKind::Goto(block), node);
            }
            _ => builder.fail(error(position), ty, node),
        };
        if let [only] = errors {
            return fail(self, 0, *only);
        }
        let which = self.temporary(self.int_type(), node);
        self.assign(Place::from(which), Rvalue::ErrorIndex(place.clone()), node);
        let blocks: Vec<BlockId> = errors.iter().map(|_| self.new_block()).collect();
        self.switch(which, &blocks, node);
        for (position, (&block, &ty)) in blocks.iter().zip(errors).enumerate() {
            self.start(block);
            fail(self, position, ty);
        }
    }

    /// Ends the current block with a switch on the `i64` in `which`: value `n` goes to the
    /// `n`th block, and any other value cannot happen.
    pub(crate) fn switch(&mut self, which: Local, blocks: &[BlockId], node: NodeId) {
        let otherwise = self.new_block();
        let cases = (0..).zip(blocks.iter().copied()).collect();
        self.terminate(
            TerminatorKind::Switch {
                value: Operand::Copy(Place::from(which)),
                cases,
                otherwise,
            },
            node,
        );
    }

    /// Fails at `node` with `error`, of the error type `ty`: to the innermost `except` that
    /// catches `ty`, or else to the caller.
    pub(crate) fn fail(&mut self, error: Operand<'db>, ty: Type<'db>, node: NodeId) {
        let found = self
            .handlers
            .iter()
            .enumerate()
            .rev()
            .find_map(|(index, handler)| {
                handler.clauses.iter().find_map(|clause| {
                    let position = clause.errors.iter().position(|&caught| caught == ty)?;
                    Some((index, handler.depth, clause.clone(), position))
                })
            });
        // The `with` blocks the error leaves call `__exit__` first (decision 0053), and a
        // `finally` block on the way takes the error on from there: those
        // inside the catching `try`, or all of them. The error waits in a temporary that an
        // error from `__exit__`, which replaces it, drops.
        let inside = found.as_ref().map_or(0, |&(index, ..)| {
            self.exits
                .iter()
                .position(|exit| exit.handlers() > index)
                .unwrap_or(self.exits.len())
        });
        let error = if self.exits.len() > inside {
            let held = self.temporary(ty, node);
            self.assign(Place::from(held), Rvalue::Use(error), node);
            self.enter();
            self.drop_later(held);
            let finally = self.exit_from(inside);
            self.forget();
            if let Some(finally) = finally {
                return self.run_finally(finally, Leaving::Error(ty, held), node);
            }
            Operand::Move(Place::from(held))
        } else {
            error
        };
        let found = found.map(|(_, depth, clause, position)| (depth, clause, position));
        let Some((depth, clause, position)) = found else {
            // The error may live in a variable or temporary that is about to be dropped, so it
            // moves out first.
            let error = match error {
                Operand::Move(place) if self.dropped_on_exit(place.local) => {
                    let held = self.temporary(ty, node);
                    self.assign(Place::from(held), Rvalue::Use(Operand::Move(place)), node);
                    Operand::Move(Place::from(held))
                }
                error => error,
            };
            self.drop_all(node);
            return self.terminate(TerminatorKind::Raise(error), node);
        };
        let local = Place::from(clause.locals[position]);
        if self.needs_drop(ty) {
            // The variable may still hold an error caught on an earlier pass.
            self.push(mir::StatementKind::Drop(local.clone()), node);
        }
        // Stored before the temporaries are dropped, since it may be one of them.
        self.assign(local, Rvalue::Use(error), node);
        self.drop_temporaries(depth, node);
        if let Some(which) = clause.which {
            let position = i128::try_from(position).unwrap_or(i128::MAX);
            let constant = Constant::integer(self.int_type(), position);
            self.assign(
                Place::from(which),
                Rvalue::Use(Operand::Constant(constant)),
                node,
            );
        }
        self.terminate(TerminatorKind::Goto(clause.block), node);
    }

    /// A bare `raise` inside an `except` clause: fails again with the error the clause caught.
    pub(crate) fn raise_again(&mut self, statement: NodeId) {
        let Some(clause) = self.caught.last().cloned() else {
            return;
        };
        let error = |position: usize| Operand::Move(Place::from(clause.locals[position]));
        let Some(which) = clause.which else {
            return self.fail(error(0), clause.errors[0], statement);
        };
        let blocks: Vec<BlockId> = clause.errors.iter().map(|_| self.new_block()).collect();
        self.switch(which, &blocks, statement);
        for (position, (&block, &ty)) in blocks.iter().zip(&clause.errors).enumerate() {
            self.start(block);
            self.fail(error(position), ty, statement);
        }
    }

    /// The body, the `except` clauses and the `else` of the `try` `statement`; the `finally`
    /// module lowers the rest. The body runs with the clauses as the innermost handler, and
    /// `else` straight after it, without them; each clause's body starts in its own block, and
    /// every path that finishes joins after them.
    pub(crate) fn try_clauses(&mut self, statement: NodeId) {
        let nodes: Vec<NodeId> = self.tree.children_with(statement, Role::Handler).collect();
        let mut clauses = Vec::with_capacity(nodes.len());
        for node in nodes {
            let Some(errors) = self.except_types(node) else {
                return self.unsupported(node, "this `except`");
            };
            let bound = self
                .tree
                .child(node, Role::Name)
                .and_then(|name| self.target_variable(name));
            let locals = match (errors.as_slice(), bound) {
                ([_], Some(variable)) => vec![variable],
                _ => errors.iter().map(|&ty| self.temporary(ty, node)).collect(),
            };
            let which = (errors.len() > 1).then(|| self.temporary(self.int_type(), node));
            clauses.push(Clause {
                node,
                errors,
                locals,
                which,
                block: self.new_block(),
            });
        }
        let depth = self.depth();
        self.handlers.push(Handler {
            clauses: clauses.clone(),
            depth,
        });
        self.block(statement, Role::Body);
        self.handlers.pop();
        // The clauses do not catch an error raised in `else`, and a body that never finishes
        // never reaches it.
        if !self.is_dead() {
            self.block(statement, Role::Else);
        }
        let mut end = None;
        self.jump(&mut end, statement);
        for clause in clauses {
            self.start(clause.block);
            self.enter();
            // The clause's body owns the error it caught, and drops it when it ends, as Python
            // deletes the name `e` of `except E as e:` there (roadmap 1.9.307, card 151); a
            // move out of `e` inside the body leaves nothing to drop.
            for &local in &clause.locals {
                self.drop_later(local);
            }
            self.caught.push(clause.clone());
            self.block(clause.node, Role::Body);
            self.caught.pop();
            self.leave(clause.node);
            self.jump(&mut end, clause.node);
        }
        self.join(end);
    }

    /// The error types an `except` names, one class or a parenthesized tuple of them, each once,
    /// each written as its name or through its module, `errs.Oops`. `None` when one is written
    /// some other way.
    fn except_types(&self, handler: NodeId) -> Option<Vec<Type<'db>>> {
        let written = self.tree.child(handler, Role::Type)?;
        let nodes: Vec<NodeId> = if self.tree.kind(written) == SyntaxKind::Tuple {
            self.tree.children_with(written, Role::Item).collect()
        } else {
            vec![written]
        };
        let mut errors: Vec<Type<'db>> = Vec::with_capacity(nodes.len());
        for node in nodes {
            // `module.Error` names the error through its module (roadmap 1.9.355).
            let named = match self.tree.kind(node) {
                SyntaxKind::Attribute => self.tree.child(node, Role::Attribute)?,
                _ => node,
            };
            let ty = match self.definition(named)? {
                &Definition::Item(file, name) => Type::new(
                    self.db,
                    TypeKind::Struct(Nominal {
                        file,
                        name,
                        arguments: Vec::new(),
                    }),
                ),
                _ => return None,
            };
            // A type named twice is caught once, as the checker reads it (roadmap 1.9.351).
            if !errors.contains(&ty) {
                errors.push(ty);
            }
        }
        Some(errors)
    }
}
