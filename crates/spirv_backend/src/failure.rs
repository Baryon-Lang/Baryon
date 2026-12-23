//! Failed checks: what the host is told, and how a thread stops.
//!
//! The first thread whose check fails, on the whole device, claims the failure record with an
//! atomic exchange and writes it. Every thread that fails sets a variable of its own and
//! returns, and each function that called it does the same.

use crate::Unsupported;
use crate::code::Code;
use crate::function::{Function, Writer};
use crate::memory;
use crate::module::Id;
use crate::opcode::{Opcode, Storage, operand};
use crate::ty::Number;
use mir::Check;
use source::Span;
use types::Type;

/// Why a check failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure<'db> {
    /// The body's own check. The record holds the values of
    /// [`Check::operands`](mir::Check::operands), in order.
    Check(Check<'db>),
    /// A number converted to this type does not fit in it. The record holds no values.
    Conversion(Type<'db>),
}

/// One check of a kernel that can fail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailedCheck<'db> {
    /// What failed.
    pub failure: Failure<'db>,
    /// The source the check belongs to.
    pub span: Span,
}

/// How many values a failure record holds.
const VALUES: usize = 3;

impl<'db> Function<'_, '_, 'db> {
    /// Stops the thread with `check` unless `condition` holds.
    pub(crate) fn check(&mut self, condition: Id, check: &Check<'db>) -> Result<(), Unsupported> {
        let mut values = Vec::new();
        // An assertion's only operand is its message, a constant here, which the host prints.
        let operands = match check {
            Check::Assertion { .. } => Vec::new(),
            _ => check.operands(),
        };
        for value in operands {
            let (value, ty) = self.operand(value)?;
            values.push(match self.kernel.number(ty)? {
                Number::Integer { bits: 64, .. } => value,
                Number::Integer { signed, .. } => {
                    let word = self.kernel.module.integer(64);
                    let extend = if signed {
                        Opcode::SConvert
                    } else {
                        Opcode::UConvert
                    };
                    self.emit(extend, word, &[value])
                }
                Number::Bool | Number::Float(_) => return Err(self.kernel.no_type(ty)),
            });
        }
        self.require(condition, Failure::Check(check.clone()), &values);
        Ok(())
    }

    /// Stops the thread with `failure`, reporting `values`, unless `condition` holds.
    pub(crate) fn require(&mut self, condition: Id, failure: Failure<'db>, values: &[Id]) {
        self.guard(condition, failure, values, |function| {
            function.leave_function(false);
        });
    }

    /// Reports `failure` with `values` unless `condition` holds, and goes on either way, for
    /// code that every thread of a group has to reach.
    pub(crate) fn note(&mut self, condition: Id, failure: Failure<'db>) {
        self.guard(condition, failure, &[], |_| {});
    }

    /// Reports `failure` with `values` unless `condition` holds, and then does `after`. The
    /// thread goes on when `after` leaves its block open.
    fn guard(
        &mut self,
        condition: Id,
        failure: Failure<'db>,
        values: &[Id],
        after: impl FnOnce(&mut Self),
    ) {
        let check = FailedCheck {
            failure,
            span: self.span,
        };
        let checks = &mut self.kernel.checks;
        let number = checks.iter().position(|known| *known == check);
        let number = number.unwrap_or_else(|| {
            checks.push(check);
            checks.len() - 1
        });
        self.fails = true;
        let report = self.kernel.report();
        let zero = self.kernel.module.constant(64, 0);
        let mut operands = vec![report, self.kernel.module.constant(32, number as u64)];
        operands.extend(values);
        operands.resize(VALUES + 2, zero);
        let [failed, next] = [self.kernel.module.id(), self.kernel.module.id()];
        self.code.select_branch(condition, next, failed, next);
        self.code.open(failed);
        let void = self.kernel.module.void();
        self.emit(Opcode::FunctionCall, void, &operands);
        let block = self.code.current();
        after(self);
        if !self.code.ended(block) {
            self.code.branch(next);
        }
        self.code.open(next);
    }

    /// Returns from this function when the one it just called stopped at a failed check.
    pub(crate) fn stop_if_stopped(&mut self) {
        self.fails = true;
        let condition = self.kernel.module.bool();
        let stopped = self.kernel.stopped;
        let stopped = self.emit(Opcode::Load, condition, &[stopped]);
        let [failed, next] = [self.kernel.module.id(), self.kernel.module.id()];
        self.code.select_branch(stopped, failed, next, next);
        self.code.open(failed);
        self.leave_function(false);
        self.code.open(next);
    }
}

impl Writer<'_, '_> {
    /// The function that takes a check's position and its values, writes the failure record if
    /// no other thread has, and marks the thread as stopped. Written at its first use.
    fn report(&mut self) -> Id {
        if let Some(report) = self.report {
            return report;
        }
        let void = self.module.void();
        let word = self.module.integer(64);
        let half = self.module.integer(32);
        let condition = self.module.bool();
        let mut code = Code::new(&mut self.module);
        let number = self.module.id();
        let values: [Id; VALUES] = std::array::from_fn(|_| self.module.id());
        let yes = self.module.condition(true);
        code.act(Opcode::Store, &[self.stopped.word(), yes.word()]);
        let record = code.emit(&mut self.module, Opcode::Load, word, &[self.record]);
        let pointer = self.module.pointer(Storage::PhysicalStorageBuffer, half);
        let flag = code.emit(&mut self.module, Opcode::ConvertUToPtr, pointer, &[record]);
        let scope = self.module.constant(32, operand::DEVICE_SCOPE);
        let zero = self.module.constant(32, 0);
        let one = self.module.constant(32, 1);
        let before = code.emit(
            &mut self.module,
            Opcode::AtomicCompareExchange,
            half,
            &[flag, scope, zero, zero, one, zero],
        );
        let first = code.emit(&mut self.module, Opcode::IEqual, condition, &[before, zero]);
        let [write, end] = [self.module.id(), self.module.id()];
        code.select_branch(first, write, end, end);
        code.open(write);
        let narrow = Number::Integer {
            bits: 32,
            signed: false,
        };
        let wide = Number::Integer {
            bits: 64,
            signed: false,
        };
        let mut offset = 4;
        for (value, number) in std::iter::once((number, narrow)).chain(values.map(|v| (v, wide))) {
            let distance = self.module.constant(64, offset);
            let address = code.emit(&mut self.module, Opcode::IAdd, word, &[record, distance]);
            memory::store_number(self, &mut code, address, value, number);
            offset = (offset + 8) & !7;
        }
        code.branch(end);
        code.open(end);
        code.end(Opcode::Return, &[]);
        let parameters = [
            (number, half),
            (values[0], word),
            (values[1], word),
            (values[2], word),
        ];
        let mut signature = vec![void.word()];
        signature.extend(parameters.iter().map(|(_, ty)| ty.word()));
        let ty = self.module.ty(Opcode::TypeFunction, &signature);
        let id = self.module.id();
        let words = code.finish(id, void, ty, &parameters);
        self.module.function(&words);
        self.report = Some(id);
        id
    }
}
