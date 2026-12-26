//! One line of elements along the innermost axis, reduced by itself: its sums go through the
//! pairwise tree of the [`sum`] module.

use super::{Axis, Real, is_nan, signed};
use crate::sum;

/// The elements that the smallest or largest is searched among at a time.
const STRETCH: usize = 64;

/// The running bests of a stretch that holds a better one.
const LANES: usize = 8;

/// One line of elements along the innermost axis.
pub(super) struct Line<T> {
    /// The address of its first element.
    pub(super) data: *const T,
    /// The axis it lies along.
    pub(super) axis: Axis,
}

#[allow(unsafe_code, reason = "a raw pointer is `!Sync` by default")]
// SAFETY: as for [`Lines`], which the line is one of.
unsafe impl<T: Sync> Sync for Line<T> {}

impl<T: Real> Line<T> {
    /// Copies the elements from number `start` on into `to`, as many as it holds.
    #[inline]
    fn read(&self, start: usize, to: &mut [T]) {
        let first = self.data.wrapping_offset(signed(start) * self.axis.stride);
        for (place, value) in (0..).zip(to) {
            // SAFETY: the line has the element, so the array has it, by the promise of `new`.
            #[allow(unsafe_code, reason = "reads an array compiled code points to")]
            unsafe {
                *value = *first.wrapping_offset(place * self.axis.stride);
            }
        }
    }

    /// The elements as one slice when they lie side by side.
    fn whole(&self) -> Option<&[T]> {
        if self.axis.stride != 1 {
            return None;
        }
        // SAFETY: the array has every element of the line, by the promise of `new`.
        #[allow(unsafe_code, reason = "reads an array compiled code points to")]
        Some(unsafe { std::slice::from_raw_parts(self.data, self.axis.length) })
    }

    /// The sum, in the pairwise tree.
    pub(super) fn sum(&self) -> T {
        if let Some(values) = self.whole() {
            return sum::sum(values, T::ZERO, T::NEGATIVE_ZERO);
        }
        let read = |start: usize, to: &mut [T]| self.read(start, to);
        sum::sum_read(self.axis.length, T::ZERO, T::NEGATIVE_ZERO, &read)
    }

    /// The sum of the squared distances from the mean, in the pairwise tree.
    pub(super) fn squares(&self) -> T {
        let mean = self.sum() / T::of(self.axis.length);
        let whole = self.whole();
        let read = |start: usize, to: &mut [T]| {
            if let Some(values) = whole {
                for (to, value) in to.iter_mut().zip(&values[start..]) {
                    *to = (*value - mean) * (*value - mean);
                }
                return;
            }
            self.read(start, to);
            for value in to {
                *value = (*value - mean) * (*value - mean);
            }
        };
        sum::sum_read(self.axis.length, T::ZERO, T::NEGATIVE_ZERO, &read)
    }

    /// The first element that no other is `better` than, or the last NaN; `within` says that an
    /// element is not better, which no NaN is.
    ///
    /// A stretch of elements is searched, several at a time, for one that is not within the best so
    /// far, and only a stretch that has one is searched for the best.
    pub(super) fn extreme(
        &self,
        better: impl Fn(&T, &T) -> bool,
        within: impl Fn(&T, &T) -> bool,
    ) -> T {
        let mut copied = [T::ZERO; STRETCH];
        self.read(0, &mut copied[..1]);
        let mut best = copied[0];
        let whole = self.whole();
        for start in (0..self.axis.length).step_by(STRETCH) {
            let count = STRETCH.min(self.axis.length - start);
            let stretch = if let Some(values) = whole {
                &values[start..start + count]
            } else {
                self.read(start, &mut copied[..count]);
                &copied[..count]
            };
            let beyond = stretch
                .iter()
                .fold(false, |beyond, value| beyond | !within(value, &best));
            if beyond {
                best = best_of(best, stretch, &better);
            }
        }
        best
    }
}

/// `best`, or the first of `stretch` that no other is `better` than when that is better, or the
/// last NaN.
fn best_of<T: Real>(best: T, stretch: &[T], better: &impl Fn(&T, &T) -> bool) -> T {
    let choose = |best: T, value: &T| if better(value, &best) { *value } else { best };
    let (groups, rest) = stretch.as_chunks::<LANES>();
    let mut lanes = [best; LANES];
    let mut missing = false;
    for group in groups {
        for (lane, value) in lanes.iter_mut().zip(group) {
            *lane = choose(*lane, value);
            missing |= is_nan(value);
        }
    }
    let found = lanes.iter().chain(rest).fold(best, choose);
    missing |= rest.iter().any(is_nan) | is_nan(&best);
    if !missing && found != T::ZERO {
        return found;
    }
    // Among zeros of both signs, which are equal, and NaNs, the order decides.
    stretch.iter().fold(best, |best, value| {
        if better(value, &best) | is_nan(value) {
            *value
        } else {
            best
        }
    })
}
