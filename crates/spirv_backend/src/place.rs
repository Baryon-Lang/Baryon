//! Places: the variables and the device memory a kernel reads and writes.

use crate::Unsupported;
use crate::function::Function;
use crate::kernel::Pushed;
use crate::module::Id;
use crate::opcode::{Opcode, Storage};
use crate::ty::{Form, Number, header};
use mir::{Local, Place, Projection};
use types::{Layout, Type};

/// Where a place is.
#[derive(Clone, Copy)]
enum Location {
    /// In a variable, reached by this pointer.
    Variable(Id),
    /// In device memory, at this address.
    Memory(Id),
    /// Nowhere: its type holds nothing.
    Nowhere,
}

impl<'db> Function<'_, '_, 'db> {
    /// The type of the value at `place`.
    pub(crate) fn place_type(&self, place: &Place) -> Result<Type<'db>, Unsupported> {
        let mut ty = self.local_type(place.local);
        for projection in &place.projections {
            ty = self.step_type(ty, projection)?;
        }
        Ok(ty)
    }

    /// The type one step into a value of type `ty`.
    fn step_type(&self, ty: Type<'db>, projection: &Projection) -> Result<Type<'db>, Unsupported> {
        match (projection, self.kernel.form(ty)?) {
            (Projection::Field(field), Form::Record(fields)) => fields
                .get(*field as usize)
                .copied()
                .ok_or_else(|| self.kernel.no_type(ty)),
            (Projection::Index(_), Form::Fixed { element, .. } | Form::Handle { element, .. }) => {
                Ok(element)
            }
            (Projection::Slice(_) | Projection::Transpose(_) | Projection::Reshape(_), _) => {
                Err(Unsupported::new("a view of an array"))
            }
            _ => Err(self.kernel.no_type(ty)),
        }
    }

    /// Where `place` is.
    fn locate(&mut self, place: &Place) -> Result<Location, Unsupported> {
        let mut ty = self.local_type(place.local);
        let mut location = match self.locals[place.local.index()] {
            Some(variable) => Location::Variable(variable),
            None => match self.tables.get(&place.local) {
                Some(&start) => {
                    let arguments = self.pushed(Pushed::Arguments);
                    Location::Memory(self.offset(arguments, start))
                }
                None => Location::Nowhere,
            },
        };
        for projection in &place.projections {
            let inner = self.step_type(ty, projection)?;
            location = match projection {
                Projection::Field(field) => self.field(location, ty, *field, inner)?,
                Projection::Index(indices) => self.element(location, ty, indices, inner)?,
                _ => return Err(self.kernel.no_type(ty)),
            };
            ty = inner;
        }
        Ok(location)
    }

    /// Where field `field`, of type `inner`, of the record of type `ty` at `location` is.
    fn field(
        &mut self,
        location: Location,
        ty: Type<'db>,
        field: u32,
        inner: Type<'db>,
    ) -> Result<Location, Unsupported> {
        Ok(match location {
            Location::Variable(pointer) => {
                let index = self.kernel.module.constant(32, u64::from(field));
                Location::Variable(self.part(pointer, index, inner)?)
            }
            Location::Memory(address) => {
                let Form::Record(fields) = self.kernel.form(ty)? else {
                    return Err(self.kernel.no_type(ty));
                };
                let layouts = fields
                    .into_iter()
                    .map(|field| self.kernel.layout(field))
                    .collect::<Result<Vec<_>, _>>()?;
                let offset = Layout::record(layouts)
                    .and_then(|record| record.offsets().get(field as usize).copied())
                    .ok_or_else(|| self.kernel.no_type(ty))?;
                Location::Memory(self.offset(address, offset))
            }
            Location::Nowhere => Location::Nowhere,
        })
    }

    /// Where the element at `indices`, of type `inner`, of the array of type `ty` at `location`
    /// is. The indices are in bounds: the body checked them first.
    fn element(
        &mut self,
        location: Location,
        ty: Type<'db>,
        indices: &[Local],
        inner: Type<'db>,
    ) -> Result<Location, Unsupported> {
        let word = self.kernel.module.integer(64);
        let size = self.kernel.layout(inner)?.size();
        match (self.kernel.form(ty)?, location) {
            (Form::Fixed { lengths, .. }, _) => {
                let mut position = self.kernel.module.constant(64, 0);
                for (&index, &length) in indices.iter().zip(&lengths) {
                    let length = self.kernel.module.constant(64, length);
                    let index = self.index(index)?;
                    let row = self.emit(Opcode::IMul, word, &[position, length]);
                    position = self.emit(Opcode::IAdd, word, &[row, index]);
                }
                match location {
                    Location::Variable(pointer) => {
                        Ok(Location::Variable(self.part(pointer, position, inner)?))
                    }
                    Location::Memory(address) => {
                        let size = self.kernel.module.constant(64, size);
                        let offset = self.emit(Opcode::IMul, word, &[position, size]);
                        let address = self.emit(Opcode::IAdd, word, &[address, offset]);
                        Ok(Location::Memory(address))
                    }
                    Location::Nowhere => Ok(Location::Nowhere),
                }
            }
            (Form::Handle { rank, .. }, Location::Variable(handle)) => {
                let mut address = self.handle_word(handle, header::ADDRESS);
                let size = self.kernel.module.constant(64, size);
                for (dimension, &index) in (0..).zip(indices) {
                    let stride = self.handle_word(handle, header::stride(rank, dimension));
                    let index = self.index(index)?;
                    let elements = self.emit(Opcode::IMul, word, &[index, stride]);
                    let bytes = self.emit(Opcode::IMul, word, &[elements, size]);
                    address = self.emit(Opcode::IAdd, word, &[address, bytes]);
                }
                Ok(Location::Memory(address))
            }
            _ => Err(self.kernel.no_type(ty)),
        }
    }

    /// The pointer to part `index`, of type `inner`, of the record or array at `pointer`.
    fn part(&mut self, pointer: Id, index: Id, inner: Type<'db>) -> Result<Id, Unsupported> {
        let held = self.kernel.held(inner)?;
        let ty = self.kernel.module.pointer(Storage::Function, held);
        Ok(self.emit(Opcode::AccessChain, ty, &[pointer, index]))
    }

    /// Word `position` of the device array's handle in the variable `handle`.
    fn handle_word(&mut self, handle: Id, position: u32) -> Id {
        let word = self.kernel.module.integer(64);
        let ty = self.kernel.module.pointer(Storage::Function, word);
        let position = self.kernel.module.constant(32, u64::from(position));
        let pointer = self.emit(Opcode::AccessChain, ty, &[handle, position]);
        self.emit(Opcode::Load, word, &[pointer])
    }

    /// The index in `local` as 64 bits.
    fn index(&mut self, local: Local) -> Result<Id, Unsupported> {
        let ty = self.local_type(local);
        let value = self
            .read(&Place::from(local))?
            .ok_or_else(|| self.kernel.no_type(ty))?;
        let word = self.kernel.module.integer(64);
        match self.kernel.number(ty)? {
            Number::Integer { bits: 64, .. } => Ok(value),
            Number::Integer { signed: true, .. } => Ok(self.emit(Opcode::SConvert, word, &[value])),
            Number::Integer { signed: false, .. } => {
                Ok(self.emit(Opcode::UConvert, word, &[value]))
            }
            Number::Bool | Number::Float(_) => Err(self.kernel.no_type(ty)),
        }
    }

    /// The value at `place`; `None` when its type holds nothing.
    pub(crate) fn read(&mut self, place: &Place) -> Result<Option<Id>, Unsupported> {
        let ty = self.place_type(place)?;
        match self.locate(place)? {
            Location::Variable(pointer) => {
                let held = self.kernel.held(ty)?;
                Ok(Some(self.emit(Opcode::Load, held, &[pointer])))
            }
            Location::Memory(address) => self.load(address, ty),
            Location::Nowhere => Ok(None),
        }
    }

    /// Stores `value` at `place`.
    pub(crate) fn write(&mut self, place: &Place, value: Id) -> Result<(), Unsupported> {
        let ty = self.place_type(place)?;
        match self.locate(place)? {
            Location::Variable(pointer) => {
                self.code
                    .act(Opcode::Store, &[pointer.word(), value.word()]);
                Ok(())
            }
            Location::Memory(address) => self.store(address, value, ty),
            Location::Nowhere => Ok(()),
        }
    }

    /// The length of `dimension` of the array at `place`.
    pub(crate) fn length(&mut self, place: &Place, dimension: u32) -> Result<Id, Unsupported> {
        let ty = self.place_type(place)?;
        match (self.kernel.form(ty)?, self.locate(place)?) {
            (Form::Fixed { lengths, .. }, _) => {
                let length = lengths.get(dimension as usize).copied().unwrap_or(0);
                Ok(self.kernel.module.constant(64, length))
            }
            (Form::Handle { .. }, Location::Variable(handle)) => {
                Ok(self.handle_word(handle, header::length(dimension)))
            }
            _ => Err(self.kernel.no_type(ty)),
        }
    }

    /// The stride of `dimension` of the device array at `place`, in elements.
    pub(crate) fn stride(&mut self, place: &Place, dimension: u32) -> Result<Id, Unsupported> {
        let ty = self.place_type(place)?;
        match (self.kernel.form(ty)?, self.locate(place)?) {
            (Form::Handle { rank, .. }, Location::Variable(handle)) => {
                Ok(self.handle_word(handle, header::stride(rank, dimension)))
            }
            _ => Err(self.kernel.no_type(ty)),
        }
    }

    /// The variable a whole `place` is, when it is one: a pointer a call can pass on.
    pub(crate) fn whole_variable(&self, place: &Place) -> Option<Id> {
        if !place.projections.is_empty() {
            return None;
        }
        self.locals[place.local.index()]
    }
}
