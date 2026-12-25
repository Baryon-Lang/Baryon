//! Copies of a list, a `dict` and an `Array`: a new buffer or table with the original's bytes,
//! then a copy of what each element owns, in place (the [parent module](super)).

use crate::Unsupported;
use crate::function::Function;
use crate::list::HEADER;
use types::Type;

/// The most bytes of an array that one `llvm.memcpy` moves, 1 MiB. The C library moves a longer
/// stretch, from half the size of the last cache or so, past the cache, which suits memory that
/// was written before. A new array's pages are cleared in the cache just before they are filled,
/// and past it a copy of 8192 by 8192 `f64` took 0.22 s, not 0.14 (roadmap 2.60).
const PIECE: usize = 1 << 20;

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
    /// lie in row-major order, so a view's copy is contiguous whatever its strides.
    ///
    /// Cost: one `llvm.memcpy` when the elements of the source lie in that order too, which the
    /// strides tell as the program runs, one for each [`PIECE`] of a long array; one for each row
    /// when only the elements of a row do, as in a part cut out of a picture; and otherwise a loop
    /// for each dimension. A photograph has three channels in its last dimension, so loops over it
    /// take three to five times as long.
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
        // The strides of the copy, and its number of elements. No product can overflow: the
        // source's allocation checked it.
        let mut row_major = vec!["1".to_owned(); lengths.len()];
        let mut count = "1".to_owned();
        for (stride, length) in row_major.iter_mut().zip(&lengths).rev() {
            stride.clone_from(&count);
            count = self.emit(&format!("mul i64 {count}, {length}"));
        }
        let buffer = self.allocate_elements(&count, layout);
        // Whether the elements of one step of the first dimension lie next to each other, and
        // whether all do. Where a length is 1 the stride is never used, and a slice may leave any
        // there. In one dimension there is no row to move at once.
        let mut rows = "true".to_owned();
        let mut whole = rows.clone();
        for dimension in (0..lengths.len()).rev() {
            rows.clone_from(&whole);
            let (stride, wanted) = (&strides[dimension], &row_major[dimension]);
            let same = self.emit(&format!("icmp eq i64 {stride}, {wanted}"));
            let single = self.emit(&format!("icmp eq i64 {}, 1", lengths[dimension]));
            let fits = self.emit(&format!("or i1 {same}, {single}"));
            whole = self.emit(&format!("and i1 {whole}, {fits}"));
        }
        if rank == 1 {
            rows.clone_from(&whole);
        }
        let [moved, apart, done] = [(); 3].map(|()| self.fresh_block());
        self.line(&format!("br i1 {rows}, label %{moved}, label %{apart}"));
        self.line_label(&moved);
        let times = self.emit(&format!("select i1 {whole}, i64 1, i64 {}", lengths[0]));
        let step = &row_major[0];
        let size = self.emit(&format!("select i1 {whole}, i64 {count}, i64 {step}"));
        let bytes = self.emit(&format!("mul i64 {size}, {}", layout.size()));
        self.declare(
            "llvm.memcpy.p0.p0.i64",
            "declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)",
        );
        let [pieces, few] = [(); 2].map(|()| self.fresh_block());
        let many = self.emit(&format!("icmp ugt i64 {bytes}, {PIECE}"));
        let long = self.emit(&format!("and i1 {whole}, {many}"));
        self.line(&format!("br i1 {long}, label %{pieces}, label %{few}"));
        self.line_label(&pieces);
        self.move_in_pieces(&buffer, &data, &bytes)?;
        self.line(&format!("br label %{done}"));
        self.line_label(&few);
        self.counted_loop(&times, &mut |function, index| {
            let mut place = |base: &str, stride: &str| {
                let offset = function.emit(&format!("mul i64 {index}, {stride}"));
                function.emit(&format!(
                    "getelementptr inbounds {llvm}, ptr {base}, i64 {offset}"
                ))
            };
            let (from, to) = (place(&data, &strides[0]), place(&buffer, step));
            function.move_bytes(&to, &from, &bytes);
            Ok(())
        })?;
        self.line(&format!("br label %{done}"));
        self.line_label(&apart);
        let mut element_copy = |function: &mut Self, from: &str, to: &str| {
            let from = function.emit(&format!(
                "getelementptr inbounds {llvm}, ptr {data}, i64 {from}"
            ));
            let value = if function.types.large(element) {
                function.load_large(&llvm, &from)
            } else {
                function.emit(&format!("load {llvm}, ptr {from}"))
            };
            let from = function.large_address(&value, element)?;
            let to = function.emit(&format!(
                "getelementptr inbounds {llvm}, ptr {buffer}, i64 {to}"
            ));
            function.store_from(&to, (element, &llvm), &value, from.as_deref())?;
            // A whole-value store leaves padding undefined (roadmap 1.9.1126).
            function.zero_padding(&to, element)
        };
        let steps: Vec<_> = lengths
            .iter()
            .zip(&strides)
            .zip(&row_major)
            .map(|((length, from), to)| [length.as_str(), from, to])
            .collect();
        self.nested_loops(&steps, ("0", "0"), &mut element_copy)?;
        self.line(&format!("br label %{done}"));
        self.line_label(&done);
        Ok(self.array_header(&header, &buffer, &lengths, &row_major))
    }

    /// The value of LLVM type `header` for an array whose elements are at `buffer`, with a length
    /// and a stride for each dimension.
    fn array_header(
        &mut self,
        header: &str,
        buffer: &str,
        lengths: &[String],
        strides: &[String],
    ) -> String {
        let mut value = self.emit(&format!("insertvalue {header} poison, ptr {buffer}, 0"));
        for (dimension, (length, stride)) in lengths.iter().zip(strides).enumerate() {
            value = self.emit(&format!(
                "insertvalue {header} {value}, i64 {length}, 1, {dimension}"
            ));
            value = self.emit(&format!(
                "insertvalue {header} {value}, i64 {stride}, 2, {dimension}"
            ));
        }
        value
    }

    /// Moves `bytes` bytes from `from` to `to` at once.
    fn move_bytes(&mut self, to: &str, from: &str, bytes: &str) {
        self.line(&format!(
            "call void @llvm.memcpy.p0.p0.i64(ptr {to}, ptr {from}, i64 {bytes}, i1 false)"
        ));
    }

    /// Moves `bytes` bytes from `from` to the new memory at `to`, a [`PIECE`] at a time.
    fn move_in_pieces(&mut self, to: &str, from: &str, bytes: &str) -> Result<(), Unsupported> {
        let up = self.emit(&format!("add i64 {bytes}, {}", PIECE - 1));
        let pieces = self.emit(&format!("udiv i64 {up}, {PIECE}"));
        self.counted_loop(&pieces, &mut |function, index| {
            let moved = function.emit(&format!("mul i64 {index}, {PIECE}"));
            let left = function.emit(&format!("sub i64 {bytes}, {moved}"));
            let last = function.emit(&format!("icmp ult i64 {left}, {PIECE}"));
            let size = function.emit(&format!("select i1 {last}, i64 {left}, i64 {PIECE}"));
            let [to, from] = [to, from].map(|base| {
                function.emit(&format!(
                    "getelementptr inbounds i8, ptr {base}, i64 {moved}"
                ))
            });
            function.move_bytes(&to, &from, &size);
            Ok(())
        })
    }

    /// Runs `body` for each index of two arrays of one shape, the last dimension innermost, with
    /// the place of the element in each. `steps` has for each dimension its length and the
    /// strides of the two, and `places` is where they begin.
    fn nested_loops(
        &mut self,
        steps: &[[&str; 3]],
        places: (&str, &str),
        body: &mut dyn FnMut(&mut Self, &str, &str) -> Result<(), Unsupported>,
    ) -> Result<(), Unsupported> {
        let Some((&[length, first, second], inner)) = steps.split_first() else {
            return body(self, places.0, places.1);
        };
        self.counted_loop(length, &mut |function, index| {
            let mut moved = |place: &str, stride: &str| {
                let step = function.emit(&format!("mul i64 {index}, {stride}"));
                function.emit(&format!("add i64 {place}, {step}"))
            };
            let (from, to) = (moved(places.0, first), moved(places.1, second));
            function.nested_loops(inner, (&from, &to), body)
        })
    }
}
