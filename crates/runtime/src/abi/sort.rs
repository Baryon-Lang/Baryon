//! The functions compiled code calls for `sorted(values)` and `round(x, digits)` (roadmap
//! 1.13.13).
//!
//! Sorting takes the list's elements in place, as their address and count. Numbers and `bool`s
//! go through one function that takes the element type as one of the `ELEMENT_*` constants of
//! the `print_array` module; `str`s have their own, since each is two words that point to its
//! bytes. Every sort gives the stable order, as Python's does: equal elements keep their order,
//! also when `reverse` is set. Equal integers have the same bits, and so do equal floats but for
//! `-0.0` and `0.0`, so a list of them needs no stable sort to be in that order (roadmap 1.14.68).
//!
//! Floats sort with every NaN last, in either direction, as `numpy.sort` puts them (chief designer,
//! 2026-11-10). Python's order with a NaN depends on where the NaN starts. `-0.0` and `0.0` are
//! equal, so they keep their order.

use super::print_array::{
    ELEMENT_BOOL, ELEMENT_F32, ELEMENT_F64, ELEMENT_I8, ELEMENT_I16, ELEMENT_I32, ELEMENT_I64,
    ELEMENT_U8, ELEMENT_U16, ELEMENT_U32, ELEMENT_U64,
};
use crate::length_word::{byte_count, no_bytes};
use crate::panic::{Failure, panic};
use crate::radix::{self, Keyed};
use crate::sort_doubles;
use std::cmp::Ordering;
use std::ffi::c_void;

/// Sorts the `count` elements at `values` in place, from the smallest, or from the largest when
/// `reverse`. `element` is the element type, one of the `ELEMENT_*` constants for a `bool`, an
/// integer or a float; a complex number has no order.
///
/// Cost: O(n log n) comparisons, and no buffer. More than 64 `f64`s in no order take the sort of
/// the `sort_doubles` module, on every core when there are very many, and many `f32`s the `radix`
/// sort, with a buffer of as many. Up to 64 floats with a NaN or `-0.0` among them, and a few
/// sorted pieces one after the other, take a stable merge sort, with a buffer of half the elements.
/// That is O(n) comparisons for a sorted list with one more at its end; `f64`s take it only where
/// `sort_doubles::fewest_pieces` says that it is the faster one.
///
/// # Safety
///
/// `values` points to `count` initialized elements of the type `element` names, which nothing
/// else reads or writes during the call, or `count` is 0 or less.
///
/// # Panics
///
/// When `element` names no type with an order, which is a bug in the compiler.
///
/// # Example
///
/// ```
/// let mut values = [3.0_f64, f64::NAN, -1.0, 2.0];
/// // SAFETY: the pointer and count are an array's.
/// unsafe { runtime::baryon_rt_sort(values.as_mut_ptr().cast(), 4, runtime::ELEMENT_F64, true) };
/// assert_eq!(values[..3], [3.0, 2.0, -1.0]);
/// assert!(values[3].is_nan());
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_sort(
    values: *mut c_void,
    count: i64,
    element: u32,
    reverse: bool,
) {
    /// Sorts the elements as `T`, ordered by `Ord`.
    ///
    /// # Safety
    ///
    /// As for [`baryon_rt_sort`], with `T` the element type.
    unsafe fn sort<T: Ord>(values: *mut c_void, count: i64, reverse: bool) {
        // SAFETY: the caller guarantees `count` initialized `T`s at `values`, unaliased.
        let values = unsafe { elements(values.cast::<T>(), count) };
        match radix::pieces(values) {
            0 | 1 => {} // sorted already, or the other way round
            2..radix::MANY_PIECES => values.sort(),
            _ => values.sort_unstable(),
        }
        if (values.first() > values.last()) != reverse {
            values.reverse();
        }
    }
    // Each arm reads the elements as the type `element` names, as the caller guarantees they
    // are; a `bool` is one byte holding 0 or 1, ordered as a `u8`.
    match element {
        // SAFETY: as the comment above says, for each arm.
        ELEMENT_BOOL | ELEMENT_U8 => unsafe { sort::<u8>(values, count, reverse) },
        // SAFETY: as above.
        ELEMENT_I8 => unsafe { sort::<i8>(values, count, reverse) },
        // SAFETY: as above.
        ELEMENT_I16 => unsafe { sort::<i16>(values, count, reverse) },
        // SAFETY: as above.
        ELEMENT_I32 => unsafe { sort::<i32>(values, count, reverse) },
        // SAFETY: as above.
        ELEMENT_I64 => unsafe { sort::<i64>(values, count, reverse) },
        // SAFETY: as above.
        ELEMENT_U16 => unsafe { sort::<u16>(values, count, reverse) },
        // SAFETY: as above.
        ELEMENT_U32 => unsafe { sort::<u32>(values, count, reverse) },
        // SAFETY: as above.
        ELEMENT_U64 => unsafe { sort::<u64>(values, count, reverse) },
        // SAFETY: as above.
        ELEMENT_F32 => sort_floats(
            unsafe { elements(values.cast::<f32>(), count) },
            reverse,
            radix::MANY_PIECES,
            sort_singles,
        ),
        ELEMENT_F64 => {
            // SAFETY: as above.
            let values = unsafe { elements(values.cast::<f64>(), count) };
            let many_pieces = sort_doubles::fewest_pieces(values.len());
            sort_floats(values, reverse, many_pieces, sort_doubles::sort);
        }
        _ => panic(
            Failure::Message("sorting an element type with no order"),
            None,
        ),
    }
}

/// Sorts the `count` `str`s at `values` in place, by code point with a prefix first, as Python
/// orders them, from the smallest or, when `reverse`, from the largest. Each `str` is two words
/// (decision 0022): the address of its bytes, then its length, whose top bit says the bytes are
/// not owned. Only the two words move; the bytes stay where they are.
///
/// # Safety
///
/// `values` points to `count` initialized `str` values, each pointing to as many readable bytes
/// as its length says with the top bit masked off, which nothing else reads or writes during the
/// call, or `count` is 0 or less.
///
/// # Example
///
/// ```
/// let words = ["neon", "argon", "\u{c5}ngstr\u{f6}m", "ar"];
/// let mut values = words.map(|word| [word.as_ptr() as u64, word.len() as u64 | 1 << 63]);
/// // SAFETY: the pointer and count are an array's, and each value borrows a constant.
/// unsafe { runtime::baryon_rt_sort_str(values.as_mut_ptr().cast(), 4, false) };
/// let first: Vec<u64> = values.iter().map(|value| value[1] & !(1 << 63)).collect();
/// assert_eq!(first, [2, 5, 4, 10]);
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_sort_str(values: *mut c_void, count: i64, reverse: bool) {
    // SAFETY: the caller's guarantees are this function's.
    unsafe { sort_texts(values, count, reverse, Ord::cmp) };
}

/// Sorts the `count` `pathlib.Path`s at `values` in place, part by part as Python orders them, so
/// `a/b` comes before `a-b`; from the smallest or, when `reverse`, from the largest. A `Path` is
/// its text, a `str`.
///
/// # Safety
///
/// As [`baryon_rt_sort_str`]'s.
///
/// # Example
///
/// ```
/// let paths = ["a-b", "a/c", "a"];
/// let mut values = paths.map(|path| [path.as_ptr() as u64, path.len() as u64 | 1 << 63]);
/// // SAFETY: the pointer and count are an array's, and each value borrows a constant.
/// unsafe { runtime::baryon_rt_sort_paths(values.as_mut_ptr().cast(), 3, false) };
/// let sorted = [paths[2], paths[1], paths[0]].map(|path| path.as_ptr() as u64);
/// assert_eq!(values.map(|value| value[0]), sorted);
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_sort_paths(values: *mut c_void, count: i64, reverse: bool) {
    // SAFETY: the caller's guarantees are this function's.
    unsafe { sort_texts(values, count, reverse, crate::paths::order) };
}

/// Sorts the `count` `str`s at `values` stably by `order` of their bytes, or, when `reverse`, the
/// other way round.
///
/// # Safety
///
/// As [`baryon_rt_sort_str`]'s.
#[allow(unsafe_code, reason = "reads memory compiled code passes")]
unsafe fn sort_texts(
    values: *mut c_void,
    count: i64,
    reverse: bool,
    order: impl Fn(&[u8], &[u8]) -> Ordering,
) {
    // SAFETY: the caller guarantees `count` initialized `str` values, unaliased.
    let values = unsafe { elements(values.cast::<Text>(), count) };
    let order = |a: &Text, b: &Text| {
        // SAFETY: the caller guarantees each value's bytes are readable.
        let (a, b) = (unsafe { a.bytes() }, unsafe { b.bytes() });
        order(a, b)
    };
    if reverse {
        values.sort_by(|a, b| order(b, a));
    } else {
        values.sort_by(order);
    }
}

/// A `str` value as compiled code holds it (decision 0022).
#[repr(C)]
struct Text {
    /// The address of the UTF-8 bytes.
    bytes: *const u8,
    /// The length word: the number of bytes, and two flags above it.
    length: u64,
}

impl Text {
    /// The text's bytes.
    ///
    /// # Safety
    ///
    /// `bytes` points to as many readable bytes as `length` says, with its flags masked off,
    /// that stay readable while the slice lives.
    #[allow(unsafe_code, reason = "reads memory compiled code passes")]
    unsafe fn bytes(&self) -> &[u8] {
        let length = byte_count(self.length);
        if length == 0 {
            return no_bytes();
        }
        // SAFETY: the caller guarantees `length` readable bytes at `bytes`.
        unsafe { std::slice::from_raw_parts(self.bytes, length) }
    }
}

/// So few floats that no sorted pieces among them make a merge sort the faster one, and no other
/// sort is faster than putting each in its place among the ones before it.
const SHORT: usize = 64;

/// Sorts `values` stably from the smallest, or from the largest when `reverse`, with every NaN
/// last either way. Fewer sorted pieces than `many_pieces` are joined by comparing them, and many
/// floats in no order go to `unordered`, which gives the same result in less time.
fn sort_floats<T: Keyed>(
    values: &mut [T],
    reverse: bool,
    many_pieces: usize,
    unordered: fn(&mut [T], bool),
) {
    if values.len() <= SHORT {
        return sort_few(values, reverse);
    }
    let pieces = radix::pieces(values);
    if pieces == 1 && !reverse && values.first() <= values.last() {
        // One rising piece is in order: a NaN or a fall would have ended it.
    } else if pieces < many_pieces {
        compare_floats(values, reverse);
    } else {
        unordered(values, reverse);
    }
}

/// Sorts `values` as [`sort_floats`] does: floats with a NaN or `-0.0` among them by comparing
/// them, and the others, whose equal ones cannot be told apart, by a sort that need not be stable,
/// which takes half the time.
fn sort_few<T: Keyed>(values: &mut [T], reverse: bool) {
    if values.iter().all(|value| value.told_by_value()) {
        values.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
        if reverse {
            values.reverse();
        }
    } else {
        compare_floats(values, reverse);
    }
}

/// Sorts `values`, in no order, as [`sort_floats`] does: many by their bits.
fn sort_singles(values: &mut [f32], reverse: bool) {
    if radix::pays(values) {
        radix::sort(values, reverse);
    } else {
        sort_few(values, reverse);
    }
}

/// Sorts `values` as [`sort_floats`] does, by comparing them.
fn compare_floats<T: PartialOrd>(values: &mut [T], reverse: bool) {
    #[expect(clippy::eq_op, reason = "`x != x` holds only for NaN")]
    let is_nan = |x: &T| x != x;
    values.sort_by(|a, b| match (is_nan(a), is_nan(b)) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => {
            let order = a.partial_cmp(b).unwrap_or(Ordering::Equal);
            if reverse { order.reverse() } else { order }
        }
    });
}

/// The `count` values at `values` as a mutable slice, empty for a count of 0 or less.
///
/// # Safety
///
/// `values` points to `count` initialized values that nothing else reads or writes while the
/// slice lives, or `count` is 0 or less.
#[allow(unsafe_code, reason = "reads memory compiled code passes")]
unsafe fn elements<'a, T>(values: *mut T, count: i64) -> &'a mut [T] {
    match usize::try_from(count) {
        Ok(count) if count > 0 => {
            // SAFETY: the caller guarantees `count` initialized, unaliased values.
            unsafe { std::slice::from_raw_parts_mut(values, count) }
        }
        _ => &mut [],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sorts `values` of the type `element` names through the exported function.
    #[allow(unsafe_code, reason = "calls the exported function")]
    fn sorted<T: Copy>(mut values: Vec<T>, element: u32, reverse: bool) -> Vec<T> {
        let count = i64::try_from(values.len()).unwrap_or(0);
        // SAFETY: the pointer and count are the vector's, and `T` is the type `element` names.
        unsafe { baryon_rt_sort(values.as_mut_ptr().cast(), count, element, reverse) };
        values
    }

    #[test]
    fn integers_sort_both_ways() {
        assert_eq!(
            sorted(vec![3_i64, -1, 2, -1], ELEMENT_I64, false),
            [-1, -1, 2, 3]
        );
        assert_eq!(sorted(vec![3_u8, 200, 0], ELEMENT_U8, true), [200, 3, 0]);
        assert_eq!(
            sorted(vec![5_i8, -128, 127], ELEMENT_I8, false),
            [-128, 5, 127]
        );
        assert_eq!(
            sorted(Vec::<i32>::new(), ELEMENT_I32, false),
            Vec::<i32>::new()
        );
    }

    #[test]
    fn floats_put_nan_last_and_keep_equal_zeros_in_order() {
        let ascending = sorted(vec![f64::NAN, 1.0, -0.0, 0.0, -2.5], ELEMENT_F64, false);
        assert_eq!(ascending[..4], [-2.5, -0.0, 0.0, 1.0]);
        assert!(ascending[1].is_sign_negative() && ascending[2].is_sign_positive());
        assert!(ascending[4].is_nan());
        let descending = sorted(vec![1.0_f32, f32::NAN, 3.0], ELEMENT_F32, true);
        assert_eq!(descending[..2], [3.0, 1.0]);
        assert!(descending[2].is_nan());
    }

    #[test]
    fn many_floats_sort_by_their_bits_as_by_comparisons() {
        // Every kind of float, in no order: a multiplicative generator's bits, of which one in
        // eight becomes a zero, an infinity or a NaN of either sign.
        let special = [
            0.0,
            -0.0,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
            -f64::NAN,
        ];
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let values: Vec<f64> = (0..20_000)
            .map(|index| {
                state = state.wrapping_mul(0xD134_2543_DE82_EF95).wrapping_add(1);
                if index % 8 == 0 {
                    special[index / 8 % 6]
                } else {
                    f64::from_bits(state)
                }
            })
            .collect();
        #[expect(clippy::cast_possible_truncation, reason = "any `f32` serves")]
        let short: Vec<f32> = values.iter().map(|&value| (value % 1e30) as f32).collect();
        assert!(radix::pays(&values) && radix::pays(&short));
        for reverse in [false, true] {
            let mut compared = values.clone();
            compare_floats(&mut compared, reverse);
            let bits = |values: Vec<f64>| values.into_iter().map(f64::to_bits).collect::<Vec<_>>();
            let by_bits = sorted(values.clone(), ELEMENT_F64, reverse);
            assert_eq!(bits(by_bits), bits(compared));
            let mut compared = short.clone();
            compare_floats(&mut compared, reverse);
            let bits = |values: Vec<f32>| values.into_iter().map(f32::to_bits).collect::<Vec<_>>();
            let by_bits = sorted(short.clone(), ELEMENT_F32, reverse);
            assert_eq!(bits(by_bits), bits(compared));
        }
    }

    #[test]
    fn numbers_sort_as_a_stable_sort_puts_them() {
        let steps = (0..2000_u64).map(|at| at.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let mut whole: Vec<i64> = steps.map(|bits| bits.cast_signed() >> 40).collect();
        whole.extend([i64::MIN, -1, 0, 1, i64::MAX]);
        let mut floats: Vec<f64> = (0..2000).map(|at| f64::from(at * 7 % 1000 - 500)).collect();
        floats.extend([f64::INFINITY, 5e-324, -5e-324, f64::NEG_INFINITY]);
        assert!(floats.iter().all(|value| value.told_by_value()));
        for count in [0, 1, 9, 40, 1000, 2004] {
            for reverse in [false, true] {
                let some = whole[2005 - count..].to_vec();
                let mut compared = some.clone();
                compared.sort_by(|a, b| if reverse { b.cmp(a) } else { a.cmp(b) });
                assert_eq!(sorted(some, ELEMENT_I64, reverse), compared);
                let mut some = floats[2004 - count..].to_vec();
                for last in [None, Some(-0.0), Some(f64::NAN)] {
                    some.extend(last);
                    let mut compared = some.clone();
                    compare_floats(&mut compared, reverse);
                    let bits = |values: Vec<f64>| -> Vec<u64> {
                        values.into_iter().map(f64::to_bits).collect()
                    };
                    let result = sorted(some.clone(), ELEMENT_F64, reverse);
                    assert_eq!(bits(result), bits(compared));
                }
            }
        }
    }

    #[test]
    fn a_few_sorted_pieces_sort_as_a_stable_sort_puts_them() {
        let rising = |count: i64| (0..count).map(|at| at / 2 * 3);
        for count in [7, 70, 5000, 20_000] {
            let one_more: Vec<i64> = rising(count).chain([-1]).collect();
            let joined: Vec<i64> = rising(count).chain(rising(count)).collect();
            let turned: Vec<i64> = joined.iter().rev().copied().collect();
            let peak: Vec<i64> = rising(count).chain(rising(count).rev()).collect();
            assert_eq!(radix::pieces(&one_more), 2);
            assert_eq!(radix::pieces(&joined), 2);
            for values in [rising(count).collect(), one_more, joined, turned, peak] {
                #[expect(clippy::cast_precision_loss, reason = "all are small")]
                let floats: Vec<f64> = values.iter().map(|&value| value as f64 - 6.0).collect();
                for reverse in [false, true] {
                    let mut compared = values.clone();
                    compared.sort_by(|a, b| if reverse { b.cmp(a) } else { a.cmp(b) });
                    assert_eq!(sorted(values.clone(), ELEMENT_I64, reverse), compared);
                    let mut compared = floats.clone();
                    compare_floats(&mut compared, reverse);
                    assert_eq!(sorted(floats.clone(), ELEMENT_F64, reverse), compared);
                }
            }
        }
    }

    #[test]
    fn sorted_pieces_keep_their_zeros_and_nans_in_order() {
        let payload = f64::from_bits(f64::NAN.to_bits() | 1);
        for pieces in 1..9_u32 {
            for size in [70, 1000, 40_000] {
                // -5 to 5 and more, each twice: the zeros of each piece are `-0.0` and `0.0`.
                let values: Vec<f64> = (0..pieces * size)
                    .map(|at| match at % size {
                        10 => -0.0,
                        place if place == size - 1 && at % 2 == 0 => payload,
                        place if place == size - 1 => f64::NAN,
                        place => f64::from(place / 2) - 5.0,
                    })
                    .collect();
                for reverse in [false, true] {
                    let mut compared = values.clone();
                    compare_floats(&mut compared, reverse);
                    let bits = |values: Vec<f64>| -> Vec<u64> {
                        values.into_iter().map(f64::to_bits).collect()
                    };
                    let result = sorted(values.clone(), ELEMENT_F64, reverse);
                    assert_eq!(bits(result), bits(compared), "{pieces}, {size}, {reverse}");
                }
            }
        }
    }

    #[test]
    fn floats_already_in_order_are_compared() {
        let rising: Vec<f64> = (0..10_000).map(f64::from).collect();
        let falling: Vec<f64> = rising.iter().rev().copied().collect();
        assert!(!radix::pays(&rising) && !radix::pays(&falling));
        assert_eq!(sorted(falling, ELEMENT_F64, false), rising);
    }
}
