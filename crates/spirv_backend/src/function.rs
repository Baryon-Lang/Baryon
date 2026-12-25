//! Writing one function of a kernel: the loop's body, or a function it calls.
//!
//! Every local of the mid-level IR becomes a variable of the SPIR-V function, read and written
//! where the body reads and writes it. A device's driver turns variables back into registers, as
//! `clang` does for the LLVM backend, so nothing here has to.

use crate::code::{BlockIndex, Code};
use crate::control::{Loop, Pending};
use crate::graph::Graph;
use crate::messages::without_messages;
use crate::module::{Id, Module};
use crate::opcode::{Opcode, Storage};
use crate::routine::Name;
use crate::tables::Tables;
use crate::ty::{Form, Number};
use crate::{FailedCheck, Program, Unsupported, exact, remainder};
use database::Db;
use mir::{
    Body, Constant, ConstantValue, Local, LocalKind, Operand, Place, Rvalue, StatementKind,
    TerminatorKind,
};
use source::Span;
use std::collections::{HashMap, HashSet};
use types::{Item, Mode, Type};

/// A function of the program that a kernel calls: the function and its type arguments.
pub(crate) type Instance<'db> = (Item<'db>, Vec<Type<'db>>);

/// What a function is called by, once it is written.
#[derive(Clone, Copy)]
pub(crate) struct Written {
    /// The function.
    pub(crate) id: Id,
    /// The type it returns.
    pub(crate) returns: Id,
    /// Whether a check can stop a thread inside it.
    pub(crate) fails: bool,
}

/// What the functions of one kernel share.
pub(crate) struct Writer<'a, 'db> {
    /// The database the types are interned in.
    pub(crate) db: &'db dyn Db,
    /// The program the loop is part of.
    pub(crate) program: &'a Program<'a, 'db>,
    /// The module being written.
    pub(crate) module: Module,
    /// The checks that can fail, each known to the kernel by its position.
    pub(crate) checks: Vec<FailedCheck<'db>>,
    /// The functions already written.
    pub(crate) written: HashMap<Instance<'db>, Written>,
    /// The functions being written, outermost first, to find recursion.
    pub(crate) open: Vec<Instance<'db>>,
    /// The routines already written.
    pub(crate) routines: HashMap<Name, Id>,
    /// The function that reports a failed check, once one is needed.
    pub(crate) report: Option<Id>,
    /// The variable each thread sets when a check of its own failed.
    pub(crate) stopped: Id,
    /// The variable holding the device address of the failure record.
    pub(crate) record: Id,
    /// The push constants.
    pub(crate) pushed: Id,
    /// The tables of constants in device memory.
    pub(crate) tables: Tables,
}

/// One function being written.
pub(crate) struct Function<'k, 'a, 'db> {
    /// What it shares with the kernel's other functions.
    pub(crate) kernel: &'k mut Writer<'a, 'db>,
    /// Its body.
    pub(crate) body: &'k Body<'db>,
    /// Its instructions.
    pub(crate) code: Code,
    /// The jumps of its body.
    pub(crate) graph: Graph,
    /// The loops around the open block, innermost last.
    pub(crate) loops: Vec<Loop>,
    /// The variable that says where control is going, once two paths need it.
    pub(crate) selector: Option<Id>,
    /// The blocks that already store where they are going.
    pub(crate) stored: HashSet<BlockIndex>,
    /// Each local's variable; `None` for a local that holds nothing.
    pub(crate) locals: Vec<Option<Id>>,
    /// The locals that are tables of constants, and where in the run of arguments each starts.
    pub(crate) tables: HashMap<Local, u64>,
    /// The source of the statement being written, which a failed check reports.
    pub(crate) span: Span,
    /// Whether a check written so far can stop a thread in it.
    pub(crate) fails: bool,
}

impl<'db> Writer<'_, 'db> {
    /// Writes `body` as a function and returns what to call it by. A `Borrow` or `Owned`
    /// parameter arrives as a value, an `InOut` one as a pointer to a variable of the caller,
    /// and one that holds nothing does not arrive.
    pub(crate) fn function(&mut self, body: &Body<'db>) -> Result<Written, Unsupported> {
        let body = &*without_messages(self.db, body);
        if !body.outlined.is_empty() {
            return Err(Unsupported::new("a `prange` loop in a function it calls"));
        }
        let graph = Graph::new(body)?;
        let mut code = Code::new(&mut self.module);
        let mut parameters = Vec::new();
        let mut locals = Vec::new();
        let tables = self.tables(body)?;
        for (index, local) in body.locals.iter().enumerate() {
            if tables.contains_key(&Local::new(index)) || self.form(local.ty)? == Form::Nothing {
                locals.push(None);
                continue;
            }
            let held = self.held(local.ty)?;
            let mode = match &local.kind {
                LocalKind::Parameter { mode, .. } => Some(*mode),
                _ => None,
            };
            locals.push(Some(match mode {
                None => code.variable(&mut self.module, held),
                Some(Mode::InOut) => {
                    let pointer = self.module.pointer(Storage::Function, held);
                    let parameter = self.module.id();
                    parameters.push((parameter, pointer));
                    parameter
                }
                Some(Mode::Borrow | Mode::Owned) => {
                    let parameter = self.module.id();
                    parameters.push((parameter, held));
                    let variable = code.variable(&mut self.module, held);
                    code.act(Opcode::Store, &[variable.word(), parameter.word()]);
                    variable
                }
            }));
        }
        let mut function = Function {
            kernel: self,
            body,
            code,
            graph,
            loops: Vec::new(),
            selector: None,
            stored: HashSet::new(),
            locals,
            tables,
            span: body.span,
            fails: false,
        };
        function.blocks()?;
        let fails = function.fails;
        let code = function.code;
        let returned = body.locals.first().map(|local| local.ty);
        let returns = match returned {
            Some(ty) => self.held(ty)?,
            None => self.module.void(),
        };
        let mut signature = vec![returns.word()];
        signature.extend(parameters.iter().map(|(_, ty)| ty.word()));
        let ty = self.module.ty(Opcode::TypeFunction, &signature);
        let id = self.module.id();
        let words = code.finish(id, returns, ty, &parameters);
        self.module.function(&words);
        Ok(Written { id, returns, fails })
    }
}

impl<'db> Function<'_, '_, 'db> {
    /// Calls the routine `name`, writing it first at its first use.
    pub(crate) fn routine(&mut self, name: Name, arguments: &[Id]) -> Id {
        let routine = if let Some(&routine) = self.kernel.routines.get(&name) {
            routine
        } else {
            let module = &mut self.kernel.module;
            let routine = match name {
                Name::Divide(bits) => exact::divide(module, bits),
                Name::SquareRoot(bits) => exact::square_root(module, bits),
                Name::Remainder(bits) => remainder::remainder(module, bits),
            };
            self.kernel.routines.insert(name, routine);
            routine
        };
        let ty = self.kernel.module.float(name.bits());
        let mut operands = vec![routine];
        operands.extend(arguments);
        self.emit(Opcode::FunctionCall, ty, &operands)
    }

    /// Writes `opcode` with a result of type `ty` and returns the result.
    pub(crate) fn emit(&mut self, opcode: Opcode, ty: Id, operands: &[Id]) -> Id {
        self.code
            .emit(&mut self.kernel.module, opcode, ty, operands)
    }

    /// Writes the statements and terminator of `block` into the open block, and returns where
    /// control goes from the block left open.
    pub(crate) fn block(&mut self, block: usize) -> Result<Pending, Unsupported> {
        self.written_block(block)
            .map_err(|unsupported| unsupported.at(self.span))
    }

    /// Does the work of [`Function::block`], whose error says which statement it is in.
    fn written_block(&mut self, block: usize) -> Result<Pending, Unsupported> {
        let body = self.body;
        let block = &body.blocks[block];
        for statement in &block.statements {
            self.span = statement.span;
            match &statement.kind {
                StatementKind::Assign(place, _) if self.tables.contains_key(&place.local) => {}
                StatementKind::Assign(place, rvalue) => self.assign(place, rvalue)?,
                StatementKind::Drop(place) => {
                    let ty = self.place_type(place)?;
                    if self.kernel.owns(ty)? {
                        return Err(Unsupported::new("a value that has to be freed"));
                    }
                }
                StatementKind::Accumulate { .. } => {
                    return Err(Unsupported::new("`accumulate=`"));
                }
            }
        }
        self.span = block.terminator.span;
        match &block.terminator.kind {
            TerminatorKind::Goto(target) => self.go(target.index()),
            TerminatorKind::Branch {
                condition,
                then,
                otherwise,
            } => {
                let condition = self.operand(condition)?.0;
                self.fork(condition, then.index(), otherwise.index())
            }
            TerminatorKind::Switch {
                value,
                cases,
                otherwise,
            } => {
                let (value, ty) = self.operand(value)?;
                let Number::Integer { bits, .. } = self.kernel.number(ty)? else {
                    return Err(self.kernel.no_type(ty));
                };
                let cases: Vec<(u64, usize)> = cases
                    .iter()
                    .map(|(number, target)| (low_bits(*number), target.index()))
                    .collect();
                self.switch(value, bits, &cases, otherwise.index())
            }
            TerminatorKind::Return => {
                self.leave_function(true);
                Ok(Pending::new())
            }
            TerminatorKind::Unreachable => {
                self.code.end(Opcode::Unreachable, &[]);
                Ok(Pending::new())
            }
            TerminatorKind::Assert {
                condition,
                check,
                target,
            } => {
                if !(self.kernel.program.wraps && check.is_overflow()) {
                    let condition = self.operand(condition)?.0;
                    self.check(condition, check)?;
                }
                self.go(target.index())
            }
            TerminatorKind::Call {
                callee,
                arguments,
                destination,
                target,
                error,
            } => {
                if error.is_some() {
                    return Err(Unsupported::new("a call that can raise"));
                }
                self.call(callee, arguments, destination)?;
                self.go(target.index())
            }
            TerminatorKind::Raise(_) => Err(Unsupported::new("`raise`")),
            TerminatorKind::ParallelFor { .. } => {
                Err(Unsupported::new("a `prange` loop inside it"))
            }
        }
    }

    /// Ends the open block with a return, of the function's result when `finished`, and of a
    /// value nothing reads when a failed check stopped the thread.
    pub(crate) fn leave_function(&mut self, finished: bool) {
        let returned = self.locals.first().copied().flatten();
        let held = self
            .body
            .locals
            .first()
            .and_then(|local| self.kernel.held(local.ty).ok());
        match (returned, held) {
            (Some(variable), Some(ty)) => {
                let value = if finished {
                    self.emit(Opcode::Load, ty, &[variable])
                } else {
                    self.kernel.module.null(ty)
                };
                self.code.end(Opcode::ReturnValue, &[value.word()]);
            }
            _ => self.code.end(Opcode::Return, &[]),
        }
    }

    /// `place = rvalue`.
    fn assign(&mut self, place: &Place, rvalue: &Rvalue<'db>) -> Result<(), Unsupported> {
        let ty = self.place_type(place)?;
        if self.kernel.form(ty)? == Form::Nothing {
            return Ok(());
        }
        let value = self.rvalue(rvalue, ty)?;
        self.write(place, value)
    }

    /// The value of `rvalue`, which has type `ty`.
    fn rvalue(&mut self, rvalue: &Rvalue<'db>, ty: Type<'db>) -> Result<Id, Unsupported> {
        match rvalue {
            Rvalue::Use(operand) => Ok(self.operand(operand)?.0),
            Rvalue::Unary(operator, operand) => self.unary(*operator, operand),
            Rvalue::Binary(operator, left, right) => self.binary(*operator, left, right),
            Rvalue::CheckedBinary(operator, left, right) => {
                self.checked_binary(*operator, left, right, ty)
            }
            Rvalue::Convert(operand, to) => self.convert(operand, *to),
            Rvalue::Reinterpret(operand, to) => self.reinterpret(operand, *to),
            Rvalue::Aggregate(_, operands) => {
                let parts = operands
                    .iter()
                    .map(|operand| Ok(self.operand(operand)?.0))
                    .collect::<Result<Vec<_>, Unsupported>>()?;
                let held = self.kernel.held(ty)?;
                Ok(self.emit(Opcode::CompositeConstruct, held, &parts))
            }
            Rvalue::Length(place, dimension) => self.length(place, *dimension),
            Rvalue::Stride(place, dimension) => self.stride(place, *dimension),
            Rvalue::NewArray(..) | Rvalue::ZeroedArray(..) | Rvalue::Reshaped(..) => {
                Err(Unsupported::new("making an array"))
            }
            Rvalue::Elementwise(_) => Err(Unsupported::new("a whole-array operation")),
            Rvalue::Format(_) => Err(Unsupported::new("text")),
            Rvalue::IsPresent(_) | Rvalue::ErrorIndex(_) | Rvalue::MemberIndex(_) => {
                Err(Unsupported::new("a value of one of several types"))
            }
        }
    }

    /// The value of `operand` and its type. An operand that holds nothing is an error: a kernel
    /// never needs its value.
    pub(crate) fn operand(
        &mut self,
        operand: &Operand<'db>,
    ) -> Result<(Id, Type<'db>), Unsupported> {
        match operand {
            Operand::Copy(place) | Operand::Move(place) => {
                let ty = self.place_type(place)?;
                let value = self.read(place)?;
                Ok((value.ok_or_else(|| self.kernel.no_type(ty))?, ty))
            }
            Operand::Constant(constant) => Ok((self.constant(constant)?, constant.ty)),
        }
    }

    /// The value of `constant`.
    fn constant(&mut self, constant: &Constant<'db>) -> Result<Id, Unsupported> {
        if let ConstantValue::Complex { real, imaginary } = constant.value
            && let Some(bits) = self.kernel.complex_bits(constant.ty)
        {
            let parts = [real, imaginary].map(|part| {
                self.kernel
                    .module
                    .float_constant(bits, f64::from_bits(part))
            });
            return self.complex_value(constant.ty, parts);
        }
        let number = self.kernel.number(constant.ty)?;
        match (&constant.value, number) {
            (ConstantValue::Bool(value), Number::Bool) => Ok(self.kernel.module.condition(*value)),
            (ConstantValue::Integer(value), Number::Integer { bits, .. }) => {
                Ok(self.kernel.module.constant(bits, low_bits(*value)))
            }
            (ConstantValue::Float(value), Number::Float(bits)) => Ok(self
                .kernel
                .module
                .float_constant(bits, f64::from_bits(*value))),
            _ => Err(self.kernel.no_type(constant.ty)),
        }
    }

    /// The type of `local`.
    pub(crate) fn local_type(&self, local: Local) -> Type<'db> {
        self.body.locals[local.index()].ty
    }
}

/// The low 64 bits of `value`: its two's complement form in any integer type.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the low bits are the value's two's complement form"
)]
pub(crate) fn low_bits(value: i128) -> u64 {
    value as u64
}
