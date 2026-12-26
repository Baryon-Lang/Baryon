//! Lines that lie side by side along an axis that is not the innermost, reduced together: each is
//! added one element at a time, and several of them with one instruction.

use super::{Axis, Real, WIDTH, is_nan, signed};

/// Lines side by side, as rows across them: row `i` holds element `i` of each line.
pub(super) struct Rows<T> {
    /// The address of the first element of the first line.
    pub(super) data: *const T,
    /// The axis the lines lie along.
    pub(super) axis: Axis,
    /// How many elements apart neighbours in a row are.
    pub(super) step: isize,
}

impl<T: Real> Rows<T> {
    /// Calls `body` with the elements of row number `row` and their places among the lines, which
    /// are as many as `to` has elements.
    #[inline]
    fn each(&self, row: usize, to: &mut [T], body: impl Fn(&mut T, T)) {
        let first = self.data.wrapping_offset(signed(row) * self.axis.stride);
        if self.step == 1 {
            // SAFETY: the array has every element of the row, by the promise of `new`.
            #[allow(unsafe_code, reason = "reads an array compiled code points to")]
            let values = unsafe { std::slice::from_raw_parts(first, to.len()) };
            for (to, value) in to.iter_mut().zip(values) {
                body(to, *value);
            }
            return;
        }
        for (place, to) in (0..).zip(to) {
            // SAFETY: as above.
            #[allow(unsafe_code, reason = "reads an array compiled code points to")]
            let value = unsafe { *first.wrapping_offset(place * self.step) };
            body(to, value);
        }
    }

    /// Sets `totals` to the sums of the lines.
    pub(super) fn sum(&self, totals: &mut [T]) {
        totals.fill(T::ZERO);
        for row in 0..self.axis.length {
            self.each(row, totals, |total, value| *total = *total + value);
        }
    }

    /// Sets `best` to the first element of each line that no other is `better` than, or its last
    /// NaN. Every place is written back whether or not it changed, which leaves no branch in the
    /// loop, so the compiler compares several at once.
    pub(super) fn extreme(&self, best: &mut [T], better: impl Fn(&T, &T) -> bool) {
        self.each(0, best, |best, value| *best = value);
        for row in 1..self.axis.length {
            self.each(row, best, |best, value| {
                *best = if better(&value, best) | is_nan(&value) {
                    value
                } else {
                    *best
                };
            });
        }
    }

    /// Sets `sums` to the sum of the squared distances from the mean of each line.
    pub(super) fn squares(&self, sums: &mut [T]) {
        // Each place holds the mean until the first row's square replaces it.
        let mut means = [T::ZERO; WIDTH];
        let means = &mut means[..sums.len()];
        self.sum(means);
        let count = T::of(self.axis.length);
        for mean in &mut *means {
            *mean = *mean / count;
        }
        sums.fill(T::ZERO);
        let mut values = [T::ZERO; WIDTH];
        let values = &mut values[..sums.len()];
        for row in 0..self.axis.length {
            self.each(row, values, |to, value| *to = value);
            for ((sum, value), mean) in sums.iter_mut().zip(&*values).zip(&*means) {
                let distance = *value - *mean;
                *sum = *sum + distance * distance;
            }
        }
    }
}
