//! Struct padding set to zero in a new array (roadmap 1.9.856): the bytes alignment leaves
//! between a struct's fields, and after the last, belong to no field, so no store sets them.
//! A new array of such structs would hold whatever memory held before in those bytes, and
//! `a.tobytes()` and `a.tofile(path)`, which give every byte of every element, would expose
//! it. So a new array whose element type has padding starts as zeros, and each store of a
//! value with padding sets its padding bytes to zero again afterwards, as `NumPy` writes a new
//! structured array's padding. The second step is needed because LLVM leaves the padding of a
//! whole-struct store undefined, and an optimized build may let that store clobber the zeros
//! (roadmap 1.9.1037, Neon's issue #1434). Every whole-value store does it: an assignment, a
//! parameter stored in its slot on entry, a list display, `append` and `pop`, a `dict` value
//! removed, a copy, a box and a union member (roadmap 1.9.1126 to 1.9.1131), and the padding
//! counted reaches inside tuples, unboxed `T | None` values and union members at any depth.
//! Bytes read in, by `Array.frombuffer` or `Array.fromfile`, keep their padding bytes as read,
//! as `NumPy` keeps them. An element type with no padding, a number or a struct whose fields
//! fill it, is left uninitialized as before.
//!
//! Cost: one `llvm.memset` over a new array of padded elements, and a store of zeros for each
//! padding gap at each store of a padded value, a few bytes that LLVM writes as one or two
//! instructions; none for a type without padding.

use crate::Unsupported;
use crate::function::Function;
use types::{Declared, Layout, Primitive, Type, TypeKind};

/// The declaration of the fill that sets padding to zero.
const MEMSET: &str = "declare void @llvm.memset.p0.i64(ptr, i8, i64, i1)";

impl<'db> Function<'_, '_, 'db> {
    /// Adds to `ranges` the start and length, in bytes, of every gap no field covers in a value
    /// of type `ty` that starts `offset` bytes into an element: between and after a struct's
    /// fields, inside each field, and inside each element of a `Fixed` array; and inside the
    /// items of a tuple, the value of an unboxed `T | None` and the members of a union
    /// (roadmap 1.9.1130).
    ///
    /// The gaps of a tuple, an optional or a union themselves, between its items or after its
    /// tag, count only `inside` a struct or a `Fixed` array, the values whose bytes
    /// `a.tobytes()` can reach. A tuple on its own, such as the `(i64, bool)` a checked `+`
    /// makes, is never read as bytes, so its gaps cost no store. A union's payload is an LLVM
    /// array, which a whole-value store copies byte for byte, so its bytes are set where a
    /// member is written, in `store_union`.
    fn padding_ranges(
        &self,
        ty: Type<'db>,
        offset: u64,
        inside: bool,
        ranges: &mut Vec<(u64, u64)>,
    ) -> Result<(), Unsupported> {
        match ty.kind(self.types.db) {
            TypeKind::Fixed { element, shape } => {
                let size = self.layout_of(*element)?.size();
                for index in 0..shape.elements() {
                    self.padding_ranges(*element, offset + index * size, true, ranges)?;
                }
            }
            TypeKind::Struct(nominal) => {
                let Declared::Struct(fields) = (self.types.declared)(nominal) else {
                    return Ok(());
                };
                self.record_padding(ty, &fields, offset, true, ranges)?;
            }
            TypeKind::Tuple(items) => self.record_padding(ty, items, offset, inside, ranges)?,
            TypeKind::Optional(value) if !self.types.boxed(ty) => {
                let flag = Type::new(self.types.db, TypeKind::Primitive(Primitive::Bool));
                self.record_padding(ty, &[*value, flag], offset, inside, ranges)?;
            }
            TypeKind::Union(_) if inside => {
                let tag = u64::from(self.types.tag_bits(ty)? / 8);
                let payload = self.layout_of(ty)?.align();
                if payload > tag {
                    ranges.push((offset + tag, payload - tag));
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Adds to `ranges` the gaps of a record of `fields`, the layout of `ty`, that starts
    /// `offset` bytes into an element: inside each field, and between and after its fields
    /// when the record is `inside` a struct or a `Fixed` array or is one.
    fn record_padding(
        &self,
        ty: Type<'db>,
        fields: &[Type<'db>],
        offset: u64,
        inside: bool,
        ranges: &mut Vec<(u64, u64)>,
    ) -> Result<(), Unsupported> {
        let layouts = fields
            .iter()
            .map(|&field| self.layout_of(field))
            .collect::<Result<Vec<_>, _>>()?;
        let record =
            Layout::record(layouts.iter().copied()).ok_or_else(|| self.types.unsupported(ty))?;
        let mut end = 0;
        for ((&field, &at), field_layout) in fields.iter().zip(record.offsets()).zip(&layouts) {
            if inside && at > end {
                ranges.push((offset + end, at - end));
            }
            self.padding_ranges(field, offset + at, inside, ranges)?;
            end = at + field_layout.size();
        }
        let size = record.layout().size();
        if inside && size > end {
            ranges.push((offset + end, size - end));
        }
        Ok(())
    }

    /// The layout of `ty`, as [`types::layout`] gives it.
    pub(crate) fn layout_of(&self, ty: Type<'db>) -> Result<Layout, Unsupported> {
        types::layout(self.types.db, ty, self.types.declared)
            .map_err(|_| self.types.unsupported(ty))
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
        self.padding_ranges(element, 0, true, &mut ranges)?;
        if ranges.is_empty() {
            return Ok(());
        }
        let size = self.layout_of(element)?.size();
        // The allocation succeeded, so `count` is not negative and the product fits.
        let bytes = self.emit(&format!("mul i64 {count}, {size}"));
        self.zero_bytes(data, &bytes);
        Ok(())
    }

    /// Sets the `bytes` bytes, an `i64`, at `address` to zero.
    pub(crate) fn zero_bytes(&mut self, address: &str, bytes: &str) {
        self.declare("llvm.memset.p0.i64", MEMSET);
        self.line(&format!(
            "call void @llvm.memset.p0.i64(ptr {address}, i8 0, i64 {bytes}, i1 false)"
        ));
    }

    /// Sets the padding bytes of the value of type `ty` just stored at `address` to zero, so
    /// no padding byte is left undefined by a whole-struct store. Writes nothing for a type
    /// with no padding.
    pub(crate) fn zero_padding(&mut self, address: &str, ty: Type<'db>) -> Result<(), Unsupported> {
        let mut ranges = Vec::new();
        self.padding_ranges(ty, 0, false, &mut ranges)?;
        if ranges.is_empty() {
            return Ok(());
        }
        for (offset, length) in ranges {
            let gap = self.emit(&format!(
                "getelementptr inbounds i8, ptr {address}, i64 {offset}"
            ));
            self.zero_bytes(&gap, &length.to_string());
        }
        Ok(())
    }
}
