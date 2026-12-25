//! Views: the header of a slice, transpose or reshape of an array, built where a place takes a
//! [`Slice`](mir::Projection::Slice), [`Transpose`](mir::Projection::Transpose) or
//! [`Reshape`](mir::Projection::Reshape) step.
//!
//! A view is an `Array` header, `{ ptr, [rank x i64], [rank x i64] }`, that points into another
//! array's elements and owns none of them. A slice moves the pointer and keeps some of the
//! base's dimensions: for each dimension of the base, an index `i` moves
//! the data pointer by `i * stride` and drops the dimension; a range moves it by
//! `start * stride` and keeps the dimension with the range's length and `stride * step` as its
//! stride; a new axis, `None` in the subscript, adds a dimension of length 1 and stride 0 and
//! uses up no dimension of the base. A transpose, `a.T` or `c.transpose(1, 2, 0)`, puts the
//! lengths and the strides in another order; a reshape, of a base in row-major order, takes new
//! lengths and their row-major strides (decision 0074). The base may be an `Array`, whose
//! pointer, lengths and strides are read from its header, or a `Fixed`, whose elements are in
//! place in row-major order, so its lengths and strides are constants.
//!
//! A slice of a `DeviceArray` is the same with the header the `device` module describes: it keeps
//! the runtime's handle of the memory and moves the address on the device, in bytes. Only a
//! `DeviceArray` that owns its memory is ever dropped, so the handle has one owner still.
//!
//! The header goes in a stack slot of its own that the entry block makes, so building a view
//! inside a loop does not grow the stack; LLVM keeps its fields in registers once it sees the
//! slot is only stored and loaded.

use crate::Unsupported;
use crate::function::Function;
use mir::{Local, Operand, SliceIndex};
use std::fmt::Write as _;
use types::{Type, TypeKind};

/// Where the elements of an array or a view start, as operands.
enum Start {
    /// In the host's memory, at this pointer.
    Host(String),
    /// On a device: the runtime's handle of the memory, and the address there.
    Device(String, String),
}

impl<'db> Function<'_, '_, 'db> {
    /// The address of the header of the view `dimensions` of the array of type `ty` at
    /// `address`, built in a new stack slot, and the view's type: an `Array`, or a
    /// `DeviceArray` for a view of one, of the base's element type with one dimension per range.
    ///
    /// Cost: a multiply and an add per dimension, and a store of the header.
    pub(crate) fn view(
        &mut self,
        address: &str,
        ty: Type<'db>,
        dimensions: &[SliceIndex],
    ) -> Result<(String, Type<'db>), Unsupported> {
        let (element, data, _, strides) = self.base(address, ty, false)?;
        if strides.len() != dimensions.iter().filter(|entry| entry.of_base()).count() {
            return Err(Unsupported::new(
                "a slice with the wrong number of dimensions",
            ));
        }
        let mut offset = "0".to_owned();
        let (mut lengths, mut steps) = (Vec::new(), Vec::new());
        let mut strides = strides.iter();
        for dimension in dimensions {
            // A new axis: length 1 and stride 0, using up no dimension of the base.
            if !dimension.of_base() {
                lengths.push("1".to_owned());
                steps.push("0".to_owned());
                continue;
            }
            // As many base dimensions as strides, checked above.
            let Some(stride) = strides.next() else {
                break;
            };
            let first = match dimension {
                SliceIndex::Index(index) => self.index(*index)?,
                SliceIndex::Range {
                    start,
                    length,
                    step,
                } => {
                    lengths.push(self.index(*length)?);
                    let step = self.index(*step)?;
                    steps.push(self.emit(&format!("mul i64 {step}, {stride}")));
                    self.index(*start)?
                }
                SliceIndex::NewAxis => continue,
            };
            let moved = self.emit(&format!("mul i64 {first}, {stride}"));
            offset = if offset == "0" {
                moved
            } else {
                self.emit(&format!("add i64 {offset}, {moved}"))
            };
        }
        let llvm = self.types.value(element)?;
        let start = match data {
            // Not `inbounds`: an empty view may start one past the end, or before a reversed one.
            Start::Host(data) => {
                Start::Host(self.emit(&format!("getelementptr {llvm}, ptr {data}, i64 {offset}")))
            }
            Start::Device(handle, first) => {
                let size = self.element_size(element)?;
                let bytes = self.emit(&format!("mul i64 {offset}, {size}"));
                Start::Device(handle, self.emit(&format!("add i64 {first}, {bytes}")))
            }
        };
        self.header(element, &start, &lengths, &steps)
    }

    /// The address of the header of `a.T` or `c.transpose(1, 2, 0)`, the array of type `ty` at
    /// `address` with its dimensions in `order`, and its type: the base's lengths and strides
    /// in that order, over the same elements.
    ///
    /// Cost: a store of the header; nothing is copied.
    pub(crate) fn transpose(
        &mut self,
        address: &str,
        ty: Type<'db>,
        order: &[u32],
    ) -> Result<(String, Type<'db>), Unsupported> {
        let (element, data, lengths, strides) = self.base(address, ty, true)?;
        let mut named = order.to_vec();
        named.sort_unstable();
        if !named.into_iter().eq((0..).take(lengths.len())) {
            return Err(Unsupported::new(
                "a transpose that does not name each dimension once",
            ));
        }
        let ordered = |of_base: &[String]| -> Vec<String> {
            order
                .iter()
                .filter_map(|&dimension| of_base.get(dimension as usize).cloned())
                .collect()
        };
        let (lengths, strides) = (ordered(&lengths), ordered(&strides));
        self.header(element, &data, &lengths, &strides)
    }

    /// The address of the header of `a.reshape(...)`, the array of type `ty` at `address` read
    /// with the lengths in the locals `lengths`, and its type. The base's elements lie in
    /// row-major order, which lowering guarantees, so each stride is the product of the
    /// lengths after it.
    ///
    /// Cost: a multiply per dimension and a store of the header; nothing is copied.
    pub(crate) fn reshape(
        &mut self,
        address: &str,
        ty: Type<'db>,
        lengths: &[Local],
    ) -> Result<(String, Type<'db>), Unsupported> {
        let (element, data, _, _) = self.base(address, ty, false)?;
        let lengths = lengths
            .iter()
            .map(|&length| self.index(length))
            .collect::<Result<Vec<_>, _>>()?;
        let strides = self.strides_of(&lengths);
        self.header(element, &data, &lengths, &strides)
    }

    /// The header of an owned array read in a new shape, a [`Reshaped`](mir::Rvalue::Reshaped)
    /// value of type `ty`: the memory of the first of `operands`, an array that this moves, with
    /// the lengths that follow it and their row-major strides. The new header owns the memory.
    ///
    /// Cost: a multiply per dimension; nothing is allocated or copied.
    pub(crate) fn reshaped(
        &mut self,
        ty: Type<'db>,
        operands: &[Operand<'db>],
    ) -> Result<String, Unsupported> {
        let (_, rank) = self.array(ty)?;
        let Some((array, lengths)) = operands.split_first() else {
            return Err(Unsupported::new("a reshape of no array"));
        };
        if lengths.len() != rank as usize {
            return Err(Unsupported::new(
                "a reshape with the wrong number of lengths",
            ));
        }
        let (array, from) = self.value(array)?;
        self.array(from)?;
        let from = self.types.value(from)?;
        let header = self.types.value(ty)?;
        let data = self.emit(&format!("extractvalue {from} {array}, 0"));
        let lengths = lengths
            .iter()
            .map(|length| self.value(length).map(|(value, _)| value))
            .collect::<Result<Vec<_>, _>>()?;
        let strides = self.strides_of(&lengths);
        let mut value = self.emit(&format!("insertvalue {header} poison, ptr {data}, 0"));
        for (part, values) in [(1, &lengths), (2, &strides)] {
            for (dimension, item) in values.iter().enumerate() {
                value = self.emit(&format!(
                    "insertvalue {header} {value}, i64 {item}, {part}, {dimension}"
                ));
            }
        }
        Ok(value)
    }

    /// The row-major strides of `lengths`, whose product is known to fit: each is the product of
    /// the lengths after it.
    fn strides_of(&mut self, lengths: &[String]) -> Vec<String> {
        let mut strides = vec!["1".to_owned(); lengths.len()];
        for dimension in (0..lengths.len().saturating_sub(1)).rev() {
            strides[dimension] = self.emit(&format!(
                "mul i64 {}, {}",
                strides[dimension + 1],
                lengths[dimension + 1]
            ));
        }
        strides
    }

    /// The base of a view of the array of type `ty` at `address`: its element type, where its
    /// elements start, and its lengths, when `lengths` asks for them, and strides, in elements, as
    /// operands. An `Array`'s are read from its header; a `Fixed`'s elements are in place in
    /// row-major order, so its lengths and strides are constants.
    fn base(
        &mut self,
        address: &str,
        ty: Type<'db>,
        lengths: bool,
    ) -> Result<(Type<'db>, Start, Vec<String>, Vec<String>), Unsupported> {
        match ty.kind(self.types.db) {
            TypeKind::Fixed { element, shape } => {
                // Row-major: each stride is the product of the lengths after it.
                let mut strides = vec![1_u64; shape.rank()];
                for dimension in (0..shape.rank().saturating_sub(1)).rev() {
                    strides[dimension] = strides[dimension + 1] * shape.lengths()[dimension + 1];
                }
                let lengths = shape.lengths().iter().map(ToString::to_string).collect();
                let strides = strides.iter().map(ToString::to_string).collect();
                let start = Start::Host(address.to_owned());
                Ok((*element, start, lengths, strides))
            }
            &TypeKind::Array { element, rank } | &TypeKind::DeviceArray { element, rank } => {
                let header = self.types.value(ty)?;
                let data = self.emit(&format!("load ptr, ptr {address}"));
                let (start, first) = if matches!(ty.kind(self.types.db), TypeKind::Array { .. }) {
                    (Start::Host(data), 1)
                } else {
                    let field = self.emit(&format!(
                        "getelementptr inbounds {header}, ptr {address}, i32 0, i32 1"
                    ));
                    let place = self.emit(&format!("load i64, ptr {field}"));
                    (Start::Device(data, place), crate::device::LENGTHS)
                };
                let parts = if lengths {
                    first..first + 2
                } else {
                    first + 1..first + 2
                };
                let (mut lengths, mut strides) = (Vec::new(), Vec::new());
                for dimension in 0..rank {
                    for part in parts.clone() {
                        let values = if part == first {
                            &mut lengths
                        } else {
                            &mut strides
                        };
                        let field = self.emit(&format!(
                            "getelementptr inbounds {header}, ptr {address}, i32 0, i32 {part}, i32 {dimension}"
                        ));
                        values.push(self.emit(&format!("load i64, ptr {field}")));
                    }
                }
                Ok((element, start, lengths, strides))
            }
            _ => Err(self.types.unsupported(ty)),
        }
    }

    /// Stores the header of a view of `element`s that starts at `start`, with `lengths` and
    /// `strides` as operands, in a new stack slot, and returns the slot and the view's type.
    fn header(
        &mut self,
        element: Type<'db>,
        start: &Start,
        lengths: &[String],
        strides: &[String],
    ) -> Result<(String, Type<'db>), Unsupported> {
        let rank = u32::try_from(lengths.len())
            .map_err(|_| Unsupported::new("a view with too many dimensions"))?;
        let (kind, data, first) = match start {
            Start::Host(data) => (TypeKind::Array { element, rank }, data, 1),
            Start::Device(handle, _) => {
                let kind = TypeKind::DeviceArray { element, rank };
                (kind, handle, crate::device::LENGTHS)
            }
        };
        let view = Type::new(self.types.db, kind);
        let header = self.types.value(view)?;
        let mut value = self.emit(&format!("insertvalue {header} poison, ptr {data}, 0"));
        if let Start::Device(_, address) = start {
            value = self.emit(&format!("insertvalue {header} {value}, i64 {address}, 1"));
        }
        for (part, values) in [(first, lengths), (first + 1, strides)] {
            for (dimension, item) in values.iter().enumerate() {
                value = self.emit(&format!(
                    "insertvalue {header} {value}, i64 {item}, {part}, {dimension}"
                ));
            }
        }
        let slot = self.fresh();
        let _ = writeln!(self.slots, "  {slot} = alloca {header}");
        self.line(&format!("store {header} {value}, ptr {slot}"));
        Ok((slot, view))
    }
}
