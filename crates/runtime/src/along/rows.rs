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
    /// Row number `row`, as many of its elements as there are lines, `lines` of them, when they lie
    /// side by side.
    fn whole(&self, row: usize, lines: usize) -> &[T] {
        let first = self.data.wrapping_offset(signed(row) * self.axis.stride);
        // SAFETY: the array has every element of the row, by the promise of `Lines::new`.
        #[allow(unsafe_code, reason = "reads an array compiled code points to")]
        unsafe {
            std::slice::from_raw_parts(first, lines)
        }
    }

    /// Element `line` of row number `row`.
    fn element(&self, row: usize, line: usize) -> T {
        let first = self.data.wrapping_offset(signed(row) * self.axis.stride);
        // SAFETY: as above.
        #[allow(unsafe_code, reason = "reads an array compiled code points to")]
        unsafe {
            *first.wrapping_offset(signed(line) * self.step)
        }
    }

    /// Replaces each number of `so_far` by what `next` makes of it, the line's number in `beside`
    /// and each element of the line in turn.
    ///
    /// Four rows are read together, so that a number is fetched and stored once for four elements,
    /// and the memory of four rows is on its way at a time.
    #[inline]
    fn fold(&self, so_far: &mut [T], beside: &[T], next: impl Fn(T, T, T) -> T) {
        let lines = so_far.len();
        let mut row = 0;
        while row + 4 <= self.axis.length {
            if self.step == 1 {
                let [first, second, third, fourth] =
                    [row, row + 1, row + 2, row + 3].map(|row| self.whole(row, lines));
                let rows = first.iter().zip(second).zip(third).zip(fourth);
                for ((to, &with), (((&a, &b), &c), &d)) in so_far.iter_mut().zip(beside).zip(rows) {
                    *to = next(next(next(next(*to, with, a), with, b), with, c), with, d);
                }
            } else {
                for (line, (to, &with)) in so_far.iter_mut().zip(beside).enumerate() {
                    for row in row..row + 4 {
                        *to = next(*to, with, self.element(row, line));
                    }
                }
            }
            row += 4;
        }
        for row in row..self.axis.length {
            if self.step == 1 {
                let values = self.whole(row, lines);
                for ((to, &with), &value) in so_far.iter_mut().zip(beside).zip(values) {
                    *to = next(*to, with, value);
                }
            } else {
                for (line, (to, &with)) in so_far.iter_mut().zip(beside).enumerate() {
                    *to = next(*to, with, self.element(row, line));
                }
            }
        }
    }

    /// Sets `totals` to the sums of the lines.
    pub(super) fn sum(&self, totals: &mut [T]) {
        totals.fill(T::ZERO);
        let nothing = [T::ZERO; WIDTH];
        self.fold(totals, &nothing, |total, _, value| total + value);
    }

    /// Sets `best` to the first element of each line that no other is `better` than, or its last
    /// NaN. The choice leaves no branch in the loop, so the compiler compares several at once.
    pub(super) fn extreme(&self, best: &mut [T], better: impl Fn(&T, &T) -> bool) {
        for (line, best) in best.iter_mut().enumerate() {
            *best = self.element(0, line);
        }
        let nothing = [T::ZERO; WIDTH];
        self.fold(best, &nothing, |best, _, value| {
            if better(&value, &best) | is_nan(&value) {
                value
            } else {
                best
            }
        });
    }

    /// Sets `sums` to the sum of the squared distances from the mean of each line.
    pub(super) fn squares(&self, sums: &mut [T]) {
        let mut means = [T::ZERO; WIDTH];
        let means = &mut means[..sums.len()];
        self.sum(means);
        let count = T::of(self.axis.length);
        for mean in &mut *means {
            *mean = *mean / count;
        }
        sums.fill(T::ZERO);
        self.fold(sums, means, |sum, mean, value| {
            let distance = value - mean;
            sum + distance * distance
        });
    }
}
