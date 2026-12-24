//! Panics: the runtime function a failed check calls, and the constants its message and source
//! location live in.
//!
//! A failed check jumps to a block of its own that calls one of the runtime's panic functions
//! (decision 0021) and never returns:
//!
//! | Check | Runtime function | What it prints |
//! | --- | --- | --- |
//! | An index in bounds | `baryon_rt_panic_index` | The index, the dimension and its length |
//! | A slice in bounds | `baryon_rt_panic_slice` | The start and stop, the dimension and its length |
//! | Two arrays of the same length | `baryon_rt_panic_length_mismatch` | The dimension and both lengths |
//! | A non-negative exponent of integer `**` | `baryon_rt_panic_exponent` | The exponent |
//! | A key in a `dict` | `baryon_rt_panic_key` | The key, as Python's `repr` writes it |
//! | An `assert` with a message | `baryon_rt_panic` | The message, which the program built |
//! | A value in a `list` | `baryon_rt_panic_item` | The value, as Python's `repr` writes it |
//! | An element in a `set` | `baryon_rt_panic_element` | The element, as Python's `repr` writes it |
//! | Everything else | `baryon_rt_panic` | A message the backend writes as a constant |
//!
//! Each call passes a pointer to a `Location` constant, the runtime's `#[repr(C)]` structure
//! `{ ptr file, i64 file_length, i32 line, i32 column }`. The `i64` is the runtime's `usize`, so
//! the module targets 64-bit machines only, which every target in the design plan is.
//!
//! The panic functions are declared `nomerge`: LLVM would join two failing checks that differ only
//! in what they pass into one call, which has no line, and the backtrace would lose the frame.
//!
//! Constants are shared across the module: one per distinct message, file name and location.
//! The `constants` module writes them.

use crate::Unsupported;
use crate::constants::Constants;
use crate::function::Function;
use mir::{Check, Constant, ConstantValue, Operand};
use source::Span;
use std::fmt::Write as _;

/// Why a check fails, with the values its message reports, each an LLVM operand already written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    /// A message written in full, such as "integer overflow in `+`".
    Message(String),
    /// A message the program wrote when it ran, printed as it is: a `str`'s byte pointer and
    /// byte count.
    Text {
        /// The text's bytes, a `ptr` operand.
        bytes: String,
        /// The number of bytes, an `i64` operand.
        length: String,
    },
    /// An index out of range: the index, the dimension, 0 for the outermost, and its length.
    Index {
        /// The index, an `i64` operand.
        index: String,
        /// The dimension indexed.
        dimension: u32,
        /// The dimension's length, an `i64` operand.
        length: String,
    },
    /// A slice whose range does not lie within its dimension.
    Slice {
        /// Where the range starts, an `i64` operand.
        start: String,
        /// Where the range stops, an `i64` operand.
        stop: String,
        /// The dimension sliced.
        dimension: u32,
        /// The dimension's length, an `i64` operand.
        length: String,
    },
    /// Arrays combined element by element whose lengths differ in `dimension`.
    Length {
        /// The dimension, 0 for the outermost.
        dimension: u32,
        /// The first array's length, an `i64` operand.
        expected: String,
        /// The other array's length, an `i64` operand.
        found: String,
    },
    /// `a.reshape(shape)` with a shape of a different size than the array's.
    Reshape {
        /// The array's number of elements, an `i64` operand.
        size: String,
        /// The number of elements the shape holds, an `i64` operand.
        elements: String,
    },
    /// A `list` unpacked into more or fewer names than it has elements.
    Unpack {
        /// The number of names.
        expected: u32,
        /// The list's length, an `i64` operand.
        found: String,
    },
    /// A list slice with a step assigned a `list` of another length.
    SteppedSlice {
        /// The number of elements the slice takes, an `i64` operand.
        expected: String,
        /// The number of elements assigned, an `i64` operand.
        found: String,
    },
    /// A value that is not in a `list`: the value as Python's `repr` writes it, a `str`'s byte
    /// pointer and byte count.
    Item {
        /// The text's bytes, a `ptr` operand.
        bytes: String,
        /// The number of bytes, an `i64` operand.
        length: String,
    },
    /// A key that is not in a `dict`: the key as Python's `repr` writes it, a `str`'s byte
    /// pointer and byte count.
    Key {
        /// The text's bytes, a `ptr` operand.
        bytes: String,
        /// The number of bytes, an `i64` operand.
        length: String,
    },
    /// An element that is not in a `set`: the element as Python's `repr` writes it, a `str`'s
    /// byte pointer and byte count.
    Element {
        /// The text's bytes, a `ptr` operand.
        bytes: String,
        /// The number of bytes, an `i64` operand.
        length: String,
    },
    /// Integer `**` with a negative exponent.
    Exponent {
        /// The exponent, an `i64` operand.
        exponent: String,
    },
}

impl<'db> Function<'_, '_, 'db> {
    /// Branches to a failure block for `failure` unless `condition` holds, and continues in a
    /// new block.
    pub(crate) fn check(&mut self, condition: &str, failure: &Failure) {
        let next = self.fresh_block();
        let failed = self.failure_block(failure);
        self.line(&format!(
            "br i1 {condition}, label %{next}, label %{failed}"
        ));
        self.line_label(&next);
    }

    /// Writes a block that panics with `failure` at the current source location, and returns
    /// its label. The block goes after the body's own blocks, out of the hot path.
    pub(crate) fn failure_block(&mut self, failure: &Failure) -> String {
        self.failure_block_at(failure, self.span)
    }

    /// [`failure_block`](Self::failure_block) for a check that `span` holds, which for a loop on
    /// a device may be in a function the loop calls.
    pub(crate) fn failure_block_at(&mut self, failure: &Failure, span: Span) -> String {
        let label = format!("p{}", self.next_failure);
        self.next_failure += 1;
        let location = self.constants.location(span);
        let (instruction, symbol, declaration) = call(self.constants, failure, &location);
        self.declare(symbol, declaration);
        let located = self.located(&instruction);
        let _ = write!(self.failures, "{label}:\n  {located}\n  unreachable\n");
        label
    }

    /// The failure of an `assert` whose message is `message`, or its condition as written when it
    /// has none.
    fn assertion_failure(
        &mut self,
        message: Option<&Operand<'db>>,
    ) -> Result<Failure, Unsupported> {
        Ok(match message {
            None => {
                let source = self.constants.source(self.span);
                let condition = source.strip_prefix("assert ").unwrap_or(&source);
                Failure::Message(format!("assertion failed: {condition}"))
            }
            Some(Operand::Constant(Constant {
                value: ConstantValue::Str(text),
                ..
            })) => Failure::Message(text.clone()),
            Some(message) => {
                let (text, _) = self.value(message)?;
                let (bytes, length) = self.text_parts(&text);
                Failure::Text { bytes, length }
            }
        })
    }

    /// The failure an [`Assert`](mir::TerminatorKind::Assert) reports when `check` does not
    /// hold, with the values it names loaded.
    pub(crate) fn failure(&mut self, check: &Check<'db>) -> Result<Failure, Unsupported> {
        Ok(match check {
            Check::NoOverflow(operator) => {
                Failure::Message(format!("integer overflow in `{}`", symbol(*operator)))
            }
            Check::NonZeroDivisor => Failure::Message("integer division by zero".to_owned()),
            Check::NonNegativeShift => Failure::Message("negative shift count".to_owned()),
            Check::NonNegativeLength => {
                let call = self.constants.source(self.span);
                Failure::Message(format!("the length `{call}` gives is negative"))
            }
            Check::NonNegativeBound => {
                let bound = self.constants.source(self.span);
                Failure::Message(format!(
                    "the bound `{bound}` is negative, and only a literal such as `-1` counts from \
                     the end"
                ))
            }
            Check::NonZeroStep { slice: true } => {
                Failure::Message("slice step cannot be zero".to_owned())
            }
            Check::SliceInBounds {
                dimension,
                start,
                stop,
                length,
            } => Failure::Slice {
                start: self.value(start)?.0,
                stop: self.value(stop)?.0,
                dimension: *dimension,
                length: self.value(length)?.0,
            },
            Check::NoPowerOverflow => Failure::Message("integer overflow in `**`".to_owned()),
            Check::NonZeroStep { slice: false } => {
                Failure::Message("`range` step is zero".to_owned())
            }
            Check::NonNegativeExponent { exponent } => {
                let (exponent, ty) = self.value(exponent)?;
                Failure::Exponent {
                    exponent: self.widen(&exponent, ty)?,
                }
            }
            Check::Assertion { message } => self.assertion_failure(message.as_ref())?,
            Check::KeyPresent { key } => {
                let (text, _) = self.value(key)?;
                let (bytes, length) = self.text_parts(&text);
                Failure::Key { bytes, length }
            }
            Check::ItemPresent { value } => {
                let (text, _) = self.value(value)?;
                let (bytes, length) = self.text_parts(&text);
                Failure::Item { bytes, length }
            }
            Check::ElementPresent { element } => {
                let (text, _) = self.value(element)?;
                let (bytes, length) = self.text_parts(&text);
                Failure::Element { bytes, length }
            }
            Check::NotEmpty { list } => {
                let call = self.constants.source(self.span);
                let sequence = if *list { "list" } else { "array" };
                Failure::Message(format!("`{call}` of an empty {sequence}"))
            }
            Check::SameLength {
                dimension,
                expected,
                found,
            } => Failure::Length {
                dimension: *dimension,
                expected: self.value(expected)?.0,
                found: self.value(found)?.0,
            },
            Check::UnpackLength { expected, found } => Failure::Unpack {
                expected: *expected,
                found: self.value(found)?.0,
            },
            Check::SteppedSliceLength { expected, found } => Failure::SteppedSlice {
                expected: self.value(expected)?.0,
                found: self.value(found)?.0,
            },
            Check::ReshapeSize { size, elements } => Failure::Reshape {
                size: self.value(size)?.0,
                elements: self.value(elements)?.0,
            },
            Check::IndexInBounds {
                dimension,
                index,
                length,
            } => {
                let (index, ty) = self.value(index)?;
                Failure::Index {
                    index: self.widen(&index, ty)?,
                    dimension: *dimension,
                    length: self.value(length)?.0,
                }
            }
        })
    }
}

/// The call a failed check makes, for `failure` at the location constant `location`: the
/// instruction and the runtime function's symbol and declaration.
pub(crate) fn call(
    constants: &mut Constants<'_>,
    failure: &Failure,
    location: &str,
) -> (String, &'static str, &'static str) {
    match failure {
        Failure::Message(message) => {
            let text = constants.bytes(message.as_bytes());
            panic_with(&text, &message.len().to_string(), location)
        }
        Failure::Text { bytes, length } => panic_with(bytes, length, location),
        Failure::Index {
            index,
            dimension,
            length,
        } => (
            format!(
                "call void @baryon_rt_panic_index(i64 {index}, i32 {dimension}, i64 {length}, \
                 ptr {location})"
            ),
            "baryon_rt_panic_index",
            "declare void @baryon_rt_panic_index(i64, i32, i64, ptr) \
             cold nomerge noreturn nounwind",
        ),
        Failure::Slice {
            start,
            stop,
            dimension,
            length,
        } => (
            format!(
                "call void @baryon_rt_panic_slice(i64 {start}, i64 {stop}, i32 {dimension}, \
                 i64 {length}, ptr {location})"
            ),
            "baryon_rt_panic_slice",
            "declare void @baryon_rt_panic_slice(i64, i64, i32, i64, ptr) \
             cold nomerge noreturn nounwind",
        ),
        Failure::Length {
            dimension,
            expected,
            found,
        } => (
            format!(
                "call void @baryon_rt_panic_length_mismatch(i32 {dimension}, i64 {expected}, \
                 i64 {found}, ptr {location})"
            ),
            "baryon_rt_panic_length_mismatch",
            "declare void @baryon_rt_panic_length_mismatch(i32, i64, i64, ptr) \
             cold nomerge noreturn nounwind",
        ),
        Failure::Reshape { size, elements } => (
            format!(
                "call void @baryon_rt_panic_reshape(i64 {size}, i64 {elements}, ptr {location})"
            ),
            "baryon_rt_panic_reshape",
            "declare void @baryon_rt_panic_reshape(i64, i64, ptr) cold nomerge noreturn nounwind",
        ),
        Failure::Unpack { expected, found } => (
            format!(
                "call void @baryon_rt_panic_unpack(i32 {expected}, i64 {found}, ptr {location})"
            ),
            "baryon_rt_panic_unpack",
            "declare void @baryon_rt_panic_unpack(i32, i64, ptr) cold nomerge noreturn nounwind",
        ),
        Failure::SteppedSlice { expected, found } => (
            format!(
                "call void @baryon_rt_panic_stepped_slice(i64 {expected}, i64 {found}, \
                 ptr {location})"
            ),
            "baryon_rt_panic_stepped_slice",
            "declare void @baryon_rt_panic_stepped_slice(i64, i64, ptr) \
             cold nomerge noreturn nounwind",
        ),
        Failure::Key { bytes, length } => (
            format!("call void @baryon_rt_panic_key(ptr {bytes}, i64 {length}, ptr {location})"),
            "baryon_rt_panic_key",
            "declare void @baryon_rt_panic_key(ptr, i64, ptr) cold nomerge noreturn nounwind",
        ),
        Failure::Item { bytes, length } => (
            format!("call void @baryon_rt_panic_item(ptr {bytes}, i64 {length}, ptr {location})"),
            "baryon_rt_panic_item",
            "declare void @baryon_rt_panic_item(ptr, i64, ptr) cold nomerge noreturn nounwind",
        ),
        Failure::Element { bytes, length } => (
            format!(
                "call void @baryon_rt_panic_element(ptr {bytes}, i64 {length}, ptr {location})"
            ),
            "baryon_rt_panic_element",
            "declare void @baryon_rt_panic_element(ptr, i64, ptr) cold noreturn nounwind",
        ),
        Failure::Exponent { exponent } => (
            format!("call void @baryon_rt_panic_exponent(i64 {exponent}, ptr {location})"),
            "baryon_rt_panic_exponent",
            "declare void @baryon_rt_panic_exponent(i64, ptr) cold nomerge noreturn nounwind",
        ),
    }
}

/// The call that prints the `length` bytes at `bytes` as the panic's message, for [`call`].
fn panic_with(bytes: &str, length: &str, location: &str) -> (String, &'static str, &'static str) {
    (
        format!("call void @baryon_rt_panic(ptr {bytes}, i64 {length}, ptr {location})"),
        "baryon_rt_panic",
        "declare void @baryon_rt_panic(ptr, i64, ptr) cold nomerge noreturn nounwind",
    )
}

/// How an operator is written in source, for a message such as "integer overflow in `+`".
pub(crate) fn symbol(operator: mir::BinaryOperator) -> &'static str {
    use mir::BinaryOperator as Operator;
    match operator {
        Operator::Add => "+",
        Operator::Subtract => "-",
        Operator::Multiply => "*",
        Operator::Divide => "/",
        Operator::FloorDivide => "//",
        Operator::Remainder => "%",
        Operator::Power => "**",
        Operator::BitAnd => "&",
        Operator::BitOr => "|",
        Operator::BitXor => "^",
        Operator::ShiftLeft => "<<",
        Operator::ShiftRight => ">>",
        Operator::Equal => "==",
        Operator::NotEqual => "!=",
        Operator::Less => "<",
        Operator::LessEqual => "<=",
        Operator::Greater => ">",
        Operator::GreaterEqual => ">=",
    }
}
