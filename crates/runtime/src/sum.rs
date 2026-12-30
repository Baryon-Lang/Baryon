//! Pairwise summation of floats: the order `a.sum()` adds an array's elements in (roadmap I.22,
//! chosen by the chief designer on 2026-11-08).
//!
//! Adding `n` floats one at a time lets rounding error grow with `n`. Adding them as a balanced
//! tree of pairs lets it grow only with `log2(n)`, at the same cost. This is `NumPy`'s tree, step
//! for step, so `a.sum()` gives the same bits as `numpy.sum` of the same contiguous array:
//!
//! - Fewer than 8 values are added one at a time, starting from `-0.0`.
//! - Up to 128 values are added into 8 running totals, value `i` into total `i % 8`, which are
//!   then combined as `((t0 + t1) + (t2 + t3)) + ((t4 + t5) + (t6 + t7))`; the last `n % 8`
//!   values are added to that one at a time.
//! - More than 128 values split in two at the multiple of 8 nearest below the middle, and the
//!   two halves' sums are added.
//!
//! `a.dot(b)` of floats adds its products in the same tree, so it has the same bits as
//! `(a * b).sum()`.
//!
//! The two halves of a split do not depend on each other, so the cores share the
//! [`BRANCHES`] largest branches of the tree of [`SHARED`] values or more, and their sums are added
//! as the tree adds them: the bits are the same on any number of cores.
//!
//! The tree's result is then added to `0.0`, `NumPy`'s identity for `+`, so an empty array, or one
//! holding only `-0.0`, sums to `0.0`, as `numpy.sum` gives.

use crate::parallel::{Apart, run};
use std::ops::{Add, Mul, Range};

/// The number of running totals in a block, and the step the split point is a multiple of.
const LANES: usize = 8;

/// The largest run of values added as one block of running totals rather than split in two.
const BLOCK: usize = 128;

/// The longest leaf of a dot product that is copied into short buffers.
const SHORT: usize = 32;

/// The branches of the tree that the cores share, all those a fixed number of splits below its top.
/// Sixteen keep four cores busy to the end when one of them is slower.
const BRANCHES: usize = 16;

/// The values from which the cores share the tree. Fewer fit the memory a core has to itself, where
/// one adds them in about the time that waking the others takes.
const SHARED: usize = 1 << 19;

/// What the tree adds: a number of a type that the cores can hand to one another.
pub(crate) trait Number: Copy + Add<Output = Self> + Send + Sync {}

impl<T: Copy + Add<Output = T> + Send + Sync> Number for T {}

/// The sum of `values` in `NumPy`'s pairwise order; `0.0` when there are none.
///
/// `zero` is `0.0` and `negative_zero` is `-0.0` of the float type.
pub(crate) fn sum<T: Number>(values: &[T], zero: T, negative_zero: T) -> T {
    if values.len() < LANES {
        return few(values.iter().copied(), zero);
    }
    zero + whole(values.len(), zero, &|leaf| {
        run_sum(&values[leaf], negative_zero)
    })
}

/// [`sum`] of `count` values that `read` copies: `read(start, to)` fills `to` with those from
/// number `start` on. For a view, whose values do not lie side by side: a leaf of the tree is
/// copied at a time.
pub(crate) fn sum_read<T: Number>(
    count: usize,
    zero: T,
    negative_zero: T,
    read: &(impl Fn(usize, &mut [T]) + Sync),
) -> T {
    if count < LANES {
        let mut values = [zero; LANES];
        read(0, &mut values[..count]);
        return few(values[..count].iter().copied(), zero);
    }
    zero + whole(count, zero, &|leaf| {
        let mut values = [zero; BLOCK];
        let values = &mut values[..leaf.len()];
        read(leaf.start, values);
        run_sum(values, negative_zero)
    })
}

/// The dot product of `left` and `right`, which have the same length: each product rounded to
/// `T`, then the products added in [`sum`]'s pairwise order, so the result has the same bits as
/// the sum of the array of products, without building that array. A multiply and an add are
/// never fused into one rounding, since Rust does not contract `a * b + c`.
///
/// `zero` is `0.0` and `negative_zero` is `-0.0` of the float type. When the lengths differ,
/// only the shorter length is used; compiled code checks they match before it calls.
pub(crate) fn dot<T: Number + Mul<Output = T>>(
    left: &[T],
    right: &[T],
    zero: T,
    negative_zero: T,
) -> T {
    let count = left.len().min(right.len());
    if count < LANES {
        let products = left.iter().zip(right).map(|(&left, &right)| left * right);
        return few(products, zero);
    }
    zero + whole(count, zero, &|leaf| {
        run_dot(&left[leaf.clone()], &right[leaf], negative_zero)
    })
}

/// [`dot`] of `count` values on each side that `left` and `right` copy, as `read` of [`sum_read`]
/// does.
pub(crate) fn dot_read<T: Number + Mul<Output = T>>(
    count: usize,
    zero: T,
    negative_zero: T,
    left: &(impl Fn(usize, &mut [T]) + Sync),
    right: &(impl Fn(usize, &mut [T]) + Sync),
) -> T {
    if count < LANES {
        return dot_copied::<T, LANES>(0..count, zero, left, right, |left, right| {
            dot(left, right, zero, negative_zero)
        });
    }
    let add = |left: &[T], right: &[T]| run_dot(left, right, negative_zero);
    zero + whole(count, zero, &|leaf| {
        if leaf.len() <= SHORT {
            return dot_copied::<T, SHORT>(leaf, zero, left, right, add);
        }
        dot_copied::<T, BLOCK>(leaf, zero, left, right, add)
    })
}

/// What `add` makes of the values of `run` that `left` and `right` copy, in buffers for `ROOM`
/// values each, which is as many as `run` has or more. Filling the buffers first takes longer than
/// the products of a few values, so a short run asks for little room.
#[inline]
fn dot_copied<T: Number, const ROOM: usize>(
    run: Range<usize>,
    zero: T,
    left: &impl Fn(usize, &mut [T]),
    right: &impl Fn(usize, &mut [T]),
    add: impl Fn(&[T], &[T]) -> T,
) -> T {
    let mut values = [[zero; ROOM]; 2];
    let [first, second] = values.each_mut().map(|values| &mut values[..run.len()]);
    left(run.start, first);
    right(run.start, second);
    add(first, second)
}

/// The sum of fewer than [`LANES`] `values`, one at a time, with nothing of the tree around it: a
/// program sums the three numbers of a position a million times (roadmap 2.56).
///
/// It starts at `zero`, where the module's order starts at `-0.0` and adds `0.0` last. The bits
/// are the same: the two differ only while every value is `-0.0`, and both end at `0.0` then.
#[inline]
fn few<T: Add<Output = T>>(values: impl Iterator<Item = T>, zero: T) -> T {
    values.fold(zero, |total, value| total + value)
}

/// [`pairwise`] of the `count` values from 0, on every core when there are [`SHARED`] or more.
fn whole<T: Number>(count: usize, zero: T, leaf: &(impl Fn(Range<usize>) -> T + Sync)) -> T {
    if count < SHARED {
        return pairwise(0..count, leaf);
    }
    let mut sums = [zero; BRANCHES];
    let to = Apart::new(sums.as_mut_ptr());
    run(i64::try_from(BRANCHES).unwrap_or(0), &|chunk| {
        for index in chunk.start..chunk.end {
            let index = usize::try_from(index).unwrap_or(0);
            let total = pairwise(branch(count, index), leaf);
            // SAFETY: `index` is below `BRANCHES`, and no other chunk has it.
            #[allow(unsafe_code, reason = "each core writes the sums of its own branches")]
            unsafe {
                *to.address().wrapping_add(index) = total;
            }
        }
    });
    let mut left = BRANCHES;
    while left > 1 {
        left /= 2;
        for index in 0..left {
            sums[index] = sums[2 * index] + sums[2 * index + 1];
        }
    }
    sums[0]
}

/// The values of branch `index` of the [`BRANCHES`] that the tree of `count` values, enough to be
/// split that often, has a fixed number of splits below its top.
fn branch(count: usize, index: usize) -> Range<usize> {
    let mut run = 0..count;
    let mut side = BRANCHES / 2;
    while side > 0 {
        let split = split(&run);
        run = if index & side == 0 {
            run.start..split
        } else {
            split..run.end
        };
        side /= 2;
    }
    run
}

/// Where the tree splits the `run` of more than [`BLOCK`] values in two.
fn split(run: &Range<usize>) -> usize {
    let half = run.len() / 2;
    run.start + half - half % LANES
}

/// The sum of a run of values in `NumPy`'s pairwise order, from `leaf`, which gives the sum of each
/// leaf of the tree, a run of at most [`BLOCK`] values, by its indices.
fn pairwise<T: Add<Output = T>>(run: Range<usize>, leaf: &impl Fn(Range<usize>) -> T) -> T {
    if run.len() <= BLOCK {
        return leaf(run);
    }
    let split = split(&run);
    pairwise(run.start..split, leaf) + pairwise(split..run.end, leaf)
}

/// The sum of the `values` of one leaf.
#[inline]
fn run_sum<T: Number>(values: &[T], negative_zero: T) -> T {
    let (groups, rest) = values.as_chunks();
    block(groups.iter().copied(), rest.iter().copied(), negative_zero)
}

/// The sum of the products of `left` and `right`, the values of one leaf.
#[inline]
fn run_dot<T: Number + Mul<Output = T>>(left: &[T], right: &[T], negative_zero: T) -> T {
    let (left, left_rest) = left.as_chunks::<LANES>();
    let (right, right_rest) = right.as_chunks::<LANES>();
    let groups = left.iter().zip(right);
    let rest = left_rest.iter().zip(right_rest);
    block(
        groups.map(|(left, right)| std::array::from_fn(|lane| left[lane] * right[lane])),
        rest.map(|(&left, &right)| left * right),
        negative_zero,
    )
}

/// The sum of one leaf: `groups` of [`LANES`] values, each value added into the running total of its
/// place, then the fewer than [`LANES`] values of `rest` one at a time.
///
/// The groups are arrays, so no index is checked and the compiler adds two or more places with one
/// instruction. With an index checked for every value, a sum of 64 values or more took 1.6 times as
/// long and a dot product 1.8 times (roadmap 2.54).
#[inline]
fn block<T: Copy + Add<Output = T>>(
    mut groups: impl Iterator<Item = [T; LANES]>,
    rest: impl Iterator<Item = T>,
    negative_zero: T,
) -> T {
    let first = match groups.next() {
        None => negative_zero,
        Some(first) => {
            let [t0, t1, t2, t3, t4, t5, t6, t7] = groups.fold(first, |totals, group| {
                std::array::from_fn(|lane| totals[lane] + group[lane])
            });
            ((t0 + t1) + (t2 + t3)) + ((t4 + t5) + (t6 + t7))
        }
    };
    rest.fold(first, |total, value| total + value)
}

/// The end of the leaf of the pairwise tree of `count` values that starts at `start`: the
/// first index past the run of at most 128 values that [`pairwise`] adds as one block. Compiled
/// code that sums an expression without storing it computes one leaf at a time into a buffer
/// and sums it with [`sum`]; `start` is 0 or the end of the leaf before. `count` when `start` is
/// `count` or more.
pub(crate) fn leaf_end(count: usize, start: usize) -> usize {
    let (mut offset, mut length) = (0, count);
    while length > BLOCK {
        let half = length / 2;
        let split = half - half % LANES;
        if start < offset + split {
            length = split;
        } else {
            offset += split;
            length -= split;
        }
    }
    offset + length
}

/// The number of leaves in the pairwise tree of `count` values: 1 for up to 128 values, even
/// none.
pub(crate) fn leaves(count: usize) -> usize {
    if count <= BLOCK {
        return 1;
    }
    let half = count / 2;
    let split = half - half % LANES;
    leaves(split) + leaves(count - split)
}

/// The pairwise sum of `count` values from the sums of its leaves, in order, as [`sum`] of the
/// values gives it: each leaf sum is [`sum`] of that leaf's values, and the leaves are added in
/// the tree [`pairwise`] adds them in. `zero` is `0.0` of the float type. A missing leaf counts
/// as `zero`.
pub(crate) fn combine<T: Copy + Add<Output = T>>(count: usize, sums: &[T], zero: T) -> T {
    /// The sum of the `count` values whose leaf sums are next in `sums`.
    fn tree<T: Copy + Add<Output = T>>(
        count: usize,
        sums: &mut impl Iterator<Item = T>,
        zero: T,
    ) -> T {
        if count <= BLOCK {
            return sums.next().unwrap_or(zero);
        }
        let half = count / 2;
        let split = half - half % LANES;
        let left = tree(split, sums, zero);
        left + tree(count - split, sums, zero)
    }
    zero + tree(count, &mut sums.iter().copied(), zero)
}

#[cfg(test)]
mod tests {
    use super::{
        BRANCHES, SHARED, SHORT, branch, combine, dot, dot_read, leaf_end, leaves, pairwise, sum,
    };

    /// The sum of `f64` values, as `a.sum()` computes it.
    fn sum_f64(values: &[f64]) -> f64 {
        sum(values, 0.0, -0.0)
    }

    #[test]
    fn small_runs_add_in_order() {
        assert_eq!(sum_f64(&[]).to_bits(), 0.0_f64.to_bits());
        assert!(sum_f64(&[-0.0, -0.0]).is_sign_positive());
        assert_eq!(sum_f64(&[1.0, 2.0, 3.5]).to_bits(), 6.5_f64.to_bits());
    }

    /// The pairwise order keeps a small value that a running total would lose: 1.0 plus a
    /// thousand values of 1e-16 is exactly 1.0 one at a time, since each 1e-16 is below half an
    /// ulp of 1.0, but the tree adds the small values to each other first.
    #[test]
    fn the_tree_keeps_small_values_a_running_total_loses() {
        let mut values = vec![1.0];
        values.extend(std::iter::repeat_n(1e-16, 1000));
        let running = values.iter().fold(0.0_f64, |total, value| total + value);
        assert_eq!(running.to_bits(), 1.0_f64.to_bits());
        assert!(sum_f64(&values) > 1.0 + 9e-14);
    }

    /// `NumPy` 2.5's `numpy.sum` of these arrays, computed in Python and copied here bit for bit.
    /// Adding one value at a time gives different bits for both.
    #[test]
    fn sums_match_numpy() {
        let values: Vec<f64> = (0..1000_u32).map(|i| 1.0 / f64::from(i + 1)).collect();
        assert_eq!(sum_f64(&values).to_bits(), NUMPY_HARMONIC_1000.to_bits());
        let small: Vec<f32> = (0..300_u16).map(|i| 1.0 / f32::from(i + 1)).collect();
        assert_eq!(
            sum(&small, 0.0, -0.0).to_bits(),
            NUMPY_HARMONIC_300_F32.to_bits()
        );
    }

    /// A dot product has the bits of the pairwise sum of its products, at every length that
    /// takes a different path through the tree, and adding one product at a time differs.
    #[test]
    fn dot_products_add_in_the_order_of_sum() {
        for count in [0, 1, 7, 8, 9, 128, 129, 1000] {
            let left: Vec<f64> = (0..count).map(|i| 1.0 / f64::from(i + 1)).collect();
            let right: Vec<f64> = (0..count).map(|i| f64::from(i % 7) + 0.1).collect();
            let products: Vec<f64> = left.iter().zip(&right).map(|(a, b)| a * b).collect();
            assert_eq!(
                dot(&left, &right, 0.0, -0.0).to_bits(),
                sum_f64(&products).to_bits(),
                "{count} values"
            );
        }
        let ones = vec![1.0_f64; 1001];
        let mut small = vec![1.0];
        small.extend(std::iter::repeat_n(1e-16, 1000));
        let running = small.iter().fold(0.0_f64, |total, value| total + value);
        assert!(dot(&ones, &small, 0.0, -0.0) > running);
    }

    /// Copying the values through short or long buffers keeps the bits of the dot product, at the
    /// lengths around those where the buffers change.
    #[test]
    fn copied_dot_products_keep_their_bits() {
        let values: Vec<f64> = (0..300_u32).map(|i| 1.0 / f64::from(i + 1) - 0.1).collect();
        let copy = |start: usize, to: &mut [f64]| {
            to.copy_from_slice(&values[start..start + to.len()]);
        };
        for count in [0, 1, 7, 8, 9, SHORT, SHORT + 1, 128, 129, 300] {
            assert_eq!(
                dot_read(count, 0.0, -0.0, &copy, &copy).to_bits(),
                dot(&values[..count], &values[..count], 0.0, -0.0).to_bits(),
                "{count} values"
            );
        }
    }

    /// The sum of `values` as the module's documentation describes the order, one value at a time.
    fn described(values: &[f64]) -> f64 {
        let count = values.len();
        if count > 128 {
            let half = count / 2;
            let (left, right) = values.split_at(half - half % 8);
            return described(left) + described(right);
        }
        let whole = count - count % 8;
        let mut total = -0.0;
        if whole > 0 {
            let mut t = [-0.0; 8];
            for (index, value) in values[..whole].iter().enumerate() {
                t[index % 8] += value;
            }
            total = ((t[0] + t[1]) + (t[2] + t[3])) + ((t[4] + t[5]) + (t[6] + t[7]));
        }
        for value in &values[whole..] {
            total += value;
        }
        total
    }

    /// Every run of up to four of these values, zeros of both signs among them, gives the bits of
    /// the order as described, though [`few`](super::few) starts it at another zero.
    #[test]
    fn a_few_values_keep_the_sign_of_zero() {
        let choices = [-0.0, 0.0, 1.0, -1.0, 1e-300, f64::INFINITY];
        for count in 0..=4_u32 {
            for number in 0..choices.len().pow(count) {
                let values: Vec<f64> = (0..count)
                    .map(|place| choices[number / choices.len().pow(place) % choices.len()])
                    .collect();
                let expected = (0.0 + described(&values)).to_bits();
                assert_eq!(sum_f64(&values).to_bits(), expected, "{values:?}");
                let ones = vec![1.0; values.len()];
                let product = dot(&values, &ones, 0.0, -0.0);
                assert_eq!(product.to_bits(), expected, "dot of {values:?}");
            }
        }
    }

    /// Every length up to 600, which meets each count of whole groups and of values left over, and
    /// each depth of the tree up to four, gives the bits of the order as described.
    #[test]
    fn every_length_adds_in_the_order_described() {
        let values: Vec<f64> = (0..600_u32)
            .map(|i| f64::from(i * 7919 % 601) / 3.0 - 100.0)
            .collect();
        let ones = vec![1.0; values.len()];
        for count in 0..=values.len() {
            let expected = (0.0 + described(&values[..count])).to_bits();
            assert_eq!(sum_f64(&values[..count]).to_bits(), expected, "{count}");
            let product = dot(&values[..count], &ones[..count], 0.0, -0.0);
            assert_eq!(product.to_bits(), expected, "dot of {count}");
        }
    }

    /// The branches cover the values once and in order, and sharing them among the cores keeps
    /// the bits of the tree added on one, for sums and dot products just past the size they are
    /// shared from.
    #[test]
    fn sharing_the_tree_keeps_its_bits() {
        for count in [SHARED, SHARED + 1, SHARED + 1007, 3 * SHARED + 129] {
            let mut next = 0;
            for index in 0..BRANCHES {
                let run = branch(count, index);
                assert_eq!(run.start, next);
                next = run.end;
            }
            assert_eq!(next, count);
            let mut value = 0.1_f64;
            let values: Vec<f64> = (0..count)
                .map(|_| {
                    value = 3.9 * value * (1.0 - value);
                    value - 0.4
                })
                .collect();
            let leaf = |run: std::ops::Range<usize>| sum_f64(&values[run]);
            let expected = (0.0 + pairwise(0..count, &leaf)).to_bits();
            assert_eq!(sum_f64(&values).to_bits(), expected, "{count}");
            let ones = vec![1.0; count];
            let product = dot(&values, &ones, 0.0, -0.0);
            assert_eq!(product.to_bits(), expected, "dot of {count}");
        }
    }

    /// `numpy.sum(1.0 / numpy.arange(1, 1001, dtype=numpy.float64))`.
    const NUMPY_HARMONIC_1000: f64 = f64::from_bits(0x401d_f11f_45f4_e61a);

    /// `numpy.sum(numpy.float32(1.0) / numpy.arange(1, 301, dtype=numpy.float32))`.
    const NUMPY_HARMONIC_300_F32: f32 = f32::from_bits(0x40c9_0b97);

    /// Summing each leaf into a buffer and combining the leaf sums gives the bits of summing
    /// the whole run, at every length that takes a different path through the tree.
    #[test]
    fn leaves_combine_to_the_sum() {
        for count in [0, 1, 7, 8, 127, 128, 129, 300, 1000, 4099] {
            let values: Vec<f64> = (0..count).map(|i| 1.0 / f64::from(i + 1)).collect();
            let length = usize::try_from(count).unwrap_or(0);
            let mut sums = Vec::new();
            let mut start = 0;
            loop {
                let end = leaf_end(length, start);
                assert!(end - start <= 128 && (end > start || length == 0));
                sums.push(sum_f64(&values[start..end]));
                start = end;
                if start >= length {
                    break;
                }
            }
            assert_eq!(sums.len(), leaves(length), "{count} values");
            assert_eq!(
                combine(length, &sums, 0.0).to_bits(),
                sum_f64(&values).to_bits(),
                "{count} values"
            );
        }
    }
}
