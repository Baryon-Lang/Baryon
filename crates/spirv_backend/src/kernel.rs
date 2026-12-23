//! The entry points: reading the arguments, computing one iteration per thread, and storing
//! what reductions give. The crate documentation says what the host passes and reads.

use crate::code::Code;
use crate::failure::FailedCheck;
use crate::function::{Function, Writer};
use crate::graph::Graph;
use crate::messages::without_messages;
use crate::module::{Id, Module};
use crate::opcode::{Opcode, Storage, operand};
use crate::reduce::Reduced;
use crate::tables::Tables;
use crate::ty::{Form, Number};
use crate::{Program, Unsupported};
use database::Db;
use mir::{Body, LocalKind, ReductionOperator};
use std::collections::{HashMap, HashSet};
use types::{Layout, Mode, Type};

/// How many threads a group of a kernel without reductions has. Every Vulkan device runs 128.
const GROUP: u32 = 64;

/// How many iterations a reduction joins in one block, and the threads of a group that does:
/// decision 0093 fixes it, since it decides the tree and so the bits of the result.
pub(crate) const BLOCK: u32 = 256;

/// Where the reductions' addresses start in the arguments, in bytes.
const RESULTS: u64 = 16;

/// A `prange` loop to compile.
#[derive(Clone, Copy, Debug)]
pub struct Loop<'a, 'db> {
    /// The body of one iteration, one of [`Body::outlined`]: its parameters are the iteration,
    /// the loop's arguments, and one `InOut` variable per reduction.
    pub body: &'a Body<'db>,
    /// How each reduction's contributions combine, in the order of those parameters.
    pub reductions: &'a [ReductionOperator],
}

/// A compiled loop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kernel<'db> {
    /// The SPIR-V module.
    pub words: Vec<u32>,
    /// How many consecutive iterations one group of threads computes.
    pub group: u32,
    /// Where each argument of the loop starts in the run of arguments, in bytes. `None` for an
    /// argument that holds nothing.
    pub arguments: Vec<Option<u64>>,
    /// The size of the run of arguments, in bytes, with the tables at its end.
    pub size: u64,
    /// The tables of constants the kernel looks up, which the host copies to the last words of
    /// the run of arguments (decision 0103). Empty for a kernel with none.
    pub tables: Vec<u64>,
    /// The checks that can fail, each at the position a failure record names it by.
    pub checks: Vec<FailedCheck<'db>>,
}

/// Compiles `parallel` as a kernel.
///
/// Cost: the time and the size of the result grow with the body and with each distinct
/// function it calls, which are compiled once each.
///
/// The crate documentation has an example.
///
/// # Errors
///
/// [`Unsupported`] when the loop, or a function it calls, does something this backend has no
/// instructions for, such as making an array or raising an error.
pub fn kernel<'a, 'db>(
    db: &'db dyn Db,
    parallel: &Loop<'a, 'db>,
    program: &'a Program<'a, 'db>,
) -> Result<Kernel<'db>, Unsupported> {
    let mut module = Module::new();
    let word = module.integer(64);
    let condition = module.bool();
    let stopped = module.global(Storage::Private, condition);
    let record = module.global(Storage::Private, word);
    let block = module.words_block(3);
    let pushed = module.global(Storage::PushConstant, block);
    let mut writer = Writer {
        db,
        program,
        module,
        checks: Vec::new(),
        written: HashMap::new(),
        open: Vec::new(),
        routines: HashMap::new(),
        report: None,
        stopped,
        record,
        pushed,
        tables: Tables::default(),
    };
    let body = &*without_messages(db, parallel.body);
    let parameters = body.parameter_count as usize;
    let Some(count) = parameters.checked_sub(parallel.reductions.len() + 1) else {
        return Err(Unsupported::new("`accumulate=`"));
    };
    let reduced = &body.locals[2 + count..=parameters];
    let mut reductions = Vec::with_capacity(reduced.len());
    for (&operator, local) in parallel.reductions.iter().zip(reduced) {
        let number = writer.number(local.ty)?;
        let held = writer.scalar(number);
        let shared = writer.module.array(held, u64::from(BLOCK));
        let shared = writer.module.global(Storage::Workgroup, shared);
        reductions.push(Reduced {
            operator,
            number,
            shared,
        });
    }
    let (arguments, size) = lay_out(&writer, &body.locals[2..2 + count], reductions.len())?;
    writer.tables.start = size;
    let inputs = Inputs::new(&mut writer);
    let group = if reductions.is_empty() { GROUP } else { BLOCK };
    let main = entry(&mut writer, body, |function| {
        function.main(&inputs, &arguments, &reductions, group)
    })?;
    writer.module.entry("main", main, group);
    if !reductions.is_empty() {
        let combine = entry(&mut writer, body, |function| {
            function.combine(&inputs, &reductions)
        })?;
        writer.module.entry("combine", combine, group);
    }
    Ok(Kernel {
        words: writer.module.finish(),
        group,
        arguments,
        size: size + writer.tables.words.len() as u64 * 8,
        tables: writer.tables.words,
        checks: writer.checks,
    })
}

/// Where each argument starts in the run of arguments, after the addresses of `reductions`
/// results, and the size of the whole run. Every argument starts at a multiple of 8 bytes.
fn lay_out<'db>(
    writer: &Writer<'_, 'db>,
    locals: &[mir::LocalDeclaration<'db>],
    reductions: usize,
) -> Result<(Vec<Option<u64>>, u64), Unsupported> {
    let mut size = RESULTS + reductions as u64 * 8;
    let mut offsets = Vec::with_capacity(locals.len());
    for local in locals {
        if writer.form(local.ty)? == Form::Nothing {
            offsets.push(None);
            continue;
        }
        offsets.push(Some(size));
        size = Layout::size(writer.layout(local.ty)?)
            .checked_next_multiple_of(8)
            .and_then(|bytes| size.checked_add(bytes))
            .ok_or_else(|| Unsupported::new("arguments larger than memory"))?;
    }
    Ok((offsets, size))
}

/// The variables a dispatch fills in for every thread.
struct Inputs {
    /// The group's position in the dispatch.
    group: Id,
    /// The thread's position in its group.
    local: Id,
}

/// One of the push constants, by its position.
#[derive(Clone, Copy)]
pub(crate) enum Pushed {
    /// The device address of the arguments.
    Arguments = 0,
    /// The first iteration, or block of iterations, of the dispatch.
    First = 1,
    /// How many blocks apart the results `combine` joins are.
    Stride = 2,
}

impl Inputs {
    /// Declares the variables.
    fn new(writer: &mut Writer<'_, '_>) -> Self {
        let module = &mut writer.module;
        let half = module.integer(32);
        let position = module.ty(Opcode::TypeVector, &[half.word(), 3]);
        let mut input = |built_in| {
            let variable = module.global(Storage::Input, position);
            module.decorate(variable, &[operand::BUILT_IN, built_in]);
            variable
        };
        Self {
            group: input(operand::WORKGROUP_ID),
            local: input(operand::LOCAL_INVOCATION_ID),
        }
    }
}

/// Writes a function that takes and returns nothing, whose code `write` writes. Its checks
/// belong to the whole of `body`.
fn entry<'a, 'db>(
    writer: &mut Writer<'a, 'db>,
    body: &Body<'db>,
    write: impl FnOnce(&mut Function<'_, 'a, 'db>) -> Result<(), Unsupported>,
) -> Result<Id, Unsupported> {
    let code = Code::new(&mut writer.module);
    let graph = Graph::new(body)?;
    let mut function = Function {
        kernel: writer,
        body,
        code,
        graph,
        loops: Vec::new(),
        selector: None,
        stored: HashSet::new(),
        locals: Vec::new(),
        tables: HashMap::new(),
        span: body.span,
        fails: false,
    };
    write(&mut function)?;
    let mut code = function.code;
    code.end(Opcode::Return, &[]);
    let void = writer.module.void();
    let ty = writer.module.ty(Opcode::TypeFunction, &[void.word()]);
    let id = writer.module.id();
    let words = code.finish(id, void, ty, &[]);
    writer.module.function(&words);
    Ok(id)
}

/// The kind of a 64-bit count or address.
const WORD: Number = Number::Integer {
    bits: 64,
    signed: false,
};

impl<'db> Function<'_, '_, 'db> {
    /// The push constant `pushed`.
    pub(crate) fn pushed(&mut self, pushed: Pushed) -> Id {
        let word = self.kernel.module.integer(64);
        let pointer = self.kernel.module.pointer(Storage::PushConstant, word);
        let position = self.kernel.module.constant(32, pushed as u64);
        let pointer = self.emit(
            Opcode::AccessChain,
            pointer,
            &[self.kernel.pushed, position],
        );
        self.emit(Opcode::Load, word, &[pointer])
    }

    /// The first component of the position in the variable `input`: every dispatch is a line.
    fn position(&mut self, input: Id) -> Id {
        let half = self.kernel.module.integer(32);
        let all = self.kernel.module.ty(Opcode::TypeVector, &[half.word(), 3]);
        let all = self.emit(Opcode::Load, all, &[input]);
        self.code.extract(&mut self.kernel.module, half, all, 0)
    }

    /// `base + index * step` in 64 bits.
    fn step(&mut self, base: Id, index: Id, step: Id) -> Id {
        let word = self.kernel.module.integer(64);
        let distance = self.emit(Opcode::IMul, word, &[index, step]);
        self.emit(Opcode::IAdd, word, &[base, distance])
    }

    /// The 32-bit `value` in 64 bits.
    fn widen(&mut self, value: Id) -> Id {
        let word = self.kernel.module.integer(64);
        self.emit(Opcode::UConvert, word, &[value])
    }

    /// How many of a group's threads have an item, when `left` items remain from its first on:
    /// all of them or `left`, in 32 bits.
    fn items(&mut self, left: Id) -> Id {
        let word = self.kernel.module.integer(64);
        let half = self.kernel.module.integer(32);
        let condition = self.kernel.module.bool();
        let most = self.kernel.module.constant(64, u64::from(BLOCK));
        let few = self.emit(Opcode::ULessThan, condition, &[left, most]);
        let items = self.emit(Opcode::Select, word, &[few, left, most]);
        self.emit(Opcode::UConvert, half, &[items])
    }

    /// Clears the thread's failure and finds the failure record. Every entry point starts
    /// with it. Returns the address of the arguments and the number of iterations.
    fn start(&mut self) -> (Id, Id) {
        let no = self.kernel.module.condition(false);
        let [stopped, record] = [self.kernel.stopped, self.kernel.record];
        self.code.act(Opcode::Store, &[stopped.word(), no.word()]);
        let arguments = self.pushed(Pushed::Arguments);
        let count = self.load_number(arguments, WORD);
        let address = self.offset(arguments, 8);
        let address = self.load_number(address, WORD);
        self.code
            .act(Opcode::Store, &[record.word(), address.word()]);
        (arguments, count)
    }

    /// The entry point that computes iterations, `group` to a group.
    fn main(
        &mut self,
        inputs: &Inputs,
        offsets: &[Option<u64>],
        reductions: &[Reduced],
        group: u32,
    ) -> Result<(), Unsupported> {
        let word = self.kernel.module.integer(64);
        let condition = self.kernel.module.bool();
        let (arguments, count) = self.start();
        let first = self.pushed(Pushed::First);
        let size = self.kernel.module.constant(64, u64::from(group));
        let position = self.position(inputs.group);
        let position = self.widen(position);
        let base = self.step(first, position, size);
        let local = self.position(inputs.local);
        let offset = self.widen(local);
        let iteration = self.emit(Opcode::IAdd, word, &[base, offset]);
        let wanted = self.emit(Opcode::ULessThan, condition, &[iteration, count]);
        self.when(wanted, |function| {
            function.iterate(iteration, arguments, offsets, reductions, local)
        })?;
        if reductions.is_empty() {
            return Ok(());
        }
        let left = self.emit(Opcode::ISub, word, &[count, base]);
        let items = self.items(left);
        self.join_group(reductions, local, items)?;
        let block = self.emit(Opcode::UDiv, word, &[base, size]);
        self.store_joined(arguments, reductions, local, block)
    }

    /// Computes the iteration `iteration`: reads the arguments, calls the body, and leaves what
    /// it reduces in the group's memory at the thread's position, `local`.
    fn iterate(
        &mut self,
        iteration: Id,
        arguments: Id,
        offsets: &[Option<u64>],
        reductions: &[Reduced],
        local: Id,
    ) -> Result<(), Unsupported> {
        let body = self.body;
        let written = self.kernel.function(body)?;
        let mut operands = vec![written.id, iteration];
        for (declaration, offset) in body.locals[2..].iter().zip(offsets) {
            let ty: Type<'db> = declaration.ty;
            let Some(offset) = offset else {
                continue;
            };
            let address = self.offset(arguments, *offset);
            let value = self
                .load(address, ty)?
                .ok_or_else(|| self.kernel.no_type(ty))?;
            let changed = matches!(
                declaration.kind,
                LocalKind::Parameter {
                    mode: Mode::InOut,
                    ..
                }
            );
            operands.push(if changed {
                let held = self.kernel.held(ty)?;
                self.filled(held, value)
            } else {
                value
            });
        }
        let mut contributions = Vec::with_capacity(reductions.len());
        for reduced in reductions {
            let held = self.kernel.scalar(reduced.number);
            let identity = self.identity(reduced.operator, reduced.number)?;
            let variable = self.filled(held, identity);
            contributions.push((variable, held));
            operands.push(variable);
        }
        self.emit(Opcode::FunctionCall, written.returns, &operands);
        for (&reduced, (variable, held)) in reductions.iter().zip(contributions) {
            let value = self.emit(Opcode::Load, held, &[variable]);
            let shared = self.shared(reduced, local);
            self.code.act(Opcode::Store, &[shared.word(), value.word()]);
        }
        Ok(())
    }

    /// A new variable of type `held` that holds `value`.
    fn filled(&mut self, held: Id, value: Id) -> Id {
        let variable = self.code.variable(&mut self.kernel.module, held);
        self.code
            .act(Opcode::Store, &[variable.word(), value.word()]);
        variable
    }

    /// The entry point that joins the results of blocks, 256 of them, a stride apart, to a
    /// group, and stores each group's result where its first one was.
    fn combine(&mut self, inputs: &Inputs, reductions: &[Reduced]) -> Result<(), Unsupported> {
        let word = self.kernel.module.integer(64);
        let condition = self.kernel.module.bool();
        let (arguments, count) = self.start();
        let first = self.pushed(Pushed::First);
        let stride = self.pushed(Pushed::Stride);
        let size = self.kernel.module.constant(64, u64::from(BLOCK));
        let blocks = self.divided_up(count, size);
        let group = self.position(inputs.group);
        let group = self.widen(group);
        let reach = self.emit(Opcode::IMul, word, &[stride, size]);
        let base = self.step(first, group, reach);
        let local = self.position(inputs.local);
        let offset = self.widen(local);
        let block = self.step(base, offset, stride);
        let wanted = self.emit(Opcode::ULessThan, condition, &[block, blocks]);
        self.when(wanted, |function| {
            for (position, &reduced) in reductions.iter().enumerate() {
                let address = function.result(arguments, position, reduced, block)?;
                let value = function.load_number(address, reduced.number);
                let shared = function.shared(reduced, local);
                function
                    .code
                    .act(Opcode::Store, &[shared.word(), value.word()]);
            }
            Ok(())
        })?;
        let left = self.emit(Opcode::ISub, word, &[blocks, base]);
        let left = self.divided_up(left, stride);
        let items = self.items(left);
        self.join_group(reductions, local, items)?;
        self.store_joined(arguments, reductions, local, base)
    }

    /// `count / size` rounded up; `count` is at least 1, so nothing overflows.
    fn divided_up(&mut self, count: Id, size: Id) -> Id {
        let word = self.kernel.module.integer(64);
        let one = self.kernel.module.constant(64, 1);
        let last = self.emit(Opcode::ISub, word, &[count, one]);
        let whole = self.emit(Opcode::UDiv, word, &[last, size]);
        self.emit(Opcode::IAdd, word, &[whole, one])
    }

    /// The address of reduction `position`'s result for `block`.
    fn result(
        &mut self,
        arguments: Id,
        position: usize,
        reduced: Reduced,
        block: Id,
    ) -> Result<Id, Unsupported> {
        let bytes = match reduced.number {
            Number::Integer { bits, .. } | Number::Float(bits) => bits / 8,
            Number::Bool => return Err(Unsupported::new("a reduction of a `bool`")),
        };
        let address = self.offset(arguments, RESULTS + position as u64 * 8);
        let results = self.load_number(address, WORD);
        let bytes = self.kernel.module.constant(64, u64::from(bytes));
        Ok(self.step(results, block, bytes))
    }

    /// Stores the group's joined numbers as the results of `block`, from its first thread.
    fn store_joined(
        &mut self,
        arguments: Id,
        reductions: &[Reduced],
        local: Id,
        block: Id,
    ) -> Result<(), Unsupported> {
        let condition = self.kernel.module.bool();
        let zero = self.kernel.module.constant(32, 0);
        let first = self.emit(Opcode::IEqual, condition, &[local, zero]);
        self.when(first, |function| {
            for (position, &reduced) in reductions.iter().enumerate() {
                let held = function.kernel.scalar(reduced.number);
                let shared = function.shared(reduced, zero);
                let value = function.emit(Opcode::Load, held, &[shared]);
                let address = function.result(arguments, position, reduced, block)?;
                function.store_number(address, value, reduced.number);
            }
            Ok(())
        })
    }
}
