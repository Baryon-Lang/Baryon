//! What to do about a panic: the `note:` that ends its report.
//!
//! The message names the values and the backtrace says where. Someone who comes from Python can
//! still be left with a question, such as which indices would have been right or why `d[k]` cannot
//! be caught, and the note answers it. It is the report's last line, which a terminal leaves in
//! view under a long backtrace. A failure whose message says it all has none.

use crate::panic::Failure;

/// The note for `failure`, without `note: `, or `None` when its message says it all.
pub(crate) fn note(failure: Failure<'_>) -> Option<String> {
    Some(match failure {
        Failure::Message(text) if text.starts_with("integer overflow in") => {
            "the result does not fit in the integer's type; an `int` goes up to \
             9223372036854775807, and a `float` goes further, with about 16 digits"
                .to_owned()
        }
        Failure::Message(text) if text.starts_with("the value does not fit in") => {
            "it is too small or too large for that type, or it is NaN; print it on the line before \
             to see it"
                .to_owned()
        }
        Failure::Message("integer division by zero") => {
            "this cannot be caught with `try`; test the divisor first, as in `if n != 0:`"
                .to_owned()
        }
        Failure::IndexOutOfRange { length: 0, .. } => {
            "it has no elements, so no index is right; test its length first".to_owned()
        }
        Failure::IndexOutOfRange { index, length, .. } if index < 0 => format!(
            "the indices go from 0 to {}; only a negative number written out, as in `a[-1]`, counts \
             from the end, not one the program works out",
            length - 1
        ),
        Failure::IndexOutOfRange { length, .. } => {
            format!("the indices go from 0 to {}", length - 1)
        }
        Failure::SliceOutOfRange { length, .. } => format!(
            "a slice stays between 0 and {length}, with its start not after its stop; it is not cut \
             short as in Python, so limit it yourself, as in `a[:min(n, len(a))]`"
        ),
        Failure::LengthMismatch { dimension: 0, .. } => {
            "dimension 0 is the first number of an array's `shape`; print the `shape` of both on the \
             line before to see them"
                .to_owned()
        }
        Failure::LengthMismatch { dimension, .. } => format!(
            "dimension {dimension} is number {} of an array's `shape`; print the `shape` of both on \
             the line before to see them. `a @ b` needs as many columns in `a` as rows in `b`",
            u64::from(dimension) + 1
        ),
        Failure::MissingKey { .. } => {
            "this cannot be caught with `try`; ask first with `if key in d:`, or use `d.get(key)`, \
             which gives `None` for a key that is not there"
                .to_owned()
        }
        Failure::MissingItem { .. } => {
            "this cannot be caught with `try`; ask first with `if value in values:`".to_owned()
        }
        Failure::MissingElement { .. } => {
            "`discard` removes an element only if it is there".to_owned()
        }
        Failure::NegativeExponent { .. } => {
            "the result would be a fraction; write the base as a `float`, as in `2.0 ** n`"
                .to_owned()
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The note for an index into the outermost dimension.
    fn index_note(index: i64, length: i64) -> Option<String> {
        note(Failure::IndexOutOfRange {
            index,
            dimension: 0,
            length,
        })
    }

    #[test]
    fn an_index_s_note_says_which_would_be_right() {
        assert_eq!(
            index_note(3, 3).as_deref(),
            Some("the indices go from 0 to 2")
        );
        assert_eq!(
            index_note(-1, 3).as_deref(),
            Some(
                "the indices go from 0 to 2; only a negative number written out, as in `a[-1]`, \
                 counts from the end, not one the program works out"
            )
        );
        assert_eq!(
            index_note(0, 0).as_deref(),
            Some("it has no elements, so no index is right; test its length first")
        );
    }

    #[test]
    fn a_length_s_note_places_the_dimension_in_the_shape() {
        let failure = Failure::LengthMismatch {
            dimension: 1,
            expected: 3,
            found: 2,
        };
        assert_eq!(
            note(failure).as_deref(),
            Some(
                "dimension 1 is number 2 of an array's `shape`; print the `shape` of both on the \
                 line before to see them. `a @ b` needs as many columns in `a` as rows in `b`"
            )
        );
    }

    #[test]
    fn a_message_of_the_program_s_own_has_no_note() {
        assert_eq!(note(Failure::Message("assertion failed: n > 0")), None);
    }
}
