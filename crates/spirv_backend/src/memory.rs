//! Reading and writing device memory by address.
//!
//! A kernel reaches memory through 64-bit addresses, so an array may be larger than Vulkan's
//! limit on a storage buffer, and only one number at a time, each through a pointer to that
//! number's own type. A record or `Fixed` array is read and written number by number at the
//! offsets `types::layout` gives, so no SPIR-V type has to repeat the host's layout.

use crate::Unsupported;
use crate::code::Code;
use crate::function::{Function, Writer};
use crate::module::Id;
use crate::opcode::{Capability, Opcode, Storage, operand};
use crate::ty::{Form, Number, header};
use types::{Layout, Type};

/// One part of a value in memory: its type and its byte offset.
type Part<'db> = (Type<'db>, u64);

impl<'db> Function<'_, '_, 'db> {
    /// `address` plus `offset` bytes.
    pub(crate) fn offset(&mut self, address: Id, offset: u64) -> Id {
        if offset == 0 {
            return address;
        }
        let word = self.kernel.module.integer(64);
        let offset = self.kernel.module.constant(64, offset);
        self.emit(Opcode::IAdd, word, &[address, offset])
    }

    /// The parts of a record of `fields`, or of a `Fixed` array of `element`s.
    fn parts(&self, form: &Form<'db>) -> Result<Vec<Part<'db>>, Unsupported> {
        match form {
            Form::Record(fields) => {
                let layouts = fields
                    .iter()
                    .map(|&field| self.kernel.layout(field))
                    .collect::<Result<Vec<_>, _>>()?;
                let record = Layout::record(layouts)
                    .ok_or_else(|| Unsupported::new("a value larger than memory"))?;
                Ok(fields
                    .iter()
                    .copied()
                    .zip(record.offsets().iter().copied())
                    .collect())
            }
            Form::Fixed { element, lengths } => {
                let size = self.kernel.layout(*element)?.size();
                let count: u64 = lengths.iter().product();
                Ok((0..count).map(|index| (*element, index * size)).collect())
            }
            Form::Nothing | Form::Number(_) | Form::Handle { .. } => Ok(Vec::new()),
        }
    }

    /// The number stored at `address`.
    pub(crate) fn load_number(&mut self, address: Id, number: Number) -> Id {
        load_number(self.kernel, &mut self.code, address, number)
    }

    /// Stores the number `value` at `address`.
    pub(crate) fn store_number(&mut self, address: Id, value: Id, number: Number) {
        store_number(self.kernel, &mut self.code, address, value, number);
    }

    /// The value of type `ty` stored at `address`; `None` for a type that holds nothing.
    pub(crate) fn load(&mut self, address: Id, ty: Type<'db>) -> Result<Option<Id>, Unsupported> {
        let form = self.kernel.form(ty)?;
        let mut parts = Vec::new();
        match form {
            Form::Nothing => return Ok(None),
            Form::Number(number) => return Ok(Some(self.load_number(address, number))),
            Form::Handle { rank, .. } => {
                let word = Number::Integer {
                    bits: 64,
                    signed: false,
                };
                for index in 0..header::words(rank) {
                    let address = self.offset(address, u64::from(index) * 8);
                    parts.push(self.load_number(address, word));
                }
            }
            Form::Record(_) | Form::Fixed { .. } => {
                for (part, offset) in self.parts(&form)? {
                    if self.kernel.form(part).is_err() {
                        parts.push(self.kernel.stand_in());
                        continue;
                    }
                    let address = self.offset(address, offset);
                    parts.extend(self.load(address, part)?);
                }
            }
        }
        let held = self.kernel.held(ty)?;
        Ok(Some(self.emit(Opcode::CompositeConstruct, held, &parts)))
    }

    /// Stores `value`, of type `ty`, at `address`. A handle is never stored: a kernel holds
    /// device arrays only in its arguments.
    pub(crate) fn store(
        &mut self,
        address: Id,
        value: Id,
        ty: Type<'db>,
    ) -> Result<(), Unsupported> {
        let form = self.kernel.form(ty)?;
        match form {
            Form::Nothing => {}
            Form::Number(number) => self.store_number(address, value, number),
            Form::Handle { .. } => return Err(self.kernel.no_type(ty)),
            Form::Record(_) | Form::Fixed { .. } => {
                for (index, (part, offset)) in (0..).zip(self.parts(&form)?) {
                    let held = self.kernel.held(part)?;
                    let value = self
                        .code
                        .extract(&mut self.kernel.module, held, value, index);
                    let address = self.offset(address, offset);
                    self.store(address, value, part)?;
                }
            }
        }
        Ok(())
    }
}

/// The pointer to the number at `address`, with the type it is stored as and its size in bytes.
/// A `bool` is stored as a byte.
fn pointer(
    writer: &mut Writer<'_, '_>,
    code: &mut Code,
    address: Id,
    number: Number,
) -> (Id, Id, u32) {
    let bits = match number {
        Number::Bool => 8,
        Number::Integer { bits, .. } | Number::Float(bits) => bits,
    };
    match bits {
        8 => writer.module.require(Capability::StorageBuffer8BitAccess),
        16 => writer.module.require(Capability::StorageBuffer16BitAccess),
        _ => {}
    }
    let stored = match number {
        Number::Bool => writer.module.integer(8),
        _ => writer.scalar(number),
    };
    let pointer = writer
        .module
        .pointer(Storage::PhysicalStorageBuffer, stored);
    let pointer = code.emit(
        &mut writer.module,
        Opcode::ConvertUToPtr,
        pointer,
        &[address],
    );
    (pointer, stored, bits / 8)
}

/// Writes into `code` the load of the number stored at `address`.
fn load_number(writer: &mut Writer<'_, '_>, code: &mut Code, address: Id, number: Number) -> Id {
    let (pointer, stored, bytes) = pointer(writer, code, address, number);
    let operands = [pointer.word(), operand::ALIGNED, bytes];
    let value = code.emit_words(&mut writer.module, Opcode::Load, stored, &operands);
    if number != Number::Bool {
        return value;
    }
    let zero = writer.module.constant(8, 0);
    let condition = writer.module.bool();
    code.emit(
        &mut writer.module,
        Opcode::INotEqual,
        condition,
        &[value, zero],
    )
}

/// Writes into `code` the store of the number `value` at `address`.
pub(crate) fn store_number(
    writer: &mut Writer<'_, '_>,
    code: &mut Code,
    address: Id,
    value: Id,
    number: Number,
) {
    let (pointer, stored, bytes) = pointer(writer, code, address, number);
    let value = if number == Number::Bool {
        let one = writer.module.constant(8, 1);
        let zero = writer.module.constant(8, 0);
        code.emit(
            &mut writer.module,
            Opcode::Select,
            stored,
            &[value, one, zero],
        )
    } else {
        value
    };
    code.act(
        Opcode::Store,
        &[pointer.word(), value.word(), operand::ALIGNED, bytes],
    );
}
