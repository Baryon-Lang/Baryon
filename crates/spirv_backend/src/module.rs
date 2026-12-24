//! Writing a SPIR-V module: its sections, the ids of its values, and its types and constants,
//! each declared once however often it is asked for.
//!
//! A module is a list of 32-bit words. After a five-word header comes one instruction after
//! another, each a word holding its length and [`Opcode`], then its operands. The specification
//! fixes the order of the sections (section 2.4), so [`Module`] keeps each in a list of its own
//! and joins them at the end.

use crate::opcode::{Capability, Extended, Opcode, Storage, operand};
use std::collections::{BTreeSet, HashMap};

/// The number that names a value, type, block or function in the module.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct Id(u32);

impl Id {
    /// The id as an instruction's operand.
    pub(crate) fn word(self) -> u32 {
        self.0
    }
}

/// The first word of every SPIR-V module.
const MAGIC: u32 = 0x0723_0203;

/// SPIR-V 1.5, which every Vulkan 1.2 driver reads.
const VERSION: u32 = 0x0001_0500;

/// Adds the instruction `opcode` with `operands` to `words`.
pub(crate) fn encode(words: &mut Vec<u32>, opcode: Opcode, operands: &[u32]) {
    let length = u32::try_from(operands.len() + 1).unwrap_or(u32::MAX);
    assert!(length <= 0xffff, "an instruction has at most 65535 words");
    words.push(length << 16 | u32::from(opcode as u16));
    words.extend_from_slice(operands);
}

/// `text` as SPIR-V stores it: its bytes and a zero byte, four to a word, lowest byte first.
fn text_words(text: &str) -> Vec<u32> {
    let mut bytes = text.as_bytes().to_vec();
    bytes.push(0);
    bytes
        .chunks(4)
        .map(|chunk| {
            chunk
                .iter()
                .rev()
                .fold(0, |word, &byte| word << 8 | u32::from(byte))
        })
        .collect()
}

/// A module being written.
pub(crate) struct Module {
    /// The number the next id gets.
    next: u32,
    /// The features used.
    capabilities: BTreeSet<Capability>,
    /// The id of the GLSL.std.450 instruction set.
    extended: Id,
    /// The entry points: each one's name and function, with its workgroup size.
    entries: Vec<(&'static str, Id, u32)>,
    /// The global variables the entry points use, which each of them lists.
    interface: Vec<Id>,
    /// The widths of float used, each of which gets the execution modes that fix its results.
    floats: BTreeSet<u32>,
    /// Decorations of ids and members.
    decorations: Vec<u32>,
    /// Types, constants and global variables, each before its first use.
    declarations: Vec<u32>,
    /// The id of each type and constant already declared, by its opcode and operands.
    declared: HashMap<(Opcode, Vec<u32>), Id>,
    /// The functions written so far.
    functions: Vec<u32>,
}

impl Module {
    /// An empty module that can address device memory and count in 64 bits.
    pub(crate) fn new() -> Self {
        Self {
            next: 2,
            capabilities: BTreeSet::from([
                Capability::Shader,
                Capability::Int64,
                Capability::PhysicalStorageBufferAddresses,
            ]),
            extended: Id(1),
            entries: Vec::new(),
            interface: Vec::new(),
            floats: BTreeSet::new(),
            decorations: Vec::new(),
            declarations: Vec::new(),
            declared: HashMap::new(),
            functions: Vec::new(),
        }
    }

    /// A new id.
    pub(crate) fn id(&mut self) -> Id {
        let id = Id(self.next);
        self.next += 1;
        id
    }

    /// Declares that the module uses `capability`.
    pub(crate) fn require(&mut self, capability: Capability) {
        self.capabilities.insert(capability);
    }

    /// The id of the GLSL.std.450 instruction set, for [`Opcode::ExtInst`].
    pub(crate) fn extended(&self) -> Id {
        self.extended
    }

    /// Marks `id` with a decoration and its operands.
    pub(crate) fn decorate(&mut self, id: Id, decoration: &[u32]) {
        let mut operands = vec![id.word()];
        operands.extend_from_slice(decoration);
        encode(&mut self.decorations, Opcode::Decorate, &operands);
    }

    /// The type `opcode` with `operands`, declared at its first use.
    pub(crate) fn ty(&mut self, opcode: Opcode, operands: &[u32]) -> Id {
        let key = (opcode, operands.to_vec());
        if let Some(&id) = self.declared.get(&key) {
            return id;
        }
        let id = self.id();
        let mut words = vec![id.word()];
        words.extend_from_slice(operands);
        encode(&mut self.declarations, opcode, &words);
        self.declared.insert(key, id);
        id
    }

    /// The type of no value.
    pub(crate) fn void(&mut self) -> Id {
        self.ty(Opcode::TypeVoid, &[])
    }

    /// The type of a condition.
    pub(crate) fn bool(&mut self) -> Id {
        self.ty(Opcode::TypeBool, &[])
    }

    /// The integer type of `bits`. Signed and unsigned integers share it: the instructions,
    /// not the types, say which one is meant.
    pub(crate) fn integer(&mut self, bits: u32) -> Id {
        match bits {
            8 => self.require(Capability::Int8),
            16 => self.require(Capability::Int16),
            _ => {}
        }
        self.ty(Opcode::TypeInt, &[bits, 0])
    }

    /// The float type of `bits`, 32 or 64.
    pub(crate) fn float(&mut self, bits: u32) -> Id {
        if bits == 64 {
            self.require(Capability::Float64);
        }
        if self.floats.insert(bits) {
            self.require(Capability::SignedZeroInfNanPreserve);
            self.require(Capability::RoundingModeRte);
        }
        self.ty(Opcode::TypeFloat, &[bits])
    }

    /// The type of a pointer to a `pointee` in `storage`.
    pub(crate) fn pointer(&mut self, storage: Storage, pointee: Id) -> Id {
        self.ty(Opcode::TypePointer, &[storage as u32, pointee.word()])
    }

    /// The array type of `count` values of `element`.
    pub(crate) fn array(&mut self, element: Id, count: u64) -> Id {
        let count = self.constant(32, count);
        self.ty(Opcode::TypeArray, &[element.word(), count.word()])
    }

    /// The record type of `members`.
    pub(crate) fn structure(&mut self, members: &[Id]) -> Id {
        let members: Vec<u32> = members.iter().map(|member| member.word()).collect();
        self.ty(Opcode::TypeStruct, &members)
    }

    /// The record type the host fills with 64-bit words and sends with a dispatch: `count` of
    /// them, one after another. Call it once: its layout is decorated each time.
    pub(crate) fn words_block(&mut self, count: u32) -> Id {
        let word = self.integer(64);
        let id = self.id();
        let mut operands = vec![id.word()];
        operands.extend(std::iter::repeat_n(word.word(), count as usize));
        encode(&mut self.declarations, Opcode::TypeStruct, &operands);
        self.decorate(id, &[operand::BLOCK]);
        for member in 0..count {
            let offset = [id.word(), member, operand::OFFSET, member * 8];
            encode(&mut self.decorations, Opcode::MemberDecorate, &offset);
        }
        id
    }

    /// The constant of type `ty` whose bits are `words`, lowest first.
    pub(crate) fn constant_words(&mut self, ty: Id, words: &[u32]) -> Id {
        let mut key = vec![ty.word()];
        key.extend_from_slice(words);
        let key = (Opcode::Constant, key);
        if let Some(&id) = self.declared.get(&key) {
            return id;
        }
        let id = self.id();
        let mut operands = vec![ty.word(), id.word()];
        operands.extend_from_slice(words);
        encode(&mut self.declarations, Opcode::Constant, &operands);
        self.declared.insert(key, id);
        id
    }

    /// The integer constant whose low `bits` bits are those of `value`.
    pub(crate) fn constant(&mut self, bits: u32, value: u64) -> Id {
        let ty = self.integer(bits);
        let value = if bits >= 64 {
            value
        } else {
            value & ((1 << bits) - 1)
        };
        let words = split(value);
        self.constant_words(ty, &words[..if bits > 32 { 2 } else { 1 }])
    }

    /// The float constant `value` of `bits`, 32 or 64. An `f32` one is `value` rounded to the
    /// nearest, which is exact for a constant of the mid-level IR.
    pub(crate) fn float_constant(&mut self, bits: u32, value: f64) -> Id {
        let ty = self.float(bits);
        if bits == 32 {
            self.constant_words(ty, &[narrowed(value).to_bits()])
        } else {
            self.constant_words(ty, &split(value.to_bits()))
        }
    }

    /// The condition `value`.
    pub(crate) fn condition(&mut self, value: bool) -> Id {
        let opcode = if value {
            Opcode::ConstantTrue
        } else {
            Opcode::ConstantFalse
        };
        let ty = self.bool();
        self.valued(opcode, ty)
    }

    /// The value of type `ty` whose bits are all zero.
    pub(crate) fn null(&mut self, ty: Id) -> Id {
        self.valued(Opcode::ConstantNull, ty)
    }

    /// The constant `opcode`, which takes only its type, declared at its first use.
    fn valued(&mut self, opcode: Opcode, ty: Id) -> Id {
        let key = (opcode, vec![ty.word()]);
        if let Some(&id) = self.declared.get(&key) {
            return id;
        }
        let id = self.id();
        encode(&mut self.declarations, opcode, &[ty.word(), id.word()]);
        self.declared.insert(key, id);
        id
    }

    /// A new global variable holding a `pointee` in `storage`.
    pub(crate) fn global(&mut self, storage: Storage, pointee: Id) -> Id {
        let ty = self.pointer(storage, pointee);
        let id = self.id();
        let operands = [ty.word(), id.word(), storage as u32];
        encode(&mut self.declarations, Opcode::Variable, &operands);
        self.interface.push(id);
        id
    }

    /// Adds a function's words, from its `OpFunction` to its `OpFunctionEnd`.
    pub(crate) fn function(&mut self, words: &[u32]) {
        self.functions.extend_from_slice(words);
    }

    /// Makes `function` an entry point called `name`, run by workgroups of `size` threads.
    pub(crate) fn entry(&mut self, name: &'static str, function: Id, size: u32) {
        self.entries.push((name, function, size));
    }

    /// The finished module.
    pub(crate) fn finish(self) -> Vec<u32> {
        // The header: the version, no registered generator, one more than the largest id, and
        // a word the specification reserves.
        let mut words = vec![MAGIC, VERSION, 0, self.next, 0];
        for capability in &self.capabilities {
            encode(&mut words, Opcode::Capability, &[*capability as u32]);
        }
        let mut import = vec![self.extended.word()];
        import.extend(text_words("GLSL.std.450"));
        encode(&mut words, Opcode::ExtInstImport, &import);
        let model = [operand::PHYSICAL_STORAGE_BUFFER_64, operand::GLSL_450];
        encode(&mut words, Opcode::MemoryModel, &model);
        for (name, function, _) in &self.entries {
            let mut operands = vec![operand::GL_COMPUTE, function.word()];
            operands.extend(text_words(name));
            operands.extend(self.interface.iter().map(|id| id.word()));
            encode(&mut words, Opcode::EntryPoint, &operands);
        }
        for (_, function, size) in &self.entries {
            let size = [function.word(), operand::LOCAL_SIZE, *size, 1, 1];
            encode(&mut words, Opcode::ExecutionMode, &size);
            for &bits in &self.floats {
                for mode in [
                    operand::SIGNED_ZERO_INF_NAN_PRESERVE,
                    operand::ROUNDING_MODE_RTE,
                ] {
                    let mode = [function.word(), mode, bits];
                    encode(&mut words, Opcode::ExecutionMode, &mode);
                }
            }
        }
        words.extend(self.decorations);
        words.extend(self.declarations);
        words.extend(self.functions);
        words
    }
}

/// The low and high words of `value`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "each half is taken on purpose"
)]
fn split(value: u64) -> [u32; 2] {
    [value as u32, (value >> 32) as u32]
}

/// The `f32` that a constant of the mid-level IR holds as the `f64` `value`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "an `f32` constant holds a value an `f32` represents exactly"
)]
pub(crate) fn narrowed(value: f64) -> f32 {
    value as f32
}

/// The operands of a call to `function` of the instruction set `set` with `arguments`.
pub(crate) fn extended_operands(set: Id, function: Extended, arguments: &[Id]) -> Vec<u32> {
    let mut operands = vec![set.word(), function as u32];
    operands.extend(arguments.iter().map(|argument| argument.word()));
    operands
}
