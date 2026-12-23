//! The instructions of one function being written: its variables and its blocks.
//!
//! SPIR-V wants every variable of a function declared at the start of its first block, and a
//! block's merge instruction just before its terminator. [`Code`] keeps the three apart, so the
//! `control` module can still add to a block that already ended.

use crate::module::{Id, Module, encode};
use crate::opcode::{Extended, Opcode, Storage, operand};

/// The position of a block in [`Code`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct BlockIndex(usize);

/// One block of a function.
struct Block {
    /// Its label.
    label: Id,
    /// Its instructions before the end.
    body: Vec<u32>,
    /// Its merge instruction, when it is a header, and its terminator.
    end: Vec<u32>,
}

/// A function's variables and blocks, in the order they are written.
pub(crate) struct Code {
    /// The variables, declared at the start of the first block.
    variables: Vec<u32>,
    /// The blocks.
    blocks: Vec<Block>,
}

impl Code {
    /// Code whose first block is open.
    pub(crate) fn new(module: &mut Module) -> Self {
        let mut code = Self {
            variables: Vec::new(),
            blocks: Vec::new(),
        };
        let label = module.id();
        code.open(label);
        code
    }

    /// Starts the block `label`; what follows is written into it.
    pub(crate) fn open(&mut self, label: Id) {
        self.blocks.push(Block {
            label,
            body: Vec::new(),
            end: Vec::new(),
        });
    }

    /// The block being written.
    pub(crate) fn current(&self) -> BlockIndex {
        BlockIndex(self.blocks.len() - 1)
    }

    /// Writes an instruction with no result into the current block.
    pub(crate) fn act(&mut self, opcode: Opcode, operands: &[u32]) {
        let current = self.current();
        self.act_in(current, opcode, operands);
    }

    /// Writes an instruction with no result at the end of `block`, before the block's merge
    /// instruction and terminator if it has them.
    pub(crate) fn act_in(&mut self, block: BlockIndex, opcode: Opcode, operands: &[u32]) {
        if let Some(block) = self.blocks.get_mut(block.0) {
            encode(&mut block.body, opcode, operands);
        }
    }

    /// Writes an instruction of the current block's end: a merge instruction or a terminator.
    pub(crate) fn end(&mut self, opcode: Opcode, operands: &[u32]) {
        if let Some(block) = self.blocks.last_mut() {
            encode(&mut block.end, opcode, operands);
        }
    }

    /// Whether `block` has its merge instruction or terminator.
    pub(crate) fn ended(&self, block: BlockIndex) -> bool {
        self.blocks
            .get(block.0)
            .is_some_and(|block| !block.end.is_empty())
    }

    /// Ends the current block with a jump to `label`.
    pub(crate) fn branch(&mut self, label: Id) {
        self.end(Opcode::Branch, &[label.word()]);
    }

    /// Ends the current block with a jump to `then` when `condition` holds, else to `otherwise`,
    /// whose paths meet at `merge`.
    pub(crate) fn select_branch(&mut self, condition: Id, then: Id, otherwise: Id, merge: Id) {
        self.end(Opcode::SelectionMerge, &[merge.word(), 0]);
        self.end(
            Opcode::BranchConditional,
            &[condition.word(), then.word(), otherwise.word()],
        );
    }

    /// A new variable of this function holding a `ty`: a pointer to it.
    pub(crate) fn variable(&mut self, module: &mut Module, ty: Id) -> Id {
        let pointer = module.pointer(Storage::Function, ty);
        let id = module.id();
        let operands = [pointer.word(), id.word(), Storage::Function as u32];
        encode(&mut self.variables, Opcode::Variable, &operands);
        id
    }

    /// Writes `opcode` with a result of type `ty` and returns the result.
    pub(crate) fn emit(
        &mut self,
        module: &mut Module,
        opcode: Opcode,
        ty: Id,
        operands: &[Id],
    ) -> Id {
        let words: Vec<u32> = operands.iter().map(|operand| operand.word()).collect();
        self.emit_words(module, opcode, ty, &words)
    }

    /// [`emit`](Self::emit) with operands that are not all ids.
    pub(crate) fn emit_words(
        &mut self,
        module: &mut Module,
        opcode: Opcode,
        ty: Id,
        operands: &[u32],
    ) -> Id {
        let id = module.id();
        let mut words = vec![ty.word(), id.word()];
        words.extend_from_slice(operands);
        self.act(opcode, &words);
        id
    }

    /// Writes a float operation that a driver must not fuse with another one, so its result
    /// is the correctly rounded one on every device.
    pub(crate) fn emit_exact(
        &mut self,
        module: &mut Module,
        opcode: Opcode,
        ty: Id,
        operands: &[Id],
    ) -> Id {
        let id = self.emit(module, opcode, ty, operands);
        module.decorate(id, &[operand::NO_CONTRACTION]);
        id
    }

    /// Calls `function` of the GLSL.std.450 set, whose result has type `ty`.
    pub(crate) fn extended(
        &mut self,
        module: &mut Module,
        function: Extended,
        ty: Id,
        arguments: &[Id],
    ) -> Id {
        let operands = crate::module::extended_operands(module.extended(), function, arguments);
        self.emit_words(module, Opcode::ExtInst, ty, &operands)
    }

    /// Part `position` of the composite `value`, of type `ty`.
    pub(crate) fn extract(&mut self, module: &mut Module, ty: Id, value: Id, position: u32) -> Id {
        self.emit_words(
            module,
            Opcode::CompositeExtract,
            ty,
            &[value.word(), position],
        )
    }

    /// The whole function: `id`, returning a `returns`, of type `ty`, with the parameter
    /// instructions `parameters`.
    pub(crate) fn finish(self, id: Id, returns: Id, ty: Id, parameters: &[(Id, Id)]) -> Vec<u32> {
        let mut words = Vec::new();
        let header = [returns.word(), id.word(), 0, ty.word()];
        encode(&mut words, Opcode::Function, &header);
        for (parameter, ty) in parameters {
            let operands = [ty.word(), parameter.word()];
            encode(&mut words, Opcode::FunctionParameter, &operands);
        }
        for (position, block) in self.blocks.iter().enumerate() {
            encode(&mut words, Opcode::Label, &[block.label.word()]);
            if position == 0 {
                words.extend_from_slice(&self.variables);
            }
            words.extend_from_slice(&block.body);
            words.extend_from_slice(&block.end);
        }
        encode(&mut words, Opcode::FunctionEnd, &[]);
        words
    }
}
