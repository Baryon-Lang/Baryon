//! What an [`Assert`](crate::TerminatorKind::Assert) checks: each [`Check`] names the
//! condition and carries the operands its panic message needs.

use crate::{BinaryOperator, Operand};

/// What an [`Assert`](crate::TerminatorKind::Assert) checks, for the panic message.
#[derive(Clone, Debug, PartialEq, Eq, salsa::SalsaValue)]
pub enum Check<'db> {
    /// An array index is below its dimension's length and not negative (decision 0010).
    IndexInBounds {
        /// The dimension indexed, 0 for the outermost, so the panic message can name it.
        dimension: u32,
        /// The index.
        index: Operand<'db>,
        /// The dimension's length.
        length: Operand<'db>,
    },
    /// A slice's range lies within its dimension (language reference, "Arrays", "Slicing"):
    /// `start` and `stop` are each from 0 to the length, and when the range takes any element
    /// its first, at `start`, is below the length. Python shortens such a slice; here it is
    /// the bug it usually is.
    SliceInBounds {
        /// The dimension sliced, 0 for the outermost, so the panic message can name it.
        dimension: u32,
        /// Where the range starts, as the program wrote it or its default.
        start: Operand<'db>,
        /// Where the range stops, as the program wrote it or its default.
        stop: Operand<'db>,
        /// The dimension's length.
        length: Operand<'db>,
    },
    /// An integer operation did not overflow.
    NoOverflow(BinaryOperator),
    /// An integer `**` did not overflow. Lowering writes integer `x ** n` as repeated squaring,
    /// whose multiplications each carry this check, so the panic names the `**` the program
    /// wrote rather than a `*` it did not.
    NoPowerOverflow,
    /// A divisor is not zero.
    NonZeroDivisor,
    /// The step of a `range` or a slice is not zero, which Python reports as a `ValueError`:
    /// `range() arg 3 must not be zero`, or `slice step cannot be zero`. Lowering writes it only
    /// for a step that is not a constant; a constant zero is reported when building.
    NonZeroStep {
        /// Whether the step is a slice's, `a[::k]`, rather than a `range`'s, which picks the
        /// panic message.
        slice: bool,
    },
    /// The count of an integer shift, `x << n` or `x >> n`, is zero or more, as Python requires:
    /// a negative count raises `ValueError: negative shift count` there (roadmap 1.9.440). It
    /// panics in every build, as a zero divisor does, since no result would be right.
    NonNegativeShift,
    /// The exponent of an integer `**` is zero or more: a negative exponent would need a
    /// fraction, which an integer cannot hold (language reference, "Errors and panics").
    NonNegativeExponent {
        /// The exponent, which the panic message names.
        exponent: Operand<'db>,
    },
    /// Two arrays combined fit together in one dimension: the same length, for `a.dot(b)` and
    /// `@`; the same length or 1, for whole-array arithmetic, which broadcasts (roadmap 3.9).
    /// The stage that writes the check computes its condition; the panic message names both
    /// lengths.
    SameLength {
        /// The dimension, 0 for the outermost; for broadcasting, the result's dimension.
        dimension: u32,
        /// The length the first array has; for broadcasting, the length the result has.
        expected: Operand<'db>,
        /// The length this array has.
        found: Operand<'db>,
    },
    /// The length a struct's `__len__` gives `len(x)` is zero or more, as Python requires: a
    /// negative one raises `ValueError` there (decision 0101). The panic message quotes the
    /// call from the source.
    NonNegativeLength,
    /// A computed `start` or `stop` of a range in the index of a struct of the program's own,
    /// `x[n - 5:]`, is zero or more: only a literal such as `-1` counts from the end, as in a
    /// range of an array (decision 0101). The panic message quotes the bound from the source.
    NonNegativeBound,
    /// A program's `assert` statement holds. A failure is reported as Python reports it, with
    /// the message's value when the statement has a message (roadmap 1.7.44).
    Assertion {
        /// The panic's message written in full, `assertion failed: ` and the value of the
        /// statement's message as `print` writes it, a `str`. The stage that writes the check
        /// builds it only on the failing path, so an assertion that holds computes nothing.
        /// `None` for an assertion without a message: the panic quotes the condition.
        message: Option<Operand<'db>>,
    },
    /// An array reduced by `a.min()` or `a.max()`, or a list reduced by `min(values)` or
    /// `max(values)`, has at least one element, since there is no smallest or largest of none.
    /// The panic message quotes the call from the source and names the kind of sequence.
    NotEmpty {
        /// Whether the sequence is a list rather than an array.
        list: bool,
    },
    /// The lengths `a.reshape(shape)` gives hold as many elements as the array has, as `NumPy`
    /// requires (decision 0074). The stage that writes the check computes its condition; the
    /// panic message names both counts.
    ReshapeSize {
        /// The number of elements the array has.
        size: Operand<'db>,
        /// The number of elements the new shape holds, the product of its lengths.
        elements: Operand<'db>,
    },
    /// A `list` unpacked into names, `a, b = xs`, has as many elements as there are names, as
    /// Python requires with a `ValueError` (roadmap 1.9.428). The stage that writes the check
    /// computes its condition; the panic message names both counts.
    UnpackLength {
        /// The number of names.
        expected: u32,
        /// The number of elements the list has.
        found: Operand<'db>,
    },
    /// The `list` assigned to a list slice with a step, `xs[::2] = ys`, has as many elements as
    /// the slice takes, as Python requires with a `ValueError` (roadmap 1.7.55). The stage that
    /// writes the check computes its condition; the panic message names both counts.
    SteppedSliceLength {
        /// The number of elements the slice takes.
        expected: Operand<'db>,
        /// The number of elements assigned.
        found: Operand<'db>,
    },
    /// A key looked up with `d[k]` or `d.pop(k)` is in the `dict` (decision 0035). A missing key
    /// panics rather than raising `KeyError`, as an index out of range does.
    KeyPresent {
        /// The key, written as Python's `repr` writes it, such as `'Ar'` or `(1, 2)`: a `str`
        /// the panic message names. The stage that writes the check builds it only on the
        /// failing path, so a lookup that succeeds formats nothing.
        key: Operand<'db>,
    },
    /// The value of `xs.remove(value)` or `xs.index(value)` is in the `list` (roadmap 1.7.58). A
    /// missing one panics rather than raising `ValueError`, as a missing key does.
    ItemPresent {
        /// The value, written as Python's `repr` writes it: a `str` the panic message starts
        /// with, built only on the failing path, as the text of [`Check::KeyPresent`] is.
        value: Operand<'db>,
    },
    /// The element of `s.remove(x)` is in the `set` (roadmap 1.7.97). A missing one panics rather
    /// than raising `KeyError`, as a missing key of a `dict` does.
    ElementPresent {
        /// The element, written as Python's `repr` writes it: a `str` the panic message starts
        /// with, built only on the failing path, as the text of [`Check::KeyPresent`] is.
        element: Operand<'db>,
    },
}

impl<'db> Check<'db> {
    /// The operands the check's panic message reports, in order; empty for checks that report
    /// none. Passes that visit every operand of a body use it so a new check cannot be missed.
    #[must_use]
    pub fn operands(&self) -> Vec<&Operand<'db>> {
        match self {
            Self::IndexInBounds { index, length, .. } => vec![index, length],
            Self::SliceInBounds {
                start,
                stop,
                length,
                ..
            } => vec![start, stop, length],
            Self::SameLength {
                expected, found, ..
            }
            | Self::SteppedSliceLength { expected, found } => vec![expected, found],
            Self::NonNegativeExponent { exponent } => vec![exponent],
            Self::KeyPresent { key: text }
            | Self::ItemPresent { value: text }
            | Self::ElementPresent { element: text } => vec![text],
            Self::Assertion { message } => message.iter().collect(),
            Self::UnpackLength { found, .. } => vec![found],
            Self::ReshapeSize { size, elements } => vec![size, elements],
            Self::NoOverflow(_)
            | Self::NoPowerOverflow
            | Self::NonZeroDivisor
            | Self::NonNegativeShift
            | Self::NonNegativeLength
            | Self::NonNegativeBound
            | Self::NonZeroStep { .. }
            | Self::NotEmpty { .. } => Vec::new(),
        }
    }

    /// Whether the check is an integer overflow check, which a release build leaves out so the
    /// result wraps (decision 0030).
    ///
    /// # Example
    ///
    /// ```
    /// use mir::{BinaryOperator, Check};
    ///
    /// assert!(Check::NoOverflow(BinaryOperator::Add).is_overflow());
    /// assert!(Check::NoPowerOverflow.is_overflow());
    /// assert!(!Check::NonZeroStep { slice: false }.is_overflow());
    /// ```
    #[must_use]
    pub fn is_overflow(&self) -> bool {
        matches!(self, Self::NoOverflow(_) | Self::NoPowerOverflow)
    }

    /// The operands the check reports, to change in place, in the order of
    /// [`operands`](Self::operands).
    pub fn operands_mut(&mut self) -> Vec<&mut Operand<'db>> {
        match self {
            Self::IndexInBounds { index, length, .. } => vec![index, length],
            Self::SliceInBounds {
                start,
                stop,
                length,
                ..
            } => vec![start, stop, length],
            Self::SameLength {
                expected, found, ..
            }
            | Self::SteppedSliceLength { expected, found } => vec![expected, found],
            Self::NonNegativeExponent { exponent } => vec![exponent],
            Self::KeyPresent { key: text }
            | Self::ItemPresent { value: text }
            | Self::ElementPresent { element: text } => vec![text],
            Self::Assertion { message } => message.iter_mut().collect(),
            Self::UnpackLength { found, .. } => vec![found],
            Self::ReshapeSize { size, elements } => vec![size, elements],
            Self::NoOverflow(_)
            | Self::NoPowerOverflow
            | Self::NonZeroDivisor
            | Self::NonNegativeShift
            | Self::NonNegativeLength
            | Self::NonNegativeBound
            | Self::NonZeroStep { .. }
            | Self::NotEmpty { .. } => Vec::new(),
        }
    }
}
