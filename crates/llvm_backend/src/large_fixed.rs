//! `Fixed` arrays with many elements, built in memory.
//!
//! A small `Fixed` array is built with one `insertvalue` for each element, which LLVM keeps in
//! registers. Each of those makes a new value of the whole array, so the work of `clang`, and its
//! memory for constant elements, grows with the square of the length: 2,000 numbers took 17 s in
//! a debug build, and 200,000 more than 13 GB (roadmap 1.9.2167, issue #2708). An array of more
//! than [`REGISTERS`] elements is stored one element at a time instead, and constant ones are
//! read from a [table](crate::constants::Constants::table).
//!
//! A value that holds that many numbers does not travel in registers either: a function takes it
//! as a pointer to the caller's memory, as it takes a struct, and returns it through a pointer to
//! a stack slot of the caller's, its first parameter. LLVM would put it in memory all the same,
//! after taking it apart, in time that grows with the square of its length again. So does a struct,
//! a tuple, an optional or a union of more than [`PARTS`] numbers and pointers. One that the
//! function will own stays where the caller moved it from ([`Function::large_argument`]).

use crate::Unsupported;
use crate::function::{Destination, Function};
use crate::ty::Types;
use mir::Operand;
use types::{Type, TypeKind};

/// The most elements a `Fixed` array is built with as one LLVM value, a 16 by 16 matrix. Up to
/// here `clang` takes less than 0.1 s for one, and what it writes for the array is unchanged.
pub(crate) const REGISTERS: usize = 256;

/// The most numbers and pointers a struct, a tuple, an optional or a union is one LLVM value with. A
/// debug build loads and stores such a value part by part, so a function that moved a struct of 90
/// parts about was twice as long as one that copies its memory, and took `clang` as much longer:
/// the example photo editor built in 11.4 s and builds in 9.7. An optimized build returns a value of
/// more than a few parts through memory anyway.
const PARTS: u64 = 16;

/// The constants LLVM writes for a zero of any number type and for `False`.
const ZEROS: [&str; 4] = ["0", "0x0000000000000000", "false", "zeroinitializer"];

/// A load of a large value just written, which a store right after it takes back to copy the
/// memory instead.
pub(crate) struct LargeLoad {
    /// The value loaded, `%t3`.
    value: String,
    /// Where it was loaded from.
    address: String,
    /// Where the load starts in the function's text.
    start: usize,
    /// Where it ends: the store is right after it when the text still ends here.
    end: usize,
}

impl<'db> Types<'_, 'db> {
    /// Whether a value of `ty` holds more than [`REGISTERS`] numbers, or [`PARTS`] when it is not a
    /// `Fixed` array, so functions take and return it through memory.
    pub(crate) fn large(&self, ty: Type<'db>) -> bool {
        let most = match ty.kind(self.db) {
            TypeKind::Fixed { .. } => REGISTERS as u64,
            _ => PARTS,
        };
        self.numbers(ty) > most
    }

    /// How many numbers and pointers LLVM takes a value of `ty` apart into, near enough: a
    /// union's payload is counted at its alignment, and anything that is not built of other
    /// values here as one.
    fn numbers(&self, ty: Type<'db>) -> u64 {
        match ty.kind(self.db) {
            TypeKind::Fixed { element, shape } => shape
                .lengths()
                .iter()
                .fold(self.numbers(*element), |total, &length| {
                    total.saturating_mul(length)
                }),
            TypeKind::Optional(_) if self.boxed(ty) => 1,
            TypeKind::Optional(value) => self.numbers(*value).saturating_add(1),
            TypeKind::Tuple(_) | TypeKind::Struct(_) | TypeKind::Function { .. } => self
                .fields(ty)
                .into_iter()
                .fold(0, |total, field| total.saturating_add(self.numbers(field))),
            TypeKind::Union(_) => types::layout(self.db, ty, self.declared)
                .map_or(1, |layout| layout.size() / layout.align().max(1)),
            _ => 1,
        }
    }
}

impl<'db> Function<'_, '_, 'db> {
    /// The value of a `Fixed` array of the LLVM type `llvm` with more than [`REGISTERS`] elements,
    /// `operands` in row-major order.
    pub(crate) fn large_fixed(
        &mut self,
        llvm: &str,
        operands: &[Operand<'db>],
    ) -> Result<String, Unsupported> {
        let mut values = Vec::with_capacity(operands.len());
        let mut item = String::new();
        for operand in operands {
            let (value, ty) = self.value(operand)?;
            values.push(value);
            if item.is_empty() {
                item = self.types.value(ty)?;
            }
        }
        if values.iter().all(|value| ZEROS.contains(&value.as_str())) {
            return Ok("zeroinitializer".to_owned());
        }
        if values.iter().all(|value| !value.starts_with('%')) {
            let table = self.constants.table(&item, &values);
            return Ok(self.load_large(llvm, &table));
        }
        let slot = self.slot(llvm);
        for (position, value) in values.iter().enumerate() {
            let at = self.emit(&format!(
                "getelementptr inbounds {item}, ptr {slot}, i64 {position}"
            ));
            self.line(&format!("store {item} {value}, ptr {at}"));
        }
        Ok(self.load_large(llvm, &slot))
    }

    /// The value of a large tuple, struct or optional of the LLVM type `llvm` and the type `ty`,
    /// whose parts are `operands`, each stored in a slot at its position. A present optional's
    /// flag is set after its value.
    pub(crate) fn large_structure(
        &mut self,
        ty: Type<'db>,
        llvm: &str,
        operands: &[Operand<'db>],
    ) -> Result<String, Unsupported> {
        let slot = self.slot(llvm);
        for (position, operand) in operands.iter().enumerate() {
            let at = self.emit(&format!(
                "getelementptr inbounds {llvm}, ptr {slot}, i32 0, i32 {position}"
            ));
            // A function held in a tuple has no value to store (decision 0095).
            let Some((value, item)) = self.operand(operand)? else {
                continue;
            };
            let item_llvm = self.types.value(item)?;
            self.store(&Destination::Address(at), (item, &item_llvm), &value)?;
        }
        if matches!(ty.kind(self.types.db), TypeKind::Optional(_)) {
            let flag = self.emit(&format!(
                "getelementptr inbounds {llvm}, ptr {slot}, i32 0, i32 1"
            ));
            self.line(&format!("store i1 true, ptr {flag}"));
        }
        Ok(self.load_large(llvm, &slot))
    }

    /// Loads the large value of the LLVM type `llvm` at `address`.
    pub(crate) fn load_large(&mut self, llvm: &str, address: &str) -> String {
        let start = self.code.len();
        let value = self.emit(&format!("load {llvm}, ptr {address}"));
        self.large_load = Some(LargeLoad {
            value: value.clone(),
            address: address.to_owned(),
            start,
            end: self.code.len(),
        });
        value
    }

    /// Writes the large value `value`, of type `ty`, to `address` with one instruction: a copy of
    /// the memory it was just loaded from, in place of the load, or a fill with zeros. `false`,
    /// with nothing written, for a value that is not large or comes from elsewhere, which the
    /// caller stores.
    ///
    /// Nothing is written between the load and the store, so the memory still holds the value.
    /// The two places are the same or apart: no value holds itself.
    pub(crate) fn store_large(
        &mut self,
        address: &str,
        ty: Type<'db>,
        value: &str,
    ) -> Result<bool, Unsupported> {
        if !self.types.large(ty) {
            return Ok(false);
        }
        let end = self.code.len();
        let instruction = if value == "zeroinitializer" {
            self.declare(
                "llvm.memset.p0.i64",
                "declare void @llvm.memset.p0.i64(ptr, i8, i64, i1)",
            );
            let size = self.large_size(ty)?;
            format!("call void @llvm.memset.p0.i64(ptr {address}, i8 0, i64 {size}, i1 false)")
        } else {
            let from = |load: &LargeLoad| load.value == value && load.end == end;
            let Some(load) = self.large_load.take().filter(from) else {
                return Ok(false);
            };
            self.code.truncate(load.start);
            self.large_copy(address, &load.address, ty)?
        };
        self.line(&instruction);
        Ok(true)
    }

    /// Where to read the large value `value`, of type `ty`, which nothing but the caller uses:
    /// the memory it was just loaded from, in place of the load, or a slot it is stored in.
    /// `None` for a value that is not large. For a caller that writes only to new memory before
    /// it copies the value there with [`Self::store_from`].
    pub(crate) fn large_address(
        &mut self,
        value: &str,
        ty: Type<'db>,
    ) -> Result<Option<String>, Unsupported> {
        if !self.types.large(ty) {
            return Ok(None);
        }
        let end = self.code.len();
        let from = |load: &LargeLoad| load.value == value && load.end == end;
        if let Some(load) = self.large_load.take().filter(from) {
            self.code.truncate(load.start);
            return Ok(Some(load.address));
        }
        let llvm = self.types.value(ty)?;
        let slot = self.slot(&llvm);
        self.store_from(&slot, (ty, &llvm), value, None)?;
        Ok(Some(slot))
    }

    /// The same for a caller that may change the memory the value came from before it copies the
    /// value: always a slot.
    pub(crate) fn large_copied(
        &mut self,
        value: &str,
        ty: Type<'db>,
    ) -> Result<Option<String>, Unsupported> {
        if !self.types.large(ty) {
            return Ok(None);
        }
        let llvm = self.types.value(ty)?;
        let slot = self.slot(&llvm);
        self.store_from(&slot, (ty, &llvm), value, None)?;
        Ok(Some(slot))
    }

    /// The memory in which a function takes the large value `value`, of type `ty`, that it will own:
    /// where the value was just loaded from when it is `moved` away from there, since nothing reads
    /// that place before it is assigned again, and a slot with a copy otherwise. `None` for a value
    /// that is not large.
    pub(crate) fn large_argument(
        &mut self,
        value: &str,
        ty: Type<'db>,
        moved: bool,
    ) -> Result<Option<String>, Unsupported> {
        let end = self.code.len();
        let whole = |load: &LargeLoad| load.value == value && load.end == end;
        if moved && self.large_load.as_ref().is_some_and(whole) {
            return self.large_address(value, ty);
        }
        let slot = self.large_copied(value, ty)?;
        if let Some(slot) = &slot {
            self.zero_padding(slot, ty)?;
        }
        Ok(slot)
    }

    /// Writes `value`, of type `ty` and LLVM type `llvm`, to `address`: a copy of the memory at
    /// `from`, where [`Self::large_address`] or [`Self::large_copied`] gave one. The padding is
    /// left to the caller.
    pub(crate) fn store_from(
        &mut self,
        address: &str,
        (ty, llvm): (Type<'db>, &str),
        value: &str,
        from: Option<&str>,
    ) -> Result<(), Unsupported> {
        if let Some(from) = from {
            let copy = self.large_copy(address, from, ty)?;
            self.line(&copy);
        } else if !self.store_large(address, ty, value)? {
            self.line(&format!("store {llvm} {value}, ptr {address}"));
        }
        Ok(())
    }

    /// Part `position`, of type `part`, of the tuple, struct or optional `value` of the LLVM type
    /// `llvm`: read from the memory at `from`, where [`Self::large_address`] gave one.
    pub(crate) fn held_part(
        &mut self,
        (value, llvm): (&str, &str),
        from: Option<&str>,
        position: usize,
        part: Type<'db>,
    ) -> Result<String, Unsupported> {
        let Some(from) = from else {
            return Ok(self.emit(&format!("extractvalue {llvm} {value}, {position}")));
        };
        let at = self.emit(&format!(
            "getelementptr inbounds {llvm}, ptr {from}, i32 0, i32 {position}"
        ));
        let value = self.load(&at, part)?;
        Ok(value.unwrap_or_else(|| "zeroinitializer".to_owned()))
    }

    /// The instruction that copies a large value of type `ty` from `from` to `to`.
    pub(crate) fn large_copy(
        &mut self,
        to: &str,
        from: &str,
        ty: Type<'db>,
    ) -> Result<String, Unsupported> {
        self.declare(
            "llvm.memcpy.p0.p0.i64",
            "declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)",
        );
        let size = self.large_size(ty)?;
        Ok(format!(
            "call void @llvm.memcpy.p0.p0.i64(ptr {to}, ptr {from}, i64 {size}, i1 false)"
        ))
    }

    /// The bytes a value of type `ty` takes.
    fn large_size(&self, ty: Type<'db>) -> Result<u64, Unsupported> {
        types::layout(self.types.db, ty, self.types.declared)
            .map(types::Layout::size)
            .map_err(|_| self.types.unsupported(ty))
    }
}
