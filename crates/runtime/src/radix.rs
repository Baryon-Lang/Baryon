//! Sorting many floats by their bits instead of by comparing them (roadmap 4.2.10.2).
//!
//! `abi::sort` sorts an image's worth of floats, millions in no order, three to four times as fast
//! this way as by comparisons, with the same result bit for bit: both sorts are stable, so equal
//! elements, `-0.0` and `0.0` and every NaN among themselves, keep their order. `f64`s come here
//! only on a processor whose vector instructions [`sort_lanes`](crate::sort_lanes) does not know.
//!
//! [`sort`] is a radix sort that takes the lowest digit first. Each float gives a key, a whole
//! number that orders as the floats do ([`Keyed`]). One pass for each digit of the key, 11 bits,
//! deals the elements into 2,048 piles by that digit, keeping their order within a pile; after
//! the pass for the highest digit they are sorted. A digit that is the same in every key needs no
//! pass. Bytes as digits, 256 piles, took 1.4 times as long: more passes, each no faster.

/// The number of bits in one digit of a key.
const DIGIT_BITS: u32 = 11;

/// The number of values one digit can take.
const PILES: usize = 1 << DIGIT_BITS;

/// The fewest elements worth sorting by their bits: below this, counting the digits costs more
/// than the comparisons do.
const FEWEST: usize = 4096;

/// So many sorted pieces that a merge sort, which finds and joins them, takes longer than a sort that
/// need not be stable: measured on a thousand to a hundred thousand integers and floats.
pub(crate) const MANY_PIECES: usize = 8;

/// A float with a key that orders as the floats do.
pub(crate) trait Keyed: Copy + PartialOrd {
    /// The number of digits in a key.
    const DIGITS: u32;

    /// The key of this float: a smaller one for a smaller float, or for a larger one when
    /// `reverse`; the same for `-0.0` and `0.0`; and the largest of all for every NaN, whichever
    /// way the sort goes.
    fn key(self, reverse: bool) -> u64;

    /// Whether no float with other bits compares as equal to this one, or not at all: true for all
    /// but `-0.0`, which equals `0.0`, and the NaNs.
    fn told_by_value(self) -> bool;
}

/// Implements [`Keyed`] for the float `$float`, whose bits are a `$bits`.
macro_rules! keyed {
    ($float:ty, $bits:ty) => {
        impl Keyed for $float {
            const DIGITS: u32 = <$bits>::BITS.div_ceil(DIGIT_BITS);

            fn key(self, reverse: bool) -> u64 {
                const SIGN: $bits = 1 << (<$bits>::BITS - 1);
                if self.is_nan() {
                    return <$bits>::MAX.into();
                }
                // Adding `0.0` turns `-0.0` into `0.0` and leaves every other float as it is.
                let bits = (self + 0.0).to_bits();
                // The bits of the floats from 0 up order as the floats do, those of the
                // negative ones the other way round. No infinity gives the key of a NaN.
                let key = if bits & SIGN == 0 { bits | SIGN } else { !bits };
                (if reverse { !key } else { key }).into()
            }

            fn told_by_value(self) -> bool {
                !self.is_nan() && (self != 0.0 || self.is_sign_positive())
            }
        }
    };
}

keyed!(f32, u32);
keyed!(f64, u64);

/// Whether sorting `values` by their bits pays: there are many of them, and they are in no
/// order. Values that mostly rise or mostly fall already are a comparison sort's best case.
pub(crate) fn pays<T: Keyed>(values: &[T]) -> bool {
    if values.len() < FEWEST {
        return false;
    }
    let falls = values.windows(2).filter(|pair| pair[1] < pair[0]).count();
    falls > values.len() / 8 && falls < values.len() / 8 * 7
}

/// The number of sorted pieces `values` consist of, up to [`MANY_PIECES`]: each rises, or falls
/// without equal values, as far as it can. A sorted list has 1, one with a value added at its end 2,
/// and so have two sorted lists joined.
///
/// Cost: one comparison for each value, but values in no order have many pieces after some twenty.
pub(crate) fn pieces<T: PartialOrd>(values: &[T]) -> usize {
    let mut rest = values;
    let mut found = 0;
    while found < MANY_PIECES && !rest.is_empty() {
        let falls = rest.len() > 1 && rest[1] < rest[0];
        let steps = rest.windows(2);
        let more = if falls {
            steps.take_while(|pair| pair[1] < pair[0]).count()
        } else {
            steps.take_while(|pair| pair[1] >= pair[0]).count()
        };
        rest = &rest[more + 1..];
        found += 1;
    }
    found
}

/// Sorts `values` stably from the smallest, or from the largest when `reverse`, with every NaN
/// last either way.
///
/// Cost: one pass that counts, then at most one for each digit of a key, 3 or 6, and a buffer
/// the size of `values`.
pub(crate) fn sort<T: Keyed>(values: &mut [T], reverse: bool) {
    let mut counts = vec![[0_usize; PILES]; T::DIGITS as usize];
    for value in values.iter() {
        let key = value.key(reverse);
        for (place, count) in (0..T::DIGITS).zip(&mut counts) {
            count[digit(key, place)] += 1;
        }
    }
    let mut buffer = values.to_vec();
    let mut in_buffer = false;
    for (place, count) in (0..T::DIGITS).zip(&counts) {
        if count.contains(&values.len()) {
            continue;
        }
        if in_buffer {
            deal(&buffer, values, place, count, reverse);
        } else {
            deal(values, &mut buffer, place, count, reverse);
        }
        in_buffer = !in_buffer;
    }
    if in_buffer {
        values.copy_from_slice(&buffer);
    }
}

/// Copies `from` into `to`, of the same length, in the order of digit `place` of each key, equal
/// ones in the order they come. `count` says how many keys have each value of the digit.
fn deal<T: Keyed>(from: &[T], to: &mut [T], place: u32, count: &[usize; PILES], reverse: bool) {
    let mut next = [0_usize; PILES];
    let mut start = 0;
    for (next, count) in next.iter_mut().zip(count) {
        *next = start;
        start += count;
    }
    for &value in from {
        let pile = &mut next[digit(value.key(reverse), place)];
        to[*pile] = value;
        *pile += 1;
    }
}

/// Digit `place` of `key`, 0 the lowest.
fn digit(key: u64, place: u32) -> usize {
    let low = key >> (place * DIGIT_BITS) & ((1 << DIGIT_BITS) - 1);
    // Always fits: it has 11 bits.
    usize::try_from(low).unwrap_or(0)
}
