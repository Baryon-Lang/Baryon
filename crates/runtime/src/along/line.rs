//! One line of elements along the innermost axis, reduced by itself: its sums go through the
//! pairwise tree of the [`sum`] module.

use super::{Axis, Real, is_nan, signed};
use crate::sum;

/// The elements that the smallest or largest is searched among at a time.
const STRETCH: usize = 64;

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
        let read = |start: usize, to: &mut [T]| {
            self.read(start, to);
            for value in to {
                let distance = *value - mean;
                *value = distance * distance;
            }
        };
        sum::sum_read(self.axis.length, T::ZERO, T::NEGATIVE_ZERO, &read)
    }

    /// The first element that no other is `better` than, or the last NaN.
    ///
    /// A stretch of elements is searched for a better one or a NaN several at a time, and only one
    /// that has any is walked element by element.
    pub(super) fn extreme(&self, better: impl Fn(&T, &T) -> bool) -> T {
        let mut stretch = [T::ZERO; STRETCH];
        self.read(0, &mut stretch[..1]);
        let mut best = stretch[0];
        for start in (0..self.axis.length).step_by(STRETCH) {
            let stretch = &mut stretch[..STRETCH.min(self.axis.length - start)];
            self.read(start, stretch);
            let found = stretch.iter().fold(false, |found, value| {
                found | better(value, &best) | is_nan(value)
            });
            if found {
                for value in stretch {
                    if better(value, &best) | is_nan(value) {
                        best = *value;
                    }
                }
            }
        }
        best
    }
}
