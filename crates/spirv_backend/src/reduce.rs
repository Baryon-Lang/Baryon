//! Reductions: joining the contributions of a loop's iterations in the fixed tree.
//!
//! A group's threads hold one contribution each in memory they share. In each of eight rounds
//! the thread whose position is a multiple of twice the round's stride joins its value with the
//! one a stride after it, if there is one, so the first thread ends with the whole block's.

use crate::Unsupported;
use crate::arithmetic::comparison;
use crate::failure::Failure;
use crate::function::Function;
use crate::kernel::BLOCK;
use crate::module::Id;
use crate::opcode::{Opcode, Storage, operand};
use crate::ty::Number;
use mir::{BinaryOperator, Check, LocalDeclaration, ReductionOperator};
use types::Type;

/// One number the kernel being written reduces: a reduction, or one of the two parts of a complex
/// one, whose sum is the sums of its parts.
#[derive(Clone, Copy)]
pub(crate) struct Reduced {
    /// How contributions combine.
    pub(crate) operator: ReductionOperator,
    /// The kind of number reduced.
    pub(crate) number: Number,
    /// The variable the group shares: one number per thread.
    pub(crate) shared: Id,
}

/// A thread's own copy of one reduction, which the loop's body adds to.
pub(crate) struct OwnCopy<'r, 'db> {
    /// The variable that holds it.
    pub(crate) variable: Id,
    /// Its type.
    ty: Type<'db>,
    /// The numbers it is made of: one, or a complex number's two parts.
    numbers: &'r [Reduced],
}

impl<'db> Function<'_, '_, 'db> {
    /// A new variable for each of `declarations`, what the body reduces into, that holds the
    /// number its operator starts at. `reductions` holds the numbers of all of them, in order.
    pub(crate) fn own_copies<'r>(
        &mut self,
        declarations: &[LocalDeclaration<'db>],
        reductions: &'r [Reduced],
    ) -> Result<Vec<OwnCopy<'r, 'db>>, Unsupported> {
        let mut left = reductions;
        let mut copies = Vec::with_capacity(declarations.len());
        for declaration in declarations {
            let ty = declaration.ty;
            let complex = self.kernel.complex_bits(ty).is_some();
            let (numbers, others) = left.split_at(if complex { 2 } else { 1 });
            left = others;
            let identity = self.identity(numbers[0].operator, numbers[0].number)?;
            let start = if complex {
                self.complex_value(ty, [identity; 2])?
            } else {
                identity
            };
            let held = self.kernel.held(ty)?;
            copies.push(OwnCopy {
                variable: self.filled(held, start),
                ty,
                numbers,
            });
        }
        Ok(copies)
    }

    /// Leaves the numbers of `copies` in the group's memory at the thread's position, `local`.
    pub(crate) fn share_copies(
        &mut self,
        copies: Vec<OwnCopy<'_, 'db>>,
        local: Id,
    ) -> Result<(), Unsupported> {
        for copy in copies {
            let held = self.kernel.held(copy.ty)?;
            let value = self.emit(Opcode::Load, held, &[copy.variable]);
            let values = match self.kernel.complex_bits(copy.ty) {
                Some(bits) => self.complex_parts(bits, value).to_vec(),
                None => vec![value],
            };
            for (&reduced, value) in copy.numbers.iter().zip(values) {
                let shared = self.shared(reduced, local);
                self.code.act(Opcode::Store, &[shared.word(), value.word()]);
            }
        }
        Ok(())
    }

    /// The pointer to the group's number at `position`, a 32-bit integer.
    pub(crate) fn shared(&mut self, reduced: Reduced, position: Id) -> Id {
        let held = self.kernel.scalar(reduced.number);
        let pointer = self.kernel.module.pointer(Storage::Workgroup, held);
        self.emit(Opcode::AccessChain, pointer, &[reduced.shared, position])
    }

    /// Joins the first `items` numbers of the group in the fixed tree, for each of `all`;
    /// `local` is the thread's own position. The result is the number at position 0.
    pub(crate) fn join_group(
        &mut self,
        all: &[Reduced],
        local: Id,
        items: Id,
    ) -> Result<(), Unsupported> {
        let half = self.kernel.module.integer(32);
        let condition = self.kernel.module.bool();
        let zero = self.kernel.module.constant(32, 0);
        let mut stride = 1;
        while stride < BLOCK {
            self.barrier();
            let mask = self.kernel.module.constant(32, u64::from(2 * stride - 1));
            let rest = self.emit(Opcode::BitwiseAnd, half, &[local, mask]);
            let turn = self.emit(Opcode::IEqual, condition, &[rest, zero]);
            let step = self.kernel.module.constant(32, u64::from(stride));
            let partner = self.emit(Opcode::IAdd, half, &[local, step]);
            let there = self.emit(Opcode::ULessThan, condition, &[partner, items]);
            let joins = self.emit(Opcode::LogicalAnd, condition, &[turn, there]);
            self.when(joins, |function| {
                for &reduced in all {
                    let held = function.kernel.scalar(reduced.number);
                    let mine = function.shared(reduced, local);
                    let other = function.shared(reduced, partner);
                    let a = function.emit(Opcode::Load, held, &[mine]);
                    let b = function.emit(Opcode::Load, held, &[other]);
                    let joined = function.join(reduced, a, b)?;
                    function
                        .code
                        .act(Opcode::Store, &[mine.word(), joined.word()]);
                }
                Ok(())
            })?;
            stride *= 2;
        }
        Ok(())
    }

    /// Waits until every thread of the group is here and sees what the others stored.
    fn barrier(&mut self) {
        let scope = self.kernel.module.constant(32, operand::WORKGROUP_SCOPE);
        let order = self
            .kernel
            .module
            .constant(32, operand::WORKGROUP_ACQUIRE_RELEASE);
        self.code.act(
            Opcode::ControlBarrier,
            &[scope.word(), scope.word(), order.word()],
        );
    }

    /// Writes `then` where `condition` holds; both paths go on after it.
    pub(crate) fn when(
        &mut self,
        condition: Id,
        then: impl FnOnce(&mut Self) -> Result<(), Unsupported>,
    ) -> Result<(), Unsupported> {
        let [inside, next] = [self.kernel.module.id(), self.kernel.module.id()];
        self.code.select_branch(condition, inside, next, next);
        self.code.open(inside);
        then(self)?;
        self.code.branch(next);
        self.code.open(next);
        Ok(())
    }

    /// `a` and `b` joined, `a` being the earlier. An integer overflow is reported, but the
    /// thread goes on, since its group waits for it.
    fn join(&mut self, reduced: Reduced, a: Id, b: Id) -> Result<Id, Unsupported> {
        let held = self.kernel.scalar(reduced.number);
        let compare = match (reduced.operator, reduced.number) {
            (ReductionOperator::Add, Number::Float(_)) => {
                return Ok(self.exact(Opcode::FAdd, held, &[a, b]));
            }
            (ReductionOperator::Multiply, Number::Float(_)) => {
                return Ok(self.exact(Opcode::FMul, held, &[a, b]));
            }
            (ReductionOperator::Add, _) => {
                return self.join_checked(BinaryOperator::Add, reduced.number, a, b);
            }
            (ReductionOperator::Multiply, _) => {
                return self.join_checked(BinaryOperator::Multiply, reduced.number, a, b);
            }
            (ReductionOperator::Min, _) => BinaryOperator::Less,
            (ReductionOperator::Max, _) => BinaryOperator::Greater,
        };
        let opcode = comparison(compare, reduced.number)
            .ok_or_else(|| Unsupported::new("a reduction of these values"))?;
        let condition = self.kernel.module.bool();
        let taken = self.emit(opcode, condition, &[b, a]);
        Ok(self.emit(Opcode::Select, held, &[taken, b, a]))
    }

    /// The integers `a` and `b` joined by `operator`, checked unless the build wraps.
    fn join_checked(
        &mut self,
        operator: BinaryOperator,
        number: Number,
        a: Id,
        b: Id,
    ) -> Result<Id, Unsupported> {
        let Number::Integer { bits, signed } = number else {
            return Err(Unsupported::new("a reduction of a `bool`"));
        };
        let (value, overflowed) = self.overflowing(operator, bits, signed, a, b)?;
        if !self.kernel.program.wraps {
            let condition = self.kernel.module.bool();
            let fits = self.emit(Opcode::LogicalNot, condition, &[overflowed]);
            self.note(fits, Failure::Check(Check::NoOverflow(operator)));
        }
        Ok(value)
    }

    /// The number a contribution to `operator` starts at, which changes nothing it joins. A
    /// float sum starts at `-0.0`, since `0.0 + -0.0` is `0.0`.
    pub(crate) fn identity(
        &mut self,
        operator: ReductionOperator,
        number: Number,
    ) -> Result<Id, Unsupported> {
        let module = &mut self.kernel.module;
        Ok(match (operator, number) {
            (_, Number::Bool) => return Err(Unsupported::new("a reduction of a `bool`")),
            (ReductionOperator::Add, Number::Float(bits)) => module.float_constant(bits, -0.0),
            (ReductionOperator::Multiply, Number::Float(bits)) => module.float_constant(bits, 1.0),
            (ReductionOperator::Min, Number::Float(bits)) => {
                module.float_constant(bits, f64::INFINITY)
            }
            (ReductionOperator::Max, Number::Float(bits)) => {
                module.float_constant(bits, f64::NEG_INFINITY)
            }
            (ReductionOperator::Multiply, Number::Integer { bits, .. }) => module.constant(bits, 1),
            (ReductionOperator::Min, Number::Integer { bits, signed: true }) => {
                module.constant(bits, u64::MAX >> (65 - bits))
            }
            (ReductionOperator::Max, Number::Integer { bits, signed: true }) => {
                module.constant(bits, 1 << (bits - 1))
            }
            (ReductionOperator::Min, Number::Integer { bits, .. }) => {
                module.constant(bits, u64::MAX)
            }
            (ReductionOperator::Add | ReductionOperator::Max, Number::Integer { bits, .. }) => {
                module.constant(bits, 0)
            }
        })
    }
}
