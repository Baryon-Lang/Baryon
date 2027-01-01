//! `for i in prange(start, stop, step):` (language reference, "Parallel and vector loops"; decision
//! 0018). The loop body becomes its own body, [outlined](mir::Body::outlined), that runs a chunk of
//! iterations in order; the loop becomes a [`ParallelFor`](mir::TerminatorKind::ParallelFor) that
//! runs it for every chunk on the runtime's threads. The chunk's loop is part of the body, so the
//! passes that make a serial loop faster, such as moving its index checks before it, work on a
//! parallel one too (roadmap 2.20).
//!
//! The outlined body takes, in order: the number of the chunk's first iteration, counted from 0;
//! the loop's start, when the loop does not start at 0 with step 1; each *shared* variable the
//! body uses, one assigned before the loop, borrowed when the body only reads it and `InOut` when
//! it writes into it; each shared scalar the body reduces into, such as `total += x` or `low =
//! min(low, x)`; each array listed in `accumulate=`, `InOut`, which the body only adds into (the
//! `accumulate` module); and the number of the first iteration after the chunk
//! ([`chunk_end`](mir::Body::chunk_end)). The loop variable is computed from the iteration number
//! as `start + iteration * step`. Variables first assigned in the body are private: they are the
//! outlined body's own, and are dropped when the iteration ends, where `continue` goes too. So are
//! the variables an earlier loop bound first that this one assigns afresh, such as a second `for i
//! in prange(n):` (the `parallel_private` module).
//!
//! A loop over device arrays runs on a GPU (decision 0099): it gets an error edge, as a call that
//! can raise does, for the `DeviceError` it can fail with. A device runs each iteration on its own,
//! so the body of such a loop runs the one its first parameter names and has no chunk.
//! So does the body of a loop that has a long loop in a long loop of its own, which gains nothing
//! from the chunk's loop around them (roadmap 2.39).
//!
//! The checker proved the body safe to run this way (its `parallel` module): shared arrays are
//! written only at the loop variable's index, shared scalars only as reductions, and nothing leaves
//! the loop early. The `shared_writes` module checks the finished body's changes once more, as a
//! second lock. Which variables the body writes, and how, is the `parallel_writes` module's.

use crate::accumulate::{Listed, pass_accumulated};
use crate::builder::Builder;
use crate::parallel_writes::lend_what_changes;
use crate::range_walks::Stride;
use database::Definition;
use mir::{
    Argument, BinaryOperator, Constant, Local, Operand, Place, Reduction, ReductionOperator,
    Rvalue, TerminatorKind,
};
use std::collections::BTreeMap;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Integer, Mode, Primitive, Type, TypeKind};

/// One shared variable a `prange` or `simd` loop's body uses: the place the body borrows and
/// its type, its name in the outlined body, its local when it has one, and how the body uses it.
struct Shared<'db> {
    /// The place passed to the body: the variable's local, or the element a borrowing loop
    /// variable or capture names.
    place: Place,
    /// The type of the value at `place`.
    ty: Type<'db>,
    /// The variable's name, which the body's parameter takes.
    name: String,
    /// The variable's own local; `None` for a name that borrows an element in place.
    local: Option<Local>,
    /// How the body uses it.
    usage: Use,
}

/// How the body of a `prange` loop uses one shared variable.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Use {
    /// Only reads it.
    Read,
    /// Writes into it, at the loop variable's elements.
    Write,
    /// Reduces into it with this operator.
    Reduce(ReductionOperator),
}

/// The most steps of a loop inside a `prange` loop's body that count as no loop of its own.
const SHORT_LOOP: i128 = 16;

/// One value passed to an outlined body: its name, type and mode there, and the variable it
/// stands for, by binding, when it is one.
pub(crate) type Passed<'db> = (String, Type<'db>, Mode, Option<NodeId>);

impl<'db> Builder<'db> {
    /// Whether `iterator` is a call to `prange`.
    pub(crate) fn is_prange(&self, iterator: NodeId) -> bool {
        self.tree.kind(iterator) == SyntaxKind::Call
            && self
                .tree
                .child(iterator, Role::Function)
                .is_some_and(|function| {
                    matches!(
                        self.definition(function),
                        Some(Definition::Builtin("prange"))
                    )
                })
    }

    /// The `range(...)` call inside `simd(range(...))` at `iterator`, or `None` when
    /// `iterator` is not a `simd` call. The checker accepts `simd` only around one `range`.
    pub(crate) fn simd_range(&self, iterator: NodeId) -> Option<NodeId> {
        let function = self.tree.child(iterator, Role::Function)?;
        if self.tree.kind(iterator) != SyntaxKind::Call
            || !matches!(self.definition(function), Some(Definition::Builtin("simd")))
        {
            return None;
        }
        self.tree
            .children_with(self.tree.child(iterator, Role::Arguments)?, Role::Item)
            .next()
    }

    /// The shared float variables the `simd` loop `statement` sums or multiplies into, with
    /// the operator. Vectorizing such a loop as it stands would let LLVM regroup the additions
    /// in a way that depends on the machine, and a float sum must give the same bits
    /// everywhere (chief designer, 2026-11-08), so these loops add into fixed lanes instead (the
    /// `lanes` module). `min` and `max` give the same result in any order, and complex sums
    /// stay as written, unvectorized, until they get lanes of their own (roadmap idea I.37).
    pub(crate) fn float_reductions(
        &mut self,
        statement: NodeId,
    ) -> Vec<(Local, ReductionOperator)> {
        let Some(shared) = self.shared(statement, &[]) else {
            return Vec::new();
        };
        shared
            .values()
            .filter_map(|held| match (held.local, held.usage) {
                (
                    Some(local),
                    Use::Reduce(operator @ (ReductionOperator::Add | ReductionOperator::Multiply)),
                ) => Some((local, operator)),
                _ => None,
            })
            .filter(|&(local, _)| {
                matches!(
                    self.local_type(local).kind(self.db),
                    TypeKind::Primitive(Primitive::Float(_) | Primitive::Complex(_))
                )
            })
            .collect()
    }

    /// The `prange` loop `statement` over `first..bound` by `step`, whose variable is
    /// `variable`: computes the iteration count, outlines the body, and runs it.
    pub(crate) fn parallel_for(
        &mut self,
        statement: NodeId,
        variable: Local,
        first: Option<NodeId>,
        bound: NodeId,
        step: i128,
    ) {
        let Some(iterator) = self.tree.child(statement, Role::Iterator) else {
            return;
        };
        let ty = self.local_type(variable);
        let i64 = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        if ty != i64 {
            return self.unsupported(iterator, "`prange` over integers other than `i64`");
        }
        let Some(accumulated) = self.accumulated_arrays(iterator) else {
            return;
        };
        let Some(shared) = self.shared(statement, &accumulated) else {
            return;
        };
        let start = self.temporary(ty, iterator);
        match first {
            Some(first) => self.write(Place::from(start), ty, first),
            None => self.assign(
                Place::from(start),
                Rvalue::Use(Operand::Constant(Constant::integer(ty, 0))),
                iterator,
            ),
        }
        let count = self.count(start, bound, step, iterator);

        let mut passed: Vec<Passed<'db>> = vec![("iteration".into(), i64, Mode::Owned, None)];
        let mut arguments = Vec::new();
        let offset = first.is_some() || step != 1;
        if offset {
            passed.push(("start".into(), ty, Mode::Borrow, None));
            arguments.push(Argument::Borrow(Place::from(start)));
        }
        let mut reductions = Vec::new();
        let mut reduced = Vec::new();
        for (&binding, held) in &shared {
            if accumulated
                .iter()
                .any(|listed| listed.binding == binding && listed.fields.is_empty())
            {
                continue;
            }
            let (name, local_ty) = (held.name.clone(), held.ty);
            match held.usage {
                Use::Read => {
                    passed.push((name, local_ty, Mode::Borrow, Some(binding)));
                    arguments.push(Argument::Borrow(held.place.clone()));
                }
                Use::Write => {
                    passed.push((name, local_ty, Mode::InOut, Some(binding)));
                    arguments.push(Argument::InOut(held.place.clone()));
                }
                Use::Reduce(_) if held.local.is_none() => {
                    return self.unsupported(statement, "a reduction into a borrowed element");
                }
                Use::Reduce(operator) => {
                    reduced.push((name, local_ty, Mode::InOut, Some(binding)));
                    reductions.push(Reduction {
                        place: held.place.clone(),
                        operator,
                    });
                }
            }
        }
        passed.extend(reduced);
        let (accumulations, targets) = pass_accumulated(accumulated, &mut passed);

        // The checker recorded an error for a loop that runs on a GPU, and only for one. A device
        // runs one iteration at a time; a thread runs a chunk of them, unless the body has a long
        // loop in a long loop of its own.
        let errors = self.typed.errors(statement).to_vec();
        let chunked = errors.is_empty() && self.loops_deep(statement) < 3;
        if chunked {
            passed.push(("last".into(), i64, Mode::Owned, None));
        }
        let last = chunked.then(|| Local::new(passed.len()));

        let mut nested = self.nested(statement, &passed, &self.rebound(statement));
        nested.accumulated = targets;
        nested.body.chunk_end = last;
        nested.iterations(statement, offset.then_some(step), last);
        let Some(body) = self.parallel_body(nested, statement, &mut arguments) else {
            return;
        };
        let position = u32::try_from(self.body.outlined.len()).unwrap_or(u32::MAX);
        self.body.outlined.push(body);
        let device = self.error_edge(&errors, statement);
        self.then(statement, |target| TerminatorKind::ParallelFor {
            body: position,
            count: Operand::Copy(Place::from(count)),
            arguments,
            reductions,
            accumulations,
            target,
            device: device.clone(),
        });
        if let Some(edge) = device {
            let finished = self.new_block();
            self.terminate(TerminatorKind::Goto(finished), statement);
            self.dispatch(&edge, &errors, statement);
            self.start(finished);
        }
    }

    /// The finished body of `nested`, which holds the loop `statement`, once its changes are
    /// checked (the `shared_writes` module); its parameters after the first take the loop's
    /// `arguments`, and each of them that the body changes takes its own `InOut`. `None` after an
    /// error in the body.
    fn parallel_body(
        &mut self,
        nested: Self,
        statement: NodeId,
        arguments: &mut [Argument<'db>],
    ) -> Option<mir::Body<'db>> {
        let target = self.tree.child(statement, Role::Target);
        let variable = target.and_then(|target| nested.target_variable(target));
        match nested.finish() {
            Ok(mut body) => {
                lend_what_changes(&mut body, arguments);
                self.refuse_shared_writes(&body, variable, arguments.len() + 1);
                Some(body)
            }
            Err(diagnostics) => {
                self.report(diagnostics);
                None
            }
        }
    }

    /// How deep the loops of `node` go: 1 for a loop with none inside, 2 for one with a loop
    /// inside. A short loop is not counted ([`Builder::is_short_loop`]).
    ///
    /// From 3 on, the body of a `prange` loop runs one iteration at a time. Its own loop in a loop
    /// covers thousands of elements, so a chunk's loop around them saves nothing, and with it LLVM
    /// kept the addresses of all the arrays' rows for the whole chunk and ran out of registers: a
    /// stencil over a cube took a tenth longer (roadmap 2.39).
    fn loops_deep(&self, node: NodeId) -> usize {
        let deepest = self.tree.children(node).map(|child| self.loops_deep(child));
        let looped = matches!(self.tree.kind(node), SyntaxKind::For | SyntaxKind::While)
            && !self.is_short_loop(node);
        usize::from(looped) + deepest.max().unwrap_or(0)
    }

    /// Whether `node` is a `for` loop over a `range` that ends at a constant of at most
    /// [`SHORT_LOOP`], such as the three coordinates of a particle or the pairs of them. Its few
    /// steps are written out one after another, so a body made of such loops does little work for
    /// each iteration, and a chunk's loop around it saves a fifth of the time.
    fn is_short_loop(&self, node: NodeId) -> bool {
        let Some(iterator) = self.tree.child(node, Role::Iterator) else {
            return false;
        };
        let Some(arguments) = self.tree.child(iterator, Role::Arguments) else {
            return false;
        };
        let given: Vec<NodeId> = self
            .tree
            .children_with(arguments, Role::Item)
            .filter(|_| self.is_range(iterator))
            .collect();
        let stop = match given.as_slice() {
            [stop] | [_, stop] => *stop,
            _ => return false,
        };
        self.constant_integer(stop)
            .is_some_and(|stop| stop <= SHORT_LOOP)
    }

    /// The number of iterations of a loop from `start` to `bound` by the constant `step`, in a
    /// new `i64` temporary, 0 when the loop runs no iteration: what
    /// [`range_length`](Self::range_length) gives `reversed(range(...))`. Computed from the
    /// distance itself, it wrapped near the ends of `i64`: an empty loop ran out of bounds or
    /// for ever, and a wide one not at all (roadmap 1.9.908).
    pub(crate) fn count(&mut self, start: Local, bound: NodeId, step: i128, node: NodeId) -> Local {
        let ty = self.local_type(start);
        let limit = self.temporary(ty, bound);
        self.write(Place::from(limit), ty, bound);
        self.range_length((start, limit), Stride::Constant(step), ty, node)
    }

    /// In an outlined body: runs the iterations from the first parameter up to `last`, in order,
    /// or the one iteration the first parameter names when `last` is `None`, and returns.
    fn iterations(&mut self, statement: NodeId, step: Option<i128>, last: Option<Local>) {
        let Some(variable) = self
            .tree
            .child(statement, Role::Target)
            .and_then(|target| self.target_variable(target))
        else {
            return self.unsupported(statement, "this `prange` loop variable");
        };
        let first = Local::new(1);
        match last {
            None => self.iteration(statement, variable, first, step),
            Some(last) => self.counted_loop_from(
                statement,
                (statement, Operand::Copy(Place::from(first)), last),
                &mut |builder, counter| builder.iteration(statement, variable, counter, step),
                &mut |builder, next, _| builder.terminate(TerminatorKind::Goto(next), statement),
            ),
        }
        self.return_none(statement);
        self.terminate(TerminatorKind::Return, statement);
    }

    /// Runs iteration number `iteration`: sets the loop variable `variable` to `start +
    /// iteration * step` when `step` is given and to the iteration number itself otherwise, runs
    /// the loop body, and drops what the iteration made, so the next starts with none of it.
    fn iteration(
        &mut self,
        statement: NodeId,
        variable: Local,
        iteration: Local,
        step: Option<i128>,
    ) {
        let ty = self.local_type(variable);
        let iteration = Operand::Copy(Place::from(iteration));
        let value = match step {
            None => Rvalue::Use(iteration),
            Some(step) => {
                let scaled = self.temporary(ty, statement);
                self.assign(
                    Place::from(scaled),
                    Rvalue::Binary(
                        BinaryOperator::Multiply,
                        iteration,
                        Operand::Constant(Constant::integer(ty, step)),
                    ),
                    statement,
                );
                Rvalue::Binary(
                    BinaryOperator::Add,
                    Operand::Copy(Place::from(Local::new(2))),
                    Operand::Copy(Place::from(scaled)),
                )
            }
        };
        self.assign(Place::from(variable), value, statement);
        let finish = self.new_block();
        self.loops.push(crate::builder::Loop {
            next: finish,
            end: finish,
            depth: self.depth(),
        });
        self.block(statement, Role::Body);
        self.loops.pop();
        self.jump(&mut Some(finish), statement);
        self.start(finish);
        self.drop_all(statement);
    }

    /// The shared variables the body of the `prange` loop `statement` uses, by binding, with
    /// their locals and how the body uses them. `None` after reporting a use lowering does not
    /// handle.
    fn shared(
        &mut self,
        statement: NodeId,
        accumulated: &[Listed<'db>],
    ) -> Option<BTreeMap<NodeId, Shared<'db>>> {
        let loop_start = self.tree.span(statement).start();
        let rebound = self.rebound(statement);
        let mut shared = BTreeMap::new();
        let mut nodes = Vec::new();
        for body in self.tree.children_with(statement, Role::Body) {
            self.descendants(body, &mut nodes);
        }
        for &node in &nodes {
            if self.tree.kind(node) != SyntaxKind::Name {
                continue;
            }
            let Some(&Definition::Local(binding)) = self.definition(node) else {
                continue;
            };
            if self.tree.span(binding).start() >= loop_start || rebound.contains(&binding) {
                continue;
            }
            // A loop variable or `case` capture that borrows names its element in place, with
            // no local of its own: the body borrows that place (roadmap 1.9.1055, Neon's
            // issue #1455), not the stale or unwritten local of the same binding.
            if let Some((place, ty)) = self.aliases.get(&binding) {
                let name = self.tree.text(node, self.text).to_owned();
                let (place, ty) = (place.clone(), *ty);
                shared.entry(binding).or_insert(Shared {
                    place,
                    ty,
                    name,
                    local: None,
                    usage: Use::Read,
                });
            } else if let Some(local) = self.variable(node) {
                shared.entry(binding).or_insert(Shared {
                    place: Place::from(local),
                    ty: self.local_type(local),
                    name: self.local_name(local),
                    local: Some(local),
                    usage: Use::Read,
                });
            }
        }
        for &node in &nodes {
            if self.adds_into(node, accumulated) {
                continue;
            }
            for (binding, usage) in self.writes(node, loop_start, &rebound)? {
                if let Some(Shared { usage: current, .. }) = shared.get_mut(&binding) {
                    *current = match (*current, usage) {
                        (Use::Read, usage) => usage,
                        (existing, Use::Read) => existing,
                        (Use::Reduce(left), Use::Reduce(right)) if left == right => {
                            Use::Reduce(left)
                        }
                        (Use::Write, Use::Write) => Use::Write,
                        _ => {
                            self.unsupported(node, "mixed writes to a shared variable");
                            return None;
                        }
                    };
                }
            }
        }
        Some(shared)
    }

    /// Every node below `node`, in source order, onto `nodes`.
    pub(crate) fn descendants(&self, node: NodeId, nodes: &mut Vec<NodeId>) {
        nodes.push(node);
        for child in self.tree.children(node) {
            self.descendants(child, nodes);
        }
    }
}
