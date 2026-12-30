//! Sorting `f64`s with the processor's vector instructions (roadmap 2.70).
//!
//! `abi::sort` sorts numbers in no order this way in a third to a half of the time that comparing
//! them one by one takes: four million in 61 ms with AVX2 and 44 ms with AVX-512 on one core of a
//! 2.3 GHz Xeon, where they took 114 ms and `numpy.sort` 32. The sorted order of numbers that
//! can be told apart is one and the same however it is found, so the result does not depend on the
//! processor.
//!
//! # How it sorts
//!
//! It is a quicksort (Hoare 1961) whose two steps work on whole registers, as in Bramas, "A Novel
//! Hybrid Quicksort Algorithm Vectorized using AVX-512 on Intel Skylake" (2017):
//!
//! - A long run of numbers is split at one of them, the pivot. Each register is compared with the
//!   pivot at once, its lanes are packed so that the numbers up to the pivot come first, and it is
//!   stored whole at both ends of the gap, which only the right lanes of each store keep.
//! - A run that fits in [`ROWS`] registers is sorted by a network of comparisons, a fixed list of
//!   pairs to put in order, where no branch depends on the numbers. It sorts the columns first and
//!   then merges neighbouring ones until one is left.
//!
//! # Which processors
//!
//! x86-64 processors with AVX2, four lanes to a register, or AVX-512, eight. The wider one takes
//! two thirds of the time, which is why both are here. Elsewhere [`sort`] does nothing and says so.

#[cfg(target_arch = "x86_64")]
mod avx2;
#[cfg(target_arch = "x86_64")]
mod avx512;
#[cfg(target_arch = "x86_64")]
mod steps;
#[cfg(test)]
mod tests;

/// The registers a sorting network holds, one row of the block it sorts in each.
#[cfg(target_arch = "x86_64")]
const ROWS: usize = 16;

/// The registers read at once while a run is split.
#[cfg(target_arch = "x86_64")]
const STRIDE: usize = 8;

/// Calls a function of the module for this processor's registers, and gives its result, or `None`
/// on a processor without the instructions.
macro_rules! on_lanes {
    ($name:ident($values:ident, $other:ident)) => {{
        #[cfg(target_arch = "x86_64")]
        #[allow(
            unsafe_code,
            reason = "calls code for processor features it checked for"
        )]
        if std::arch::is_x86_feature_detected!("avx512f") {
            // SAFETY: the processor has AVX-512's foundation, all the function needs.
            Some(unsafe { avx512::$name($values, $other) })
        } else if std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: the processor has AVX2, all the function needs.
            Some(unsafe { avx2::$name($values, $other) })
        } else {
            None
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            let _ = ($values, $other);
            None
        }
    }};
}

/// Whether [`sort`] sorts on this processor.
pub(crate) fn is_known() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        // Every processor with AVX-512's foundation has AVX2.
        std::arch::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
}

/// Sorts `values`, among them no NaN and no `-0.0`, from the smallest, and gives `true`; or leaves
/// them as they are and gives `false` on a processor without the instructions for it.
///
/// Cost: O(n log n), and no buffer but one of a few hundred numbers. A few dozen numbers cost as
/// much as a full network, some 150 ns.
pub(crate) fn sort(values: &mut [f64]) -> bool {
    // Splits halve a run, more or less; far more of them than that means bad luck with the
    // pivots, and then another sort takes over.
    let splits = 2 * values.len().checked_ilog2().unwrap_or(0);
    let sorted: Option<()> = on_lanes!(sort(values, splits));
    sorted.is_some()
}

/// Puts the numbers of `values`, among them no NaN, below `bound` before the others and gives how
/// many they are; `None` where [`sort`] gives `false`.
pub(crate) fn split(values: &mut [f64], bound: f64) -> Option<usize> {
    on_lanes!(split_any(values, bound))
}
