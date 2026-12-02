//! Bytes held in memory as numbers, and back: [`Builtin::FromBuffer`](mir::Builtin::FromBuffer),
//! `Array.frombuffer`, and [`Builtin::ToBytes`](mir::Builtin::ToBytes), `a.tobytes()` (decision
//! 0036 as amended, roadmap 1.14.6).
//!
//! Both are written in line, with no runtime function of their own: a few checks, one
//! allocation and one `llvm.memcpy`. Two cases take a loop instead of the one copy:
//!
//! | Case | What is written |
//! | --- | --- |
//! | `frombuffer` of a view with a step, `data[::2]` | a loop that copies each byte |
//! | `tobytes` of a view whose elements do not lie in a row | a loop that copies each element |
//!
//! An element type that holds a `bool` gets one more pass after `frombuffer`'s copy, which
//! makes each such byte 0 or 1, as `Array.fromfile` does, so no `bool` holds another value.
//!
//! Cost: one allocation and one pass over the bytes.

use crate::Unsupported;
use crate::function::{Function, block_label};
use crate::panic::Failure;
use mir::{Argument, BlockId, Place};

/// The declaration of the copy both operations make.
const MEMCPY: &str = "declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)";

impl<'db> Function<'_, '_, 'db> {
    /// Writes `Builtin::FromBuffer`: a new array in `destination` whose elements are the bytes
    /// of the array the first argument borrows, from the offset on; then goes to `target`.
    pub(crate) fn read_buffer(
        &mut self,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
    ) -> Result<(), Unsupported> {
        let [
            Argument::Borrow(source),
            Argument::Owned(count),
            Argument::Owned(offset),
        ] = arguments
        else {
            return Err(Unsupported::new("`Array.frombuffer` with these arguments"));
        };
        let (to, ty) = self.place(destination)?;
        let (element, _) = self.array(ty)?;
        let header = self.types.value(ty)?;
        let layout = types::layout(self.types.db, element, self.types.declared)
            .map_err(|_| self.types.unsupported(element))?;
        let size = layout.size();
        if size == 0 {
            return Err(Unsupported::new(
                "`Array.frombuffer` of elements with no size",
            ));
        }
        let mut bools = Vec::new();
        self.bool_offsets(element, 0, &mut bools)?;
        let (address, bytes_type) = self.place(source)?;
        let bytes_header = self.types.value(bytes_type)?;
        let data = self.emit(&format!("load ptr, ptr {address}"));
        let [length, stride] = [1, 2].map(|part| {
            let at = self.emit(&format!(
                "getelementptr inbounds {bytes_header}, ptr {address}, i32 0, i32 {part}, i32 0"
            ));
            self.emit(&format!("load i64, ptr {at}"))
        });
        let count = self.value(count)?.0;
        let offset = self.value(offset)?.0;
        let elements = self.elements_held(&length, &offset, &count, size);
        let buffer = self.allocate_elements(&elements, layout);
        let bytes = self.emit(&format!("mul i64 {elements}, {size}"));
        let unit = self.emit(&format!("icmp eq i64 {stride}, 1"));
        let [one_copy, stepped, copied] = [(); 3].map(|()| self.fresh_block());
        self.line(&format!(
            "br i1 {unit}, label %{one_copy}, label %{stepped}"
        ));
        self.line_label(&one_copy);
        let first = self.emit(&format!(
            "getelementptr inbounds i8, ptr {data}, i64 {offset}"
        ));
        self.declare("llvm.memcpy.p0.p0.i64", MEMCPY);
        self.line(&format!(
            "call void @llvm.memcpy.p0.p0.i64(ptr {buffer}, ptr {first}, i64 {bytes}, i1 false)"
        ));
        self.line(&format!("br label %{copied}"));
        self.line_label(&stepped);
        self.counted_loop(&bytes, &mut |function, index| {
            let position = function.emit(&format!("add i64 {offset}, {index}"));
            let position = function.emit(&format!("mul i64 {position}, {stride}"));
            let from = function.emit(&format!(
                "getelementptr inbounds i8, ptr {data}, i64 {position}"
            ));
            let byte = function.emit(&format!("load i8, ptr {from}"));
            let into = function.emit(&format!(
                "getelementptr inbounds i8, ptr {buffer}, i64 {index}"
            ));
            function.line(&format!("store i8 {byte}, ptr {into}"));
            Ok(())
        })?;
        self.line(&format!("br label %{copied}"));
        self.line_label(&copied);
        for at in bools {
            self.settle_bools(&buffer, &elements, size, at)?;
        }
        let value = self.emit(&format!("insertvalue {header} poison, ptr {buffer}, 0"));
        let value = self.emit(&format!(
            "insertvalue {header} {value}, i64 {elements}, 1, 0"
        ));
        let value = self.emit(&format!("insertvalue {header} {value}, i64 1, 2, 0"));
        self.line(&format!("store {header} {value}, ptr {to}"));
        self.line(&format!("br label %{}", block_label(target)));
        Ok(())
    }

    /// How many elements of `size` bytes `Array.frombuffer` reads from `length` bytes: `count`,
    /// or every one after `offset` when `count` is negative. Each is an `i64` operand. Panics
    /// unless the offset is from 0 to `length`, the bytes after it hold `count` elements and,
    /// with a negative `count`, are a whole number of elements.
    fn elements_held(&mut self, length: &str, offset: &str, count: &str, size: u64) -> String {
        // An unsigned comparison refuses a negative offset too.
        let inside = self.emit(&format!("icmp ule i64 {offset}, {length}"));
        self.check(
            &inside,
            &Failure::Message("`Array.frombuffer` offset out of range".to_owned()),
        );
        let left = self.emit(&format!("sub i64 {length}, {offset}"));
        let whole = self.emit(&format!("udiv i64 {left}, {size}"));
        let rest = self.emit(&format!("urem i64 {left}, {size}"));
        let to_end = self.emit(&format!("icmp slt i64 {count}, 0"));
        let even = self.emit(&format!("icmp eq i64 {rest}, 0"));
        let counted = self.emit(&format!("xor i1 {to_end}, true"));
        let fits = self.emit(&format!("or i1 {counted}, {even}"));
        self.check(
            &fits,
            &Failure::Message(
                "`Array.frombuffer` of bytes that are not a whole number of elements".to_owned(),
            ),
        );
        let enough = self.emit(&format!("icmp ule i64 {count}, {whole}"));
        let enough = self.emit(&format!("or i1 {to_end}, {enough}"));
        self.check(
            &enough,
            &Failure::Message("`Array.frombuffer` count out of range".to_owned()),
        );
        self.emit(&format!("select i1 {to_end}, i64 {whole}, i64 {count}"))
    }

    /// Makes the byte `at` bytes into each of the `elements` elements of `size` bytes at
    /// `buffer` 0 or 1: the byte of a `bool`, which must hold no other value.
    fn settle_bools(
        &mut self,
        buffer: &str,
        elements: &str,
        size: u64,
        at: u64,
    ) -> Result<(), Unsupported> {
        self.counted_loop(elements, &mut |function, index| {
            let start = function.emit(&format!("mul i64 {index}, {size}"));
            let position = function.emit(&format!("add i64 {start}, {at}"));
            let slot = function.emit(&format!(
                "getelementptr inbounds i8, ptr {buffer}, i64 {position}"
            ));
            let byte = function.emit(&format!("load i8, ptr {slot}"));
            let set = function.emit(&format!("icmp ne i8 {byte}, 0"));
            let flag = function.emit(&format!("zext i1 {set} to i8"));
            function.line(&format!("store i8 {flag}, ptr {slot}"));
            Ok(())
        })
    }

    /// Writes `Builtin::ToBytes`: a new `Array[u8, 1]` in `destination` holding the bytes of
    /// every element the array the argument borrows sees, in row-major order; then goes to
    /// `target`.
    pub(crate) fn write_bytes(
        &mut self,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
    ) -> Result<(), Unsupported> {
        let [Argument::Borrow(source)] = arguments else {
            return Err(Unsupported::new("`tobytes` with these arguments"));
        };
        let (to, bytes_type) = self.place(destination)?;
        let (byte, _) = self.array(bytes_type)?;
        let bytes_header = self.types.value(bytes_type)?;
        let byte_layout = types::layout(self.types.db, byte, self.types.declared)
            .map_err(|_| self.types.unsupported(byte))?;
        let (address, ty) = self.place(source)?;
        let (element, rank) = self.array(ty)?;
        let header = self.types.value(ty)?;
        let llvm = self.types.value(element)?;
        let size = types::layout(self.types.db, element, self.types.declared)
            .map_err(|_| self.types.unsupported(element))?
            .size();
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
        // The products cannot overflow: the source's allocation checked them. The elements lie
        // in a row when each dimension's stride is the number of elements one step spans.
        let mut count = "1".to_owned();
        let mut in_a_row = "true".to_owned();
        for (length, stride) in lengths.iter().zip(&strides).rev() {
            let same = self.emit(&format!("icmp eq i64 {stride}, {count}"));
            in_a_row = self.emit(&format!("and i1 {in_a_row}, {same}"));
            count = self.emit(&format!("mul i64 {count}, {length}"));
        }
        let bytes = self.emit(&format!("mul i64 {count}, {size}"));
        let buffer = self.allocate_elements(&bytes, byte_layout);
        self.declare("llvm.memcpy.p0.p0.i64", MEMCPY);
        let [one_copy, stepped, copied] = [(); 3].map(|()| self.fresh_block());
        self.line(&format!(
            "br i1 {in_a_row}, label %{one_copy}, label %{stepped}"
        ));
        self.line_label(&one_copy);
        self.line(&format!(
            "call void @llvm.memcpy.p0.p0.i64(ptr {buffer}, ptr {data}, i64 {bytes}, i1 false)"
        ));
        self.line(&format!("br label %{copied}"));
        self.line_label(&stepped);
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
            let start = function.emit(&format!("mul i64 {index}, {size}"));
            let into = function.emit(&format!(
                "getelementptr inbounds i8, ptr {buffer}, i64 {start}"
            ));
            function.line(&format!(
                "call void @llvm.memcpy.p0.p0.i64(ptr {into}, ptr {from}, i64 {size}, i1 false)"
            ));
            Ok(())
        })?;
        self.line(&format!("br label %{copied}"));
        self.line_label(&copied);
        let value = self.emit(&format!(
            "insertvalue {bytes_header} poison, ptr {buffer}, 0"
        ));
        let value = self.emit(&format!(
            "insertvalue {bytes_header} {value}, i64 {bytes}, 1, 0"
        ));
        let value = self.emit(&format!("insertvalue {bytes_header} {value}, i64 1, 2, 0"));
        self.line(&format!("store {bytes_header} {value}, ptr {to}"));
        self.line(&format!("br label %{}", block_label(target)));
        Ok(())
    }
}
