//! Struct padding set to zero in a new array (roadmap 1.9.856): the bytes alignment leaves
//! between a struct's fields, and after the last, belong to no field, so no store sets them.
//! A new array of such structs would hold whatever memory held before in those bytes, and
//! `a.tobytes()` and `a.tofile(path)`, which give every byte of every element, would expose
//! it. So a new array whose element type has padding starts as zeros, and each store of a
//! value with padding sets its padding bytes to zero again afterwards, as `NumPy` writes a new
//! structured array's padding. The second step is needed because LLVM leaves the padding of a
//! whole-struct store undefined, and an optimized build may let that store clobber the zeros
//! (roadmap 1.9.1037, Neon's issue #1434). Bytes read in, by `Array.frombuffer` or
//! `Array.fromfile`, keep their padding bytes as read, as `NumPy` keeps them. An element type
//! with no padding, a number or a struct whose fields fill it, is left uninitialized as before.
//!
//! Cost: one `llvm.memset` over a new array of padded elements, and a store of zeros for each
//! padding gap at each store of a padded value, a few bytes that LLVM writes as one or two
//! instructions; none for a type without padding.

use crate::Unsupported;
use crate::function::Function;
use types::{Declared, Layout, Type, TypeKind};

/// The declaration of the fill that sets padding to zero.
const MEMSET: &str = "declare void @llvm.memset.p0.i64(ptr, i8, i64, i1)";

impl<'db> Function<'_, '_, 'db> {
    /// Adds to `ranges` the start and length, in bytes, of every gap no field covers in a value
    /// of type `ty` that starts `offset` bytes into an element: between and after a struct's
    /// fields, inside each field, and inside each element of a `Fixed` array.
    fn padding_ranges(
        &self,
        ty: Type<'db>,
        offset: u64,
        ranges: &mut Vec<(u64, u64)>,
    ) -> Result<(), Unsupported> {
        let layout = |ty: Type<'db>| {
            types::layout(self.types.db, ty, self.types.declared)
                .map_err(|_| self.types.unsupported(ty))
        };
        match ty.kind(self.types.db) {
            TypeKind::Fixed { element, shape } => {
                let size = layout(*element)?.size();
                for index in 0..shape.elements() {
                    self.padding_ranges(*element, offset + index * size, ranges)?;
                }
            }
            TypeKind::Struct(nominal) => {
                let Declared::Struct(fields) = (self.types.declared)(nominal) else {
                    return Ok(());
                };
                let layouts = fields
                    .iter()
                    .map(|&field| layout(field))
                    .collect::<Result<Vec<_>, _>>()?;
                let record = Layout::record(layouts.iter().copied())
                    .ok_or_else(|| self.types.unsupported(ty))?;
                let mut end = 0;
                for ((&field, &at), field_layout) in
                    fields.iter().zip(record.offsets()).zip(&layouts)
                {
                    if at > end {
                        ranges.push((offset + end, at - end));
                    }
                    self.padding_ranges(field, offset + at, ranges)?;
                    end = at + field_layout.size();
                }
                let size = record.layout().size();
                if size > end {
                    ranges.push((offset + end, size - end));
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Sets the `count` elements of type `element` at `data`, a new array's memory, to zero
    /// when the element type has padding, so no padding byte is ever uninitialized. Writes
    /// nothing for an element type with no padding.
    pub(crate) fn zero_padded_elements(
        &mut self,
        data: &str,
        count: &str,
        element: Type<'db>,
    ) -> Result<(), Unsupported> {
        let mut ranges = Vec::new();
        self.padding_ranges(element, 0, &mut ranges)?;
        if ranges.is_empty() {
            return Ok(());
        }
        let size = types::layout(self.types.db, element, self.types.declared)
            .map_err(|_| self.types.unsupported(element))?
            .size();
        // The allocation succeeded, so `count` is not negative and the product fits.
        let bytes = self.emit(&format!("mul i64 {count}, {size}"));
        self.declare("llvm.memset.p0.i64", MEMSET);
        self.line(&format!(
            "call void @llvm.memset.p0.i64(ptr {data}, i8 0, i64 {bytes}, i1 false)"
        ));
        Ok(())
    }

    /// Sets the padding bytes of the value of type `ty` just stored at `address` to zero, so
    /// no padding byte is left undefined by a whole-struct store. Writes nothing for a type
    /// with no padding.
    pub(crate) fn zero_padding(&mut self, address: &str, ty: Type<'db>) -> Result<(), Unsupported> {
        let mut ranges = Vec::new();
        self.padding_ranges(ty, 0, &mut ranges)?;
        if ranges.is_empty() {
            return Ok(());
        }
        self.declare("llvm.memset.p0.i64", MEMSET);
        for (offset, length) in ranges {
            let gap = self.emit(&format!(
                "getelementptr inbounds i8, ptr {address}, i64 {offset}"
            ));
            self.line(&format!(
                "call void @llvm.memset.p0.i64(ptr {gap}, i8 0, i64 {length}, i1 false)"
            ));
        }
        Ok(())
    }
}
