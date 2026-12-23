//! Writing a *routine*: a function of the kernel that no program holds, such as an exact
//! division. A [`Routine`] is straight code on numbers, so it needs none of what
//! [`Function`](crate::function::Function) knows about a body.

use crate::code::Code;
use crate::module::{Id, Module};
use crate::opcode::{Extended, Opcode};

/// Which routine a kernel holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Name {
    /// `a / b` of floats this wide, correctly rounded.
    Divide(u32),
    /// The square root of a float this wide, correctly rounded.
    SquareRoot(u32),
}

/// A routine being written.
pub(crate) struct Routine<'m> {
    /// The module it goes into.
    pub(crate) module: &'m mut Module,
    /// Its instructions.
    code: Code,
    /// Its parameters, each with its type.
    parameters: Vec<(Id, Id)>,
}

impl<'m> Routine<'m> {
    /// An empty routine.
    pub(crate) fn new(module: &'m mut Module) -> Self {
        let code = Code::new(module);
        Self {
            module,
            code,
            parameters: Vec::new(),
        }
    }

    /// One more parameter, of type `ty`.
    pub(crate) fn parameter(&mut self, ty: Id) -> Id {
        let id = self.module.id();
        self.parameters.push((id, ty));
        id
    }

    /// Ends the routine with the result `value`, of type `ty`, adds it to the module, and
    /// returns what to call it by.
    pub(crate) fn finish(mut self, value: Id, ty: Id) -> Id {
        self.code.end(Opcode::ReturnValue, &[value.word()]);
        let mut signature = vec![ty.word()];
        signature.extend(self.parameters.iter().map(|(_, ty)| ty.word()));
        let function = self.module.ty(Opcode::TypeFunction, &signature);
        let id = self.module.id();
        let words = self.code.finish(id, ty, function, &self.parameters);
        self.module.function(&words);
        id
    }

    /// `opcode` with a result of type `ty`.
    pub(crate) fn emit(&mut self, opcode: Opcode, ty: Id, operands: &[Id]) -> Id {
        self.code.emit(self.module, opcode, ty, operands)
    }

    /// `function` of GLSL.std.450 with a result of type `ty`.
    pub(crate) fn extended(&mut self, function: Extended, ty: Id, arguments: &[Id]) -> Id {
        self.code.extended(self.module, function, ty, arguments)
    }

    /// `opcode` on floats `bits` wide, rounded the same way on every device.
    pub(crate) fn float(&mut self, bits: u32, opcode: Opcode, a: Id, b: Id) -> Id {
        let ty = self.module.float(bits);
        self.code.emit_exact(self.module, opcode, ty, &[a, b])
    }

    /// The 64-bit integer `value`.
    pub(crate) fn word(&mut self, value: u64) -> Id {
        self.module.constant(64, value)
    }

    /// `opcode` on 64-bit integers.
    pub(crate) fn integer(&mut self, opcode: Opcode, a: Id, b: Id) -> Id {
        let ty = self.module.integer(64);
        self.emit(opcode, ty, &[a, b])
    }

    /// The condition that `opcode` compares two numbers, or joins two conditions, to.
    pub(crate) fn test(&mut self, opcode: Opcode, a: Id, b: Id) -> Id {
        let ty = self.module.bool();
        self.emit(opcode, ty, &[a, b])
    }

    /// The 64-bit integer `then` where `condition` holds, else `otherwise`.
    pub(crate) fn choose(&mut self, condition: Id, then: Id, otherwise: Id) -> Id {
        let ty = self.module.integer(64);
        self.emit(Opcode::Select, ty, &[condition, then, otherwise])
    }

    /// 1 where `condition` holds, else 0, in 64 bits.
    pub(crate) fn one_if(&mut self, condition: Id) -> Id {
        let [one, zero] = [self.word(1), self.word(0)];
        self.choose(condition, one, zero)
    }
}
