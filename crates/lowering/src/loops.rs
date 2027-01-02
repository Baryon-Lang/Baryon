//! Loops: `while`, and `for` over `range`; the `collections` module lowers `for` over arrays,
//! lists, tuples and `str`s with the same machinery.
//!
//! Every `for` loop keeps a hidden counter, so the body may assign the loop variable without
//! changing which pass comes next, as in Python. A loop over `prange` is a parallel loop, which
//! the `parallel` module lowers.
//!
//! What runs on each pass is a [`Pass`]: a `for` statement's body, or the rest of a list
//! comprehension, which the `comprehensions` module lowers with the same loops.

use crate::builder::{Builder, Loop};
use mir::{
    BinaryOperator, BlockId, Check, Constant, ConstantValue, Local, Operand, Place, Projection,
    Rvalue, TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

/// What one pass of a loop runs, from the current block: the body of a `for` statement, or the
/// rest of a comprehension. It gets the block that starts the next pass and the block after the
/// loop, and must end by going to one of them or to a block that cannot return.
pub(crate) type Pass<'pass, 'db> = &'pass mut dyn FnMut(&mut Builder<'db>, BlockId, BlockId);

/// The step of a `range` loop.
enum Step {
    /// A constant step, whose sign says at compile time which way the loop test goes.
    Constant(i128),
    /// A step computed at run time, by this node.
    Runtime(NodeId),
}

impl<'db> Builder<'db> {
    /// `while condition: body else: otherwise`. `continue` tests the condition again; a false
    /// condition goes on to `otherwise`, and `break` goes past it.
    pub(crate) fn while_statement(&mut self, statement: NodeId) {
        let Some(condition) = self.tree.child(statement, Role::Condition) else {
            return;
        };
        let header = self.new_block();
        self.terminate(TerminatorKind::Goto(header), statement);
        self.start(header);
        let condition = self.condition(condition);
        let (body, end) = (self.new_block(), self.new_block());
        self.terminate(
            TerminatorKind::Branch {
                condition,
                then: body,
                otherwise: end,
            },
            statement,
        );
        self.start(body);
        if self.tree.child(statement, Role::Else).is_none() {
            self.repeat(statement, header, end);
            return self.start(end);
        }
        let after = self.new_block();
        self.repeat(statement, header, after);
        self.start(end);
        self.block(statement, Role::Else);
        self.jump(&mut Some(after), statement);
        self.start(after);
    }

    /// `for target in iterator: body`: over `range`, `prange` or `simd(range(…))` when the
    /// iterator is such a call, over a class with `__next__` or `__iter__` (the
    /// `user_iterators` module), and over the elements of a collection otherwise.
    ///
    /// Every kind of loop has one block after it, where it may free what it went over, so a loop
    /// with an `else` keeps a flag that `break` clears, tested once after that block. LLVM
    /// follows the constant through and jumps straight past the `else`, so a pass costs nothing
    /// more (roadmap 1.7.64).
    pub(crate) fn for_statement(&mut self, statement: NodeId) {
        let (Some(target), Some(iterator)) = (
            self.tree.child(statement, Role::Target),
            self.tree.child(statement, Role::Iterator),
        ) else {
            return;
        };
        let boolean = |ty, value| {
            Operand::Constant(Constant {
                ty,
                value: ConstantValue::Bool(value),
            })
        };
        let has_else = self.tree.child(statement, Role::Else).is_some();
        let ran_out = has_else.then(|| {
            let ty = self.boolean_type();
            self.held(ty, boolean(ty, true), statement)
        });
        let pass: Pass<'_, 'db> = &mut |builder, next, end| {
            let Some(ran_out) = ran_out else {
                return builder.repeat(statement, next, end);
            };
            let broken = builder.new_block();
            builder.repeat(statement, next, broken);
            builder.start(broken);
            let cleared = Rvalue::Use(boolean(builder.boolean_type(), false));
            builder.assign(Place::from(ran_out), cleared, statement);
            builder.terminate(TerminatorKind::Goto(end), statement);
        };
        self.loop_over(statement, target, iterator, pass);
        if let Some(ran_out) = ran_out {
            let (otherwise, after) = (self.new_block(), self.new_block());
            let test = Operand::Copy(Place::from(ran_out));
            self.branch(test, (otherwise, after), statement);
            self.start(otherwise);
            self.block(statement, Role::Else);
            self.jump(&mut Some(after), statement);
            self.start(after);
        }
    }

    /// Whether `iterator` is a call of the built-in `range` or `prange`.
    pub(crate) fn is_range(&self, iterator: NodeId) -> bool {
        self.typed.call(iterator).is_some_and(|call| {
            matches!(&call.callee, types::Callee::Builtin(name)
                if name == "range" || name == "prange")
        })
    }

    /// `for name in range(start, stop, step): body`. The counter runs from `start` while it is
    /// below `stop`, or above it for a negative step, and the variable takes its value at the top
    /// of each pass. `start`, `stop` and `step` are computed once, in that order, before the
    /// loop.
    ///
    /// A constant step decides the direction of the test when lowering. A step computed at run
    /// time is checked to be non-zero, a panic where Python raises `ValueError`, and its sign
    /// picks the test on each pass, a branch LLVM moves out of the loop. A step other than one
    /// ends the loop where adding it would pass the counter type's limit (`step_or_end`).
    ///
    /// `statement` is the `for` statement, or a comprehension's `for` clause, which never reaches
    /// the `prange` and `simd` paths: those need a statement whose body they can outline or
    /// vectorize.
    pub(crate) fn range_loop(
        &mut self,
        statement: NodeId,
        target: NodeId,
        iterator: NodeId,
        pass: Pass<'_, 'db>,
    ) {
        // `for point.x in range(3)` stores each number through a variable of its own.
        let (variable, stored) = match self.target_variable(target) {
            Some(variable) => (variable, false),
            None if matches!(
                self.tree.kind(target),
                SyntaxKind::Attribute | SyntaxKind::Subscript
            ) && !self.is_prange(iterator) =>
            {
                (self.temporary(self.int_type(), target), true)
            }
            None => return self.unsupported(target, "`for` loops over `range` that unpack"),
        };
        let (iterator, vectorized) = match self.simd_range(iterator) {
            Some(range) => (range, true),
            None => (iterator, false),
        };
        let Some((first, bound, step)) = self.range(iterator) else {
            return;
        };
        let (ty, wanted) = self.counter_type(variable);
        if self.is_prange(iterator) {
            if ty != wanted {
                return self.unsupported(target, "a `prange` variable of a wider type");
            }
            let Step::Constant(step) = step else {
                return self.unsupported(iterator, "a `prange` step that is not a constant");
            };
            return self.parallel_for(statement, variable, first, bound, step);
        }
        let mut vectorized = vectorized;
        if vectorized {
            let reductions = self.float_reductions(statement);
            let complex = reductions
                .iter()
                .any(|&(local, _)| !self.is_float(self.local_type(local)));
            if !reductions.is_empty() {
                match step {
                    Step::Constant(step)
                        if !complex && self.local_type(variable) == self.int_type() =>
                    {
                        let range = (first, bound, step);
                        return self.laned_for(statement, variable, range, &reductions);
                    }
                    // A complex sum, a counter other than `i64` or a step known only at run
                    // time keeps the plain loop's order, unvectorized.
                    _ => vectorized = false,
                }
            }
        }
        let counter = self.temporary(ty, iterator);
        match first {
            Some(first) => self.write(Place::from(counter), ty, first),
            None => self.assign(
                Place::from(counter),
                Rvalue::Use(Operand::Constant(Constant::integer(ty, 0))),
                iterator,
            ),
        }
        let limit = self.temporary(ty, bound);
        self.write(Place::from(limit), ty, bound);
        let step = match step {
            Step::Constant(step) => Err(step),
            Step::Runtime(node) => Ok(self.runtime_step(ty, node)),
        };

        let header = self.new_block();
        self.terminate(TerminatorKind::Goto(header), statement);
        self.start(header);
        if vectorized {
            self.body.vectorized.push(header);
        }
        let (body, next, end) = (self.new_block(), self.new_block(), self.new_block());
        let test = |operator| (operator, counter, limit, body, end);
        match step {
            Err(constant) if constant > 0 => self.loop_test(test(BinaryOperator::Less), iterator),
            Err(_) => self.loop_test(test(BinaryOperator::Greater), iterator),
            Ok((_, positive)) => {
                let (up, down) = (self.new_block(), self.new_block());
                self.terminate(
                    TerminatorKind::Branch {
                        condition: Operand::Copy(Place::from(positive)),
                        then: up,
                        otherwise: down,
                    },
                    iterator,
                );
                self.start(up);
                self.loop_test(test(BinaryOperator::Less), iterator);
                self.start(down);
                self.loop_test(test(BinaryOperator::Greater), iterator);
            }
        }
        self.start(body);
        let value = self.coerce(Operand::Copy(Place::from(counter)), ty, wanted);
        self.assign(Place::from(variable), value, target);
        if stored {
            self.assign_part(target, Place::from(variable), wanted);
        }
        pass(self, next, end);
        self.start(next);
        self.advance(counter, (ty, step), (header, end), (iterator, statement));
        self.start(end);
    }

    /// Adds the step, a constant or the run-time local of [`Self::runtime_step`], to the
    /// counter `counter` of type `ty`, then goes back to `header`, or to `end` when the sum
    /// passes the type's limit: the counter was then the last value below `stop`, as in
    /// `range(0, 2**63 - 1, 10**18)`, where the wrapped sum went on forever (roadmap 1.9.909,
    /// Neon's issue #1254). A step of one cannot pass the limit, since the counter is below
    /// `stop`, so it keeps a plain add, and the loops that matter most for speed keep one
    /// exit. `node` is the iterator and `statement` the loop.
    fn advance(
        &mut self,
        counter: Local,
        (ty, step): (Type<'db>, Result<(Local, Local), i128>),
        (header, end): (BlockId, BlockId),
        (node, statement): (NodeId, NodeId),
    ) {
        let step = match step {
            Err(constant @ (1 | -1)) => {
                let one = Operand::Constant(Constant::integer(ty, constant));
                let added = Rvalue::Binary(
                    BinaryOperator::Add,
                    Operand::Copy(Place::from(counter)),
                    one,
                );
                self.assign(Place::from(counter), added, node);
                return self.terminate(TerminatorKind::Goto(header), statement);
            }
            Err(constant) => Operand::Constant(Constant::integer(ty, constant)),
            Ok((local, _)) => Operand::Copy(Place::from(local)),
        };
        let boolean = self.boolean_type();
        let pair = self.temporary(Type::new(self.db, TypeKind::Tuple(vec![ty, boolean])), node);
        let sum = Rvalue::CheckedBinary(
            BinaryOperator::Add,
            Operand::Copy(Place::from(counter)),
            step,
        );
        self.assign(Place::from(pair), sum, node);
        let at = |field| Operand::Copy(Place::from(pair).project(Projection::Field(field)));
        self.assign(Place::from(counter), Rvalue::Use(at(0)), node);
        self.terminate(
            TerminatorKind::Branch {
                condition: at(1),
                then: end,
                otherwise: header,
            },
            node,
        );
    }

    /// Computes the run-time step at `node` into a new local of the counter type `ty`, panics
    /// when it is zero, and returns it with a new `bool` local that holds whether it is above
    /// zero.
    pub(crate) fn runtime_step(&mut self, ty: Type<'db>, node: NodeId) -> (Local, Local) {
        let step = self.temporary(ty, node);
        self.write(Place::from(step), ty, node);
        let zero = || Operand::Constant(Constant::integer(ty, 0));
        let boolean = self.boolean_type();
        let nonzero = self.temporary(boolean, node);
        self.assign(
            Place::from(nonzero),
            Rvalue::Binary(
                BinaryOperator::NotEqual,
                Operand::Copy(Place::from(step)),
                zero(),
            ),
            node,
        );
        self.then(node, |target| TerminatorKind::Assert {
            condition: Operand::Copy(Place::from(nonzero)),
            check: Check::NonZeroStep { slice: false },
            target,
        });
        let positive = self.temporary(boolean, node);
        self.assign(
            Place::from(positive),
            Rvalue::Binary(
                BinaryOperator::Greater,
                Operand::Copy(Place::from(step)),
                zero(),
            ),
            node,
        );
        (step, positive)
    }

    /// Ends the current block with the test of a loop: `counter operator limit` goes on to
    /// `body`, and anything else to `end`.
    pub(crate) fn loop_test(
        &mut self,
        (operator, counter, limit, body, end): (BinaryOperator, Local, Local, BlockId, BlockId),
        node: NodeId,
    ) {
        let condition = self.temporary(self.boolean_type(), node);
        self.assign(
            Place::from(condition),
            Rvalue::Binary(
                operator,
                Operand::Copy(Place::from(counter)),
                Operand::Copy(Place::from(limit)),
            ),
            node,
        );
        self.terminate(
            TerminatorKind::Branch {
                condition: Operand::Copy(Place::from(condition)),
                then: body,
                otherwise: end,
            },
            node,
        );
    }

    /// The integer type a `range` loop counts in, and the type of its loop variable
    /// `variable`: that type, or the integer type inside a wider one, as `n: i64 | None` then
    /// `for n in range(3):`, where each pass converts the count to the variable's type
    /// (roadmap 1.9.390). Before, the counter took the wider type and the build failed.
    fn counter_type(&self, variable: Local) -> (Type<'db>, Type<'db>) {
        let wanted = self.local_type(variable);
        if self.is_integer(wanted) {
            return (wanted, wanted);
        }
        let members = self.union_members(wanted).unwrap_or_default();
        let counter = self
            .optional_value(wanted)
            .into_iter()
            .chain(members.iter().copied())
            .find(|&member| self.is_integer(member))
            .unwrap_or(wanted);
        (counter, wanted)
    }

    /// The start, stop and step of `range(start, stop, step)` or `prange(…)` at `iterator`:
    /// the start and stop nodes, the start `None` when left out, and the step, `1` when left
    /// out. `None` after an error when `iterator` is not such a call.
    fn range(&mut self, iterator: NodeId) -> Option<(Option<NodeId>, NodeId, Step)> {
        let keywords = self.keyword_values(iterator);
        let arguments = self
            .typed
            .call(iterator)
            .filter(|call| {
                matches!(&call.callee, types::Callee::Builtin(name)
                    if name == "range" || name == "prange")
            })
            .and_then(|call| {
                call.arguments
                    .iter()
                    .map(|argument| argument.map(|key| key.0))
                    .filter(|argument| argument.is_none_or(|node| !keywords.contains(&node)))
                    .collect::<Option<Vec<NodeId>>>()
            });
        let (first, bound, stride) = match arguments.as_deref() {
            Some(&[bound]) => (None, bound, None),
            Some(&[first, bound]) => (Some(first), bound, None),
            Some(&[first, bound, stride]) => (Some(first), bound, Some(stride)),
            _ => {
                self.unsupported(iterator, "`for` loops over anything but `range`");
                return None;
            }
        };
        let Some(stride) = stride else {
            return Some((first, bound, Step::Constant(1)));
        };
        // A constant zero step is checked at run time too, so it panics as Python raises.
        match self.constant_integer(stride) {
            Some(step) if step != 0 => Some((first, bound, Step::Constant(step))),
            _ => Some((first, bound, Step::Runtime(stride))),
        }
    }

    /// The body of the loop `statement`, from the current block: `continue` and the end of the
    /// body go to `next`, `break` to `end`.
    pub(crate) fn repeat(&mut self, statement: NodeId, next: BlockId, end: BlockId) {
        let depth = self.depth();
        self.loops.push(Loop { next, end, depth });
        self.block(statement, Role::Body);
        self.loops.pop();
        self.jump(&mut Some(next), statement);
    }
}
