//! Copies of a list, a `dict` and an `Array`: a new buffer or table with the original's bytes,
//! then a copy of what each element owns, in place (the [parent module](super)).

use crate::Unsupported;
use crate::function::Function;
use crate::list::HEADER;
use types::Type;

impl<'db> Function<'_, '_, 'db> {
    /// Replaces the buffer of the list of type `ty` at `address` with a new one that has room
    /// for exactly its elements, copied with one `llvm.memcpy`, then copies what each owns.
    pub(super) fn copy_list(&mut self, address: &str, ty: Type<'db>) -> Result<(), Unsupported> {
        let (element, layout) = self.list(ty)?;
        let data = self.emit(&format!("load ptr, ptr {address}"));
        let [length_at, capacity_at] = [1, 2].map(|index| {
            self.emit(&format!(
                "getelementptr inbounds {HEADER}, ptr {address}, i32 0, i32 {index}"
            ))
        });
        let length = self.emit(&format!("load i64, ptr {length_at}"));
        let buffer = self.allocate_elements(&length, layout);
        let bytes = self.emit(&format!("mul i64 {length}, {}", layout.size()));
        self.declare(
            "llvm.memcpy.p0.p0.i64",
            "declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)",
        );
        self.line(&format!(
            "call void @llvm.memcpy.p0.p0.i64(ptr {buffer}, ptr {data}, i64 {bytes}, i1 false)"
        ));
        if self.has_parts(element) {
            let llvm = self.types.value(element)?;
            self.counted_loop(&length, &mut |function, index| {
                let at = function.emit(&format!(
                    "getelementptr inbounds {llvm}, ptr {buffer}, i64 {index}"
                ));
                function.own_parts(&at, element, None)
            })?;
        }
        self.line(&format!("store ptr {buffer}, ptr {address}"));
        self.line(&format!("store i64 {length}, ptr {capacity_at}"));
        Ok(())
    }

    /// Replaces the table of the `dict` of type `ty` at `address` with a new one that holds the
    /// same entries, then copies what each key and value owns. A copied key has the same hash,
    /// so the new table's index stays right.
    pub(super) fn copy_dict(&mut self, address: &str, ty: Type<'db>) -> Result<(), Unsupported> {
        let shape = self.dict_shape(ty)?;
        let location = self.constants.location(self.span);
        self.declare(
            "baryon_rt_dict_copy",
            "declare ptr @baryon_rt_dict_copy(ptr, ptr) nounwind",
        );
        let table = self.emit(&format!("load ptr, ptr {address}"));
        let copy = self.emit(&format!(
            "call ptr @baryon_rt_dict_copy(ptr {table}, ptr {location})"
        ));
        let parts: Vec<_> = shape.parts().collect();
        if parts.iter().any(|&(_, ty)| self.has_parts(ty)) {
            self.each_entry(&copy, &shape, &mut |function, pair| {
                for &(field, ty) in &parts {
                    let at = function.pair_part(pair, &shape, field)?;
                    function.own_parts(&at, ty, None)?;
                }
                Ok(())
            })?;
        }
        self.line(&format!("store ptr {copy}, ptr {address}"));
        Ok(())
    }

    /// A copy of the array of type `ty` at `address`: a new array of its shape whose elements
    /// lie in row-major order, so a view's copy is contiguous whatever its strides. Element `i`
    /// of the copy is found in the source by splitting `i` into one index per dimension,
    /// innermost first, and adding up each index times its stride.
    pub(super) fn copy_array(
        &mut self,
        address: &str,
        ty: Type<'db>,
    ) -> Result<String, Unsupported> {
        let (element, rank) = self.array(ty)?;
        let header = self.types.value(ty)?;
        let llvm = self.types.value(element)?;
        let layout = types::layout(self.types.db, element, self.types.declared)
            .map_err(|_| self.types.unsupported(element))?;
        let data = self.emit(&format!("load ptr, ptr {address}"));
        let mut lengths = Vec::new();
        let mut strides = Vec::new();
        for dimension in 0..rank {
            for (part, into) in [(1, &mut lengths), (2, &mut strides)] {
                let at = self.emit(&format!(
                    "getelementptr inbounds {header}, ptr {address}, \
                     i32 0, i32 {part}, i32 {dimension}"
                ));
                into.push(self.emit(&format!("load i64, ptr {at}")));
            }
        }
        // The product cannot overflow: the source's allocation checked it.
        let mut count = "1".to_owned();
        for length in &lengths {
            count = self.emit(&format!("mul i64 {count}, {length}"));
        }
        let buffer = self.allocate_elements(&count, layout);
        self.counted_loop(&count, &mut |function, index| {
            // Every length is above zero here, or the loop would not run.
            let mut rest = index.to_owned();
            let mut offset = "0".to_owned();
            for (length, stride) in lengths.iter().zip(&strides).rev() {
                let position = function.emit(&format!("urem i64 {rest}, {length}"));
                rest = function.emit(&format!("udiv i64 {rest}, {length}"));
                let step = function.emit(&format!("mul i64 {position}, {stride}"));
                offset = function.emit(&format!("add i64 {offset}, {step}"));
            }
            let from = function.emit(&format!(
                "getelementptr inbounds {llvm}, ptr {data}, i64 {offset}"
            ));
            let value = function.emit(&format!("load {llvm}, ptr {from}"));
            let to = function.emit(&format!(
                "getelementptr inbounds {llvm}, ptr {buffer}, i64 {index}"
            ));
            function.line(&format!("store {llvm} {value}, ptr {to}"));
            // A whole-value store leaves padding undefined (roadmap 1.9.1126).
            function.zero_padding(&to, element)?;
            Ok(())
        })?;
        let mut value = self.emit(&format!("insertvalue {header} poison, ptr {buffer}, 0"));
        let mut stride = "1".to_owned();
        for dimension in (0..rank).rev() {
            let length = &lengths[dimension as usize];
            value = self.emit(&format!(
                "insertvalue {header} {value}, i64 {length}, 1, {dimension}"
            ));
            value = self.emit(&format!(
                "insertvalue {header} {value}, i64 {stride}, 2, {dimension}"
            ));
            stride = self.emit(&format!("mul i64 {stride}, {length}"));
        }
        Ok(value)
    }
}
