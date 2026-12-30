//! Sorting many `f64`s in no order, on every core (roadmap 2.70).
//!
//! `abi::sort` hands over numbers that do not consist of a few sorted pieces, as
//! [`fewest_pieces`] counts them. The numbers that a comparison cannot tell apart are set aside
//! first: every NaN, and `-0.0` and `0.0`, which must keep their order. The others have one sorted
//! order, so any sort gives the same bits:
//!
//! - [`sort_lanes`] on a processor whose vector instructions it knows, the [`radix`] sort for
//!   thousands on another, and the standard library's for few.
//! - From [`SHARED`] numbers on, with several cores, they are divided into [`PARTS`] parts, each
//!   below the next, which the cores sort at the same time. To gather the parts costs one core
//!   more than it saves, so one core alone sorts the numbers as a whole.
//!
//! Neither the number of cores nor the processor changes the result.

use crate::memory;
use crate::parallel::{Apart, Chunk, in_loop, run};
use crate::radix::{self, Keyed};
use crate::sort_lanes;
use std::alloc::Layout;
use std::cmp::Ordering;
use std::ops::Range;

/// The fewest numbers worth sharing out among the cores, also where there are only two.
const SHARED: usize = 300_000;

/// The parts the numbers are divided into, a power of 2, and the pieces that are divided.
const PARTS: usize = 64;

/// The numbers looked at to find where one part ends and the next begins.
const SAMPLE: usize = 32 * PARTS;

/// The fewest numbers of which [`sort_lanes`] sorts two sorted pieces more slowly than a merge joins
/// them. Three pieces it sorts faster at any size.
const JOINED: usize = 30_000;

/// The fewest sorted pieces, one after the other, for which [`sort`] takes less time than joining
/// them does, among `count` numbers (roadmap 2.73).
pub(crate) fn fewest_pieces(count: usize) -> usize {
    match (sort_lanes::is_known(), count < JOINED) {
        (false, _) => radix::MANY_PIECES,
        (true, false) => 3,
        (true, true) => 2,
    }
}

/// Sorts `values` stably from the smallest, or from the largest when `reverse`, with every NaN last
/// either way.
///
/// Cost: O(n log n), on every core from [`SHARED`] numbers on, with a buffer of as many. NaNs and
/// zeros take a second buffer where there is a NaN or a `-0.0`.
pub(crate) fn sort(values: &mut [f64], reverse: bool) {
    if told(values) {
        sort_told(values);
        if reverse {
            values.reverse();
        }
        return;
    }
    let mut zeros = Vec::new();
    let mut missing = Vec::new();
    let mut kept = 0;
    for at in 0..values.len() {
        let value = values[at];
        if value.is_nan() {
            missing.push(value);
        } else if value == 0.0 {
            zeros.push(value);
        } else {
            values[kept] = value;
            kept += 1;
        }
    }
    sort_told(&mut values[..kept]);
    let below = values[..kept].partition_point(|&value| value < 0.0);
    values.copy_within(below..kept, below + zeros.len());
    let (numbers, rest) = values.split_at_mut(kept + zeros.len());
    if reverse {
        // Turned round with the others below, they are in their order again.
        zeros.reverse();
    }
    numbers[below..][..zeros.len()].copy_from_slice(&zeros);
    if reverse {
        numbers.reverse();
    }
    rest.copy_from_slice(&missing);
}

/// Whether comparing them tells each of `values` from every other. It looks at some at a time,
/// which the processor compares several at once, and stops after the first of them that has one
/// that is not.
fn told(values: &[f64]) -> bool {
    values.chunks(1024).all(|some| {
        some.iter()
            .fold(true, |told, one| told & one.told_by_value())
    })
}

/// Sorts `values`, each told from every other by comparing them, from the smallest.
fn sort_told(values: &mut [f64]) {
    let cores = || std::thread::available_parallelism().map_or(1, usize::from);
    if values.len() >= SHARED && !in_loop() && cores() > 1 {
        sort_shared(values);
    } else {
        sort_alone(values);
    }
}

/// [`sort_told`] on this core.
fn sort_alone(values: &mut [f64]) {
    if sort_lanes::sort(values) {
        return;
    }
    if radix::pays(values) {
        radix::sort(values, false);
    } else {
        values.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    }
}

/// [`sort_told`] on every core, or on this one where there is no memory for a buffer.
///
/// Each core puts the numbers of a piece in the order of their parts, which says how many of them
/// each part has. A part is then gathered from every piece, sorted in the buffer and copied back.
fn sort_shared(values: &mut [f64]) {
    let count = values.len();
    let size = count.div_ceil(PARTS);
    let layout = Layout::for_value(values);
    let Ok(block) = memory::allocate(layout) else {
        return sort_alone(values);
    };
    #[expect(
        clippy::cast_ptr_alignment,
        reason = "the block is aligned as `values` are"
    )]
    let buffer = Apart::new(block.as_ptr().cast::<f64>());
    let bounds = bounds(values);
    let mut cuts = vec![[0; PARTS + 1]; PARTS];
    let (all, all_cuts) = (
        Apart::new(values.as_mut_ptr()),
        Apart::new(cuts.as_mut_ptr()),
    );
    each(|piece| {
        let start = (piece * size).min(count);
        // SAFETY: the pieces do not overlap, and each is in the bounds of `values`.
        #[allow(unsafe_code, reason = "each core writes a piece of its own")]
        let values = unsafe { part(&all, start..(start + size).min(count)) };
        // SAFETY: as above, one element of `cuts` each.
        #[allow(unsafe_code, reason = "each core writes an element of its own")]
        let cuts = unsafe { part(&all_cuts, piece..piece + 1) };
        cuts[0][PARTS] = values.len();
        divide(values, 0, &bounds, &mut cuts[0]);
    });
    let mut starts = [0; PARTS + 1];
    for at in 0..PARTS {
        let held = cuts.iter().map(|cuts| cuts[at + 1] - cuts[at]);
        starts[at + 1] = starts[at] + held.sum::<usize>();
    }
    each(|at| {
        let (start, end) = (starts[at], starts[at + 1]);
        let mut next = start;
        for (piece, cuts) in values.chunks(size).zip(&cuts) {
            let from = &piece[cuts[at]..cuts[at + 1]];
            // SAFETY: the parts do not overlap, and `starts` has room in the buffer for each.
            #[allow(unsafe_code, reason = "each core writes a part of its own")]
            unsafe {
                buffer
                    .address()
                    .wrapping_add(next)
                    .copy_from_nonoverlapping(from.as_ptr(), from.len());
            }
            next += from.len();
        }
        // SAFETY: the loop above wrote every element of the part, which is this core's alone.
        #[allow(unsafe_code, reason = "each core sorts a part of its own")]
        sort_alone(unsafe { part(&buffer, start..end) });
    });
    let sorted = Apart::new(values.as_mut_ptr());
    each(|at| {
        let range = starts[at]..starts[at + 1];
        // SAFETY: as in the buffer, which has as many elements as `values`.
        #[allow(unsafe_code, reason = "each core writes a part of its own")]
        let to = unsafe { part(&sorted, range.clone()) };
        // SAFETY: the loop before this one wrote the buffer's elements.
        #[allow(unsafe_code, reason = "each core reads a part of its own")]
        to.copy_from_slice(unsafe { part(&buffer, range) });
    });
    // SAFETY: the block was allocated above with this layout, and nothing refers to it any more.
    #[allow(unsafe_code, reason = "frees the buffer")]
    unsafe {
        memory::deallocate(block, layout);
    }
}

/// The numbers that divide `values`, many, into parts of about the same size: the ones between
/// equal shares of a sample, from the smallest.
fn bounds(values: &[f64]) -> [f64; PARTS - 1] {
    let mut sample = [0.0; SAMPLE];
    for (at, one) in sample.iter_mut().enumerate() {
        *one = values[at * (values.len() / SAMPLE)];
    }
    sort_alone(&mut sample);
    std::array::from_fn(|at| sample[(at + 1) * (SAMPLE / PARTS)])
}

/// Puts the numbers of `values`, which begin at `start` of their piece, in the order of the parts
/// that `bounds` divide them into, a number equal to a bound above it, and writes to `cuts` where
/// each part begins: element 0 is the first part's, and there is one more than there are bounds.
///
/// Cost: one pass for each halving of the bounds, 6 for 64 parts.
fn divide(values: &mut [f64], start: usize, bounds: &[f64], cuts: &mut [usize]) {
    cuts[0] = start;
    if bounds.is_empty() {
        return;
    }
    let middle = bounds.len() / 2;
    let below = split(values, bounds[middle]);
    let (low, high) = values.split_at_mut(below);
    let (low_cuts, high_cuts) = cuts.split_at_mut(middle + 1);
    divide(low, start, &bounds[..middle], low_cuts);
    divide(high, start + below, &bounds[middle + 1..], high_cuts);
}

/// Puts the numbers of `values` below `bound` before the others and gives how many they are.
fn split(values: &mut [f64], bound: f64) -> usize {
    sort_lanes::split(values, bound).unwrap_or_else(|| split_by_one(values, bound))
}

/// [`split`] for processors without the registers, one number after the other.
fn split_by_one(values: &mut [f64], bound: f64) -> usize {
    let mut below = 0;
    for at in 0..values.len() {
        // Every number changes places and only one that is below stays there: no branch to guess.
        values.swap(at, below);
        below += usize::from(values[below] < bound);
    }
    below
}

/// Calls `work` with every number below [`PARTS`], on every core.
fn each(work: impl Fn(usize) + Sync) {
    run(i64::try_from(PARTS).unwrap_or(0), &|chunk: Chunk| {
        for at in chunk.start..chunk.end {
            work(usize::try_from(at).unwrap_or(0));
        }
    });
}

/// The elements of `range` of the ones that begin at `all`, to write.
///
/// # Safety
///
/// They are initialized, and nothing else reads or writes them while the slice lives.
#[allow(unsafe_code, reason = "makes a slice of one core's elements")]
unsafe fn part<'a, T>(all: &Apart<T>, range: Range<usize>) -> &'a mut [T] {
    // SAFETY: the caller guarantees that the elements of `range` are in the allocation.
    let start = unsafe { all.address().add(range.start) };
    // SAFETY: the caller guarantees initialized elements that are this slice's alone.
    unsafe { std::slice::from_raw_parts_mut(start, range.len()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `count` numbers in no order, one in eight of them a special one.
    fn numbers(count: usize, special: &[f64]) -> Vec<f64> {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        (0..count)
            .map(|at| {
                state = state.wrapping_mul(0xD134_2543_DE82_EF95).wrapping_add(1);
                if at % 8 == 0 && !special.is_empty() {
                    return special[at / 8 % special.len()];
                }
                f64::from(u32::try_from(state >> 32).unwrap_or(0)) - 2e9
            })
            .collect()
    }

    /// The bits of `values` sorted by a stable sort that compares them, every NaN last.
    fn compared(values: &[f64], reverse: bool) -> Vec<u64> {
        let mut values = values.to_vec();
        values.sort_by(|a, b| match a.partial_cmp(b) {
            Some(order) if reverse => order.reverse(),
            Some(order) => order,
            None => a.is_nan().cmp(&b.is_nan()),
        });
        bits(&values)
    }

    /// The bits of `values`.
    fn bits(values: &[f64]) -> Vec<u64> {
        values.iter().map(|value| value.to_bits()).collect()
    }

    #[test]
    fn zeros_and_nans_keep_their_order() {
        let payload = f64::from_bits(f64::NAN.to_bits() | 1);
        let special = [-0.0, f64::NAN, 0.0, -f64::NAN, payload, f64::INFINITY, 0.0];
        for special in [&special[..], &special[..1], &special[1..2], &[]] {
            for count in [0, 1, 9, 100, 1000, 20_000] {
                for reverse in [false, true] {
                    let mut values = numbers(count, special);
                    let expected = compared(&values, reverse);
                    sort(&mut values, reverse);
                    assert_eq!(bits(&values), expected, "{count}, {reverse}");
                }
            }
        }
    }

    #[test]
    fn every_core_together_sorts_as_one_does() {
        let count = 100_003;
        // One number far from the rest, and one that is most of them, leave parts of other sizes.
        let far = [1e300];
        let same = numbers(count, &[]).into_iter().enumerate();
        let same = same.map(|(at, value)| if at % 5 == 0 { value } else { 7.0 });
        for mut values in [numbers(count, &[]), numbers(count, &far), same.collect()] {
            let expected = compared(&values, false);
            sort_shared(&mut values);
            assert_eq!(bits(&values), expected);
        }
    }

    #[test]
    fn a_split_without_registers_gives_the_same_parts() {
        let mut values = numbers(1000, &[]);
        let below = split_by_one(&mut values, 0.0);
        assert!(values[..below].iter().all(|&value| value < 0.0));
        assert!(values[below..].iter().all(|&value| value >= 0.0));
        assert_eq!(
            compared(&values, false),
            compared(&numbers(1000, &[]), false)
        );
    }
}
