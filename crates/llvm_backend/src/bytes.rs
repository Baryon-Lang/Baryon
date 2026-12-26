//! Bytes held in memory as numbers, and back: [`Builtin::FromBuffer`](mir::Builtin::FromBuffer),
//! `Array.frombuffer`, and [`Builtin::ToBytes`](mir::Builtin::ToBytes), `a.tobytes()` (decision
//! 0036 as amended, roadmap 1.14.6).
//!
//! Both are written in line, with no runtime function of their own: a few checks, one
//! allocation and one `llvm.memcpy`. Some cases take a loop instead of the one copy:
//!
//! | Case | What is written |
//! | --- | --- |
//! | `frombuffer` with a `stride` other than the element's size, or big-endian bytes | a loop that copies each element, turning its bytes with `llvm.bswap` when they are big-endian |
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
use mir::{Argument, BlockId, Constant, ConstantValue, Operand, Place};

/// The declaration of the copy both operations make.
pub(crate) const MEMCPY: &str = "declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)";

impl<'db> Function<'_, '_, 'db> {
    /// Writes `Builtin::FromBuffer`: a new array in `destination` whose elements are the bytes
    /// of the array the first argument borrows, from the offset on, `stride` bytes apart and
    /// turned around when the last argument says they are big-endian; then goes to `target`.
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
            Argument::Owned(stride),
            Argument::Owned(Operand::Constant(Constant {
                value: ConstantValue::Bool(swap),
                ..
            })),
        ] = arguments
        else {
            return Err(Unsupported::new("`Array.frombuffer` with these arguments"));
        };
        let swap = *swap;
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
        if swap && !matches!(size, 1 | 2 | 4 | 8) {
            return Err(Unsupported::new(
                "`Array.frombuffer` of big-endian elements of this size",
            ));
        }
        let mut bools = Vec::new();
        self.bool_offsets(element, 0, &mut bools)?;
        let (address, bytes_type) = self.place(source)?;
        let bytes_header = self.types.value(bytes_type)?;
        let data = self.emit(&format!("load ptr, ptr {address}"));
        let [length, view_step] = [1, 2].map(|part| {
            let at = self.emit(&format!(
                "getelementptr inbounds {bytes_header}, ptr {address}, i32 0, i32 {part}, i32 0"
            ));
            self.emit(&format!("load i64, ptr {at}"))
        });
        let count = self.value(count)?.0;
        let offset = self.value(offset)?.0;
        let stride = self.value(stride)?.0;
        let step = self.element_step(&stride, size);
        let elements = self.elements_held(&length, &offset, &count, size, &step);
        let buffer = self.allocate_elements(&elements, layout);
        let bytes = self.emit(&format!("mul i64 {elements}, {size}"));
        let unit = self.emit(&format!("icmp eq i64 {view_step}, 1"));
        let packed = self.emit(&format!("icmp eq i64 {step}, {size}"));
        let plain = self.emit(&format!("and i1 {unit}, {packed}"));
        let plain = if swap { "false".to_owned() } else { plain };
        let [one_copy, not_one, each, stepped, copied] = [(); 5].map(|()| self.fresh_block());
        self.line(&format!(
            "br i1 {plain}, label %{one_copy}, label %{not_one}"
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
        self.line_label(&not_one);
        self.line(&format!("br i1 {unit}, label %{each}, label %{stepped}"));
        let source = Source {
            data: &data,
            offset: &offset,
            step: &step,
            view_step: &view_step,
            size,
            swap,
        };
        self.line_label(&each);
        self.copy_each_element(&source, &buffer, &elements)?;
        self.line(&format!("br label %{copied}"));
        self.line_label(&stepped);
        self.copy_each_byte(&source, &buffer, &bytes)?;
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

    /// Copies each of `elements` elements from `source`, an array with no step, into `buffer`,
    /// turning each one's bytes around when they are big-endian.
    fn copy_each_element(
        &mut self,
        source: &Source<'_>,
        buffer: &str,
        elements: &str,
    ) -> Result<(), Unsupported> {
        let Source {
            data,
            offset,
            step,
            size,
            swap,
            ..
        } = *source;
        self.counted_loop(elements, &mut |function, index| {
            let start = function.emit(&format!("mul i64 {index}, {step}"));
            let start = function.emit(&format!("add i64 {offset}, {start}"));
            let from = function.emit(&format!(
                "getelementptr inbounds i8, ptr {data}, i64 {start}"
            ));
            let place = function.emit(&format!("mul i64 {index}, {size}"));
            let into = function.emit(&format!(
                "getelementptr inbounds i8, ptr {buffer}, i64 {place}"
            ));
            function.line(&format!(
                "call void @llvm.memcpy.p0.p0.i64(ptr {into}, ptr {from}, i64 {size}, i1 false)"
            ));
            if swap && size > 1 {
                function.turn_around(&into, size);
            }
            Ok(())
        })
    }

    /// Copies each of the `bytes` bytes of the new array in `buffer` from `source`, a view with
    /// a step, one at a time.
    fn copy_each_byte(
        &mut self,
        source: &Source<'_>,
        buffer: &str,
        bytes: &str,
    ) -> Result<(), Unsupported> {
        let Source {
            data,
            offset,
            step,
            view_step,
            size,
            swap,
        } = *source;
        self.counted_loop(bytes, &mut |function, index| {
            // The byte `index` of the new array is byte `within` of element `item`, read from
            // the other end of the element's bytes in the source when they are turned around.
            let item = function.emit(&format!("udiv i64 {index}, {size}"));
            let within = function.emit(&format!("urem i64 {index}, {size}"));
            let within = if swap {
                function.emit(&format!("sub i64 {}, {within}", size - 1))
            } else {
                within
            };
            let start = function.emit(&format!("mul i64 {item}, {step}"));
            let position = function.emit(&format!("add i64 {offset}, {start}"));
            let position = function.emit(&format!("add i64 {position}, {within}"));
            let position = function.emit(&format!("mul i64 {position}, {view_step}"));
            let from = function.emit(&format!(
                "getelementptr inbounds i8, ptr {data}, i64 {position}"
            ));
            let byte = function.emit(&format!("load i8, ptr {from}"));
            let into = function.emit(&format!(
                "getelementptr inbounds i8, ptr {buffer}, i64 {index}"
            ));
            function.line(&format!("store i8 {byte}, ptr {into}"));
            Ok(())
        })
    }

    /// The bytes from one element's start to the next that `Array.frombuffer` reads: `stride`,
    /// an `i64` operand, or `size` when it is 0, the value a stride left out passes. Panics on
    /// a negative stride.
    fn element_step(&mut self, stride: &str, size: u64) -> String {
        let forward = self.emit(&format!("icmp sge i64 {stride}, 0"));
        self.check(
            &forward,
            &Failure::Message("`Array.frombuffer` stride out of range".to_owned()),
        );
        let left_out = self.emit(&format!("icmp eq i64 {stride}, 0"));
        self.emit(&format!("select i1 {left_out}, i64 {size}, i64 {stride}"))
    }

    /// Turns around the `size` bytes of the element at `element`, which is aligned for it:
    /// one load, `llvm.bswap` and one store.
    fn turn_around(&mut self, element: &str, size: u64) {
        let bits = size * 8;
        self.declare(
            &format!("llvm.bswap.i{bits}"),
            &format!("declare i{bits} @llvm.bswap.i{bits}(i{bits})"),
        );
        let value = self.emit(&format!("load i{bits}, ptr {element}"));
        let turned = self.emit(&format!(
            "call i{bits} @llvm.bswap.i{bits}(i{bits} {value})"
        ));
        self.line(&format!("store i{bits} {turned}, ptr {element}"));
    }

    /// How many elements of `size` bytes, `step` bytes apart, `Array.frombuffer` reads from
    /// `length` bytes: `count`, or every one that fits after `offset` when `count` is negative.
    /// Each is an `i64` operand. Panics unless the offset is from 0 to `length` and the bytes
    /// after it hold `count` elements; with a negative `count` and elements packed end to end,
    /// `step` equal to `size`, the bytes after the offset must be a whole number of elements.
    fn elements_held(
        &mut self,
        length: &str,
        offset: &str,
        count: &str,
        size: u64,
        step: &str,
    ) -> String {
        // An unsigned comparison refuses a negative offset too.
        let inside = self.emit(&format!("icmp ule i64 {offset}, {length}"));
        self.check(
            &inside,
            &Failure::Message("`Array.frombuffer` offset out of range".to_owned()),
        );
        let left = self.emit(&format!("sub i64 {length}, {offset}"));
        // The elements that fit: the first takes `size` bytes, each after it `step` more.
        let room = self.emit(&format!("icmp uge i64 {left}, {size}"));
        let past = self.emit(&format!("sub i64 {left}, {size}"));
        let more = self.emit(&format!("udiv i64 {past}, {step}"));
        let more = self.emit(&format!("add i64 {more}, 1"));
        let whole = self.emit(&format!("select i1 {room}, i64 {more}, i64 0"));
        let rest = self.emit(&format!("urem i64 {left}, {size}"));
        let packed = self.emit(&format!("icmp eq i64 {step}, {size}"));
        let to_end = self.emit(&format!("icmp slt i64 {count}, 0"));
        let even = self.emit(&format!("icmp eq i64 {rest}, 0"));
        let loose = self.emit(&format!("xor i1 {packed}, true"));
        let even = self.emit(&format!("or i1 {even}, {loose}"));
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

/// Where `Array.frombuffer` reads its elements from: each field an operand or a constant of
/// the function being written.
#[derive(Clone, Copy)]
struct Source<'a> {
    /// The pointer to the first byte of the array the bytes are in.
    data: &'a str,
    /// The byte the first element starts at, counted in the view's own bytes.
    offset: &'a str,
    /// The bytes from one element's start to the next.
    step: &'a str,
    /// The step of the view of the bytes, 1 for an array with no step.
    view_step: &'a str,
    /// The size of one element in bytes.
    size: u64,
    /// Whether the bytes are big-endian and each element is turned around.
    swap: bool,
}
