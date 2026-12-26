//! Reductions along one axis of a large array of floats, `a.sum(axis=k)` and the like, on every
//! core (roadmap 3.10.31): the sum, the smallest or largest element, or the sum of the squared
//! distances from the mean of each line of elements along the axis. The sums can be divided and the
//! squares' root taken in the same pass, for `a.mean(axis=k)` and `a.std(axis=k)`.
//!
//! The bits are those of the loops that compiled code writes for a small array, which are
//! `NumPy`'s (roadmap 3.9):
//!
//! - **Along the innermost axis in memory** each line is added in the pairwise tree of the
//!   [`sum`](crate::sum) module. The innermost axis is the one whose elements lie closest together,
//!   axes of length 1 aside.
//! - **Along any other axis** each line is added one element at a time from the first, starting at
//!   `0.0`. Lines that lie side by side are added together, a row of up to [`WIDTH`] at a time, so
//!   the compiler adds several with one instruction, and their totals stay in the first cache while
//!   the array goes by.
//!
//! A line's result depends on no other line, so the cores share the lines and the bits are the same
//! on any number of them.

use crate::parallel::{Apart, run};
use crate::sum::Number;
use line::Line;
use rows::Rows;
use std::ops::{Div, Mul, Sub};

mod line;
mod rows;

/// The lines that one core reduces together along an axis that is not the innermost.
const WIDTH: usize = 1024;

/// The lines along the innermost axis below which the cores share the additions of one line, not
/// the lines.
const FEW: usize = 8;

/// The additions from which the cores share the lines, where the smallest, the largest and the
/// squares count two for an element. Fewer fit the memory a core has to itself, where one makes
/// them in about the time that waking the others takes.
const SHARED: usize = 1 << 19;

/// What becomes of each line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reduction {
    /// Its sum, divided by the divisor of [`Lines::reduce`].
    Sum,
    /// Its smallest element, or its last NaN when it has one.
    Min,
    /// Its largest element, or its last NaN when it has one.
    Max,
    /// The sum of the squared distances of its elements from their mean, which is their sum divided
    /// by their number, divided by the divisor.
    Squares,
    /// The square root of [`Squares`](Self::Squares).
    Root,
}

/// A float that the lines hold.
pub(crate) trait Real:
    Number + PartialOrd + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self>
{
    /// `0.0`.
    const ZERO: Self;
    /// `-0.0`.
    const NEGATIVE_ZERO: Self;
    /// The float nearest to `count`.
    fn of(count: usize) -> Self;
    /// The square root.
    fn root(self) -> Self;
}

/// Implements [`Real`] for a float type.
macro_rules! real {
    ($float:ty) => {
        impl Real for $float {
            const ZERO: Self = 0.0;
            const NEGATIVE_ZERO: Self = -0.0;

            #[allow(clippy::cast_precision_loss, reason = "rounds as `float(n)` does")]
            fn of(count: usize) -> Self {
                count as Self
            }

            fn root(self) -> Self {
                self.sqrt()
            }
        }
    };
}

real!(f32);
real!(f64);

/// The lines along one axis of an array, whose elements only this module reads.
pub(crate) struct Lines<T> {
    /// The address of the array's first element.
    data: *const T,
    /// The axis reduced.
    axis: Axis,
    /// The other axes, those of length 1 left out, and neighbours whose elements follow one another
    /// as one.
    kept: Vec<Axis>,
}

/// One axis of an array.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Axis {
    /// How many places it has.
    pub(crate) length: usize,
    /// How many elements apart neighbours along it are.
    pub(crate) stride: isize,
}

#[allow(unsafe_code, reason = "a raw pointer is `!Sync` by default")]
// SAFETY: the lines are only read, and nothing writes them while they live ([`Lines::new`]).
unsafe impl<T: Sync> Sync for Lines<T> {}

impl<T: Real> Lines<T> {
    /// The lines along `axis` of the array at `data`, whose other axes are `kept`, in order.
    ///
    /// # Safety
    ///
    /// Every element the lengths and strides reach from `data` is initialized, and nothing writes
    /// it while the lines live.
    #[allow(unsafe_code, reason = "reads an array compiled code points to")]
    pub(crate) unsafe fn new(
        data: *const T,
        axis: Axis,
        others: impl Iterator<Item = Axis>,
    ) -> Self {
        let mut kept: Vec<Axis> = Vec::new();
        for next in others.filter(|other| other.length != 1) {
            match kept.last_mut() {
                Some(last) if last.stride == signed(next.length) * next.stride => {
                    *last = Axis {
                        length: last.length * next.length,
                        stride: next.stride,
                    };
                }
                _ => kept.push(next),
            }
        }
        Self { data, axis, kept }
    }

    /// Writes the `reduction` of each line into `result`, which holds an element for each, in
    /// row-major order of the other axes. A sum is divided by `divisor`: 1 keeps it, the length of
    /// a line makes it the mean. An axis without elements gives sums of `0.0`; the caller has made
    /// sure that the smallest or largest is not asked of one.
    pub(crate) fn reduce(&self, reduction: Reduction, divisor: T, result: &mut [T]) {
        let finish = |part: &mut [T]| match reduction {
            Reduction::Sum | Reduction::Squares if divisor != T::of(1) => {
                for value in part {
                    *value = *value / divisor;
                }
            }
            Reduction::Root => {
                for value in part {
                    *value = (*value / divisor).root();
                }
            }
            _ => {}
        };
        if self.axis.length == 0 {
            result.fill(T::ZERO);
            return finish(result);
        }
        let weight = if reduction == Reduction::Sum { 1 } else { 2 };
        let work = self.axis.length.saturating_mul(weight);
        if self.pairwise() {
            let reduce = |line: Line<T>| match reduction {
                Reduction::Sum => line.sum(),
                Reduction::Min => line.extreme(T::lt, T::ge),
                Reduction::Max => line.extreme(T::gt, T::le),
                Reduction::Squares | Reduction::Root => line.squares(),
            };
            self.each_line(result, work, reduce, finish);
        } else {
            self.each_row(result, work, |rows, to| {
                match reduction {
                    Reduction::Sum => rows.sum(to),
                    Reduction::Min => rows.extreme(to, T::lt),
                    Reduction::Max => rows.extreme(to, T::gt),
                    Reduction::Squares | Reduction::Root => rows.squares(to),
                }
                finish(to);
            });
        }
    }

    /// Whether the axis is the innermost, so that a line is summed in the pairwise tree.
    fn pairwise(&self) -> bool {
        let apart = self.axis.stride.unsigned_abs();
        self.kept
            .iter()
            .all(|other| other.stride.unsigned_abs() > apart)
    }

    /// How many lines lie in a row along the last of the other axes, and how many elements apart
    /// neighbours there are.
    fn row(&self) -> (usize, isize) {
        self.kept
            .last()
            .map_or((1, 1), |last| (last.length, last.stride))
    }

    /// The address of the first element of line number `line`.
    fn start(&self, line: usize) -> *const T {
        let (mut above, mut data) = (line, self.data);
        for other in self.kept.iter().rev() {
            data = data.wrapping_offset(signed(above % other.length) * other.stride);
            above /= other.length;
        }
        data
    }

    /// Sets each element of `result` to what `reduce` gives for its line, which takes `work`
    /// additions, and lets `finish` change them, several at a time.
    fn each_line(
        &self,
        result: &mut [T],
        work: usize,
        reduce: impl Fn(Line<T>) -> T + Sync,
        finish: impl Fn(&mut [T]) + Sync,
    ) {
        let (across, step) = self.row();
        let several = |number: usize, to: &mut [T]| {
            let first = self.start(number);
            for (place, to) in (0..).zip(&mut *to) {
                *to = reduce(Line {
                    data: first.wrapping_offset(place * step),
                    axis: self.axis,
                });
            }
            finish(to);
        };
        if result.len() < FEW {
            // The cores share the tree of a long line instead.
            for (number, to) in result.iter_mut().enumerate() {
                several(number, std::slice::from_mut(to));
            }
            return;
        }
        let width = (WIDTH / self.axis.length).max(1);
        share(result, across, width, work, &several);
    }

    /// Lets `reduce` fill `result` a part at a time, from the lines that belong to the part, each
    /// of which takes `work` additions.
    fn each_row(&self, result: &mut [T], work: usize, reduce: impl Fn(Rows<T>, &mut [T]) + Sync) {
        let (across, step) = self.row();
        share(result, across, WIDTH, work, &|line, to| {
            let rows = Rows {
                data: self.start(line),
                axis: self.axis,
                step,
            };
            reduce(rows, to);
        });
    }
}

/// Whether `value` is a NaN.
#[inline]
#[allow(clippy::eq_op, reason = "only a NaN differs from itself")]
fn is_nan<T: PartialEq>(value: &T) -> bool {
    value != value
}

/// Lets `body` fill `result` a part at a time, the parts on every core when they take [`SHARED`]
/// additions or more. A part is at most `width` elements of one of the runs of `across`
/// elements that `result` is made of, and `body` gets the number of its first element. Each element
/// takes `work` additions.
fn share<T: Send>(
    result: &mut [T],
    across: usize,
    width: usize,
    work: usize,
    body: &(impl Fn(usize, &mut [T]) + Sync),
) {
    if result.len().saturating_mul(work) < SHARED {
        for (row, part) in result.chunks_mut(across.max(1)).enumerate() {
            for (number, part) in part.chunks_mut(width).enumerate() {
                body(row * across + number * width, part);
            }
        }
        return;
    }
    let count = result.len();
    let parts = across.div_ceil(width);
    let to = Apart::new(result.as_mut_ptr());
    let rows = count / across.max(1);
    run(i64::try_from(rows * parts).unwrap_or(0), &|chunk| {
        for part in chunk.start..chunk.end {
            let part = usize::try_from(part).unwrap_or(0);
            let row = part / parts * across;
            let start = row + part % parts * width;
            let end = (start + width).min(row + across);
            // SAFETY: the part lies within `result`, and no two parts share an element.
            #[allow(unsafe_code, reason = "each core writes the parts of its own chunks")]
            let part = unsafe {
                std::slice::from_raw_parts_mut(to.address().wrapping_add(start), end - start)
            };
            body(start, part);
        }
    });
}

/// `count` as an offset. An array of that many elements fits in memory, so it always does.
fn signed(count: usize) -> isize {
    isize::try_from(count).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::{Axis, FEW, Lines, Real, Reduction, SHARED, WIDTH};

    /// Every reduction.
    const ALL: [Reduction; 5] = [
        Reduction::Sum,
        Reduction::Min,
        Reduction::Max,
        Reduction::Squares,
        Reduction::Root,
    ];

    /// What the sums are divided by.
    fn divisor<T: Real>() -> T {
        T::of(3)
    }

    /// The axis of `length` places `stride` elements apart.
    fn axis(length: usize, stride: isize) -> Axis {
        Axis { length, stride }
    }

    /// `reduction` of each line along `along` of the array whose element 0 is `values[first]`, by
    /// [`Lines`].
    #[allow(unsafe_code, reason = "reads an array as compiled code asks for it")]
    fn reduced<T: Real>(
        (values, first): (&[T], usize),
        along: Axis,
        others: &[Axis],
        reduction: Reduction,
    ) -> Vec<T> {
        let mut result = vec![T::NEGATIVE_ZERO; others.iter().map(|other| other.length).product()];
        // SAFETY: every case below stays within `values`.
        let lines = unsafe { Lines::new(&raw const values[first], along, others.iter().copied()) };
        lines.reduce(reduction, divisor(), &mut result);
        result
    }

    /// The same, one element at a time as the module's documentation says.
    fn described(
        (values, first): (&[f64], usize),
        along: Axis,
        others: &[Axis],
        reduction: Reduction,
    ) -> Vec<f64> {
        let pairwise = others
            .iter()
            .all(|other| other.length == 1 || other.stride.abs() > along.stride.abs());
        let add = |line: &[f64]| {
            if pairwise {
                return crate::sum::sum(line, 0.0, -0.0);
            }
            line.iter().fold(0.0, |total, value| total + value)
        };
        let count = others.iter().map(|other| other.length).product();
        let mut result = Vec::new();
        for number in 0..count {
            let mut above = number;
            let mut start = isize::try_from(first).unwrap_or(0);
            for other in others.iter().rev() {
                start += isize::try_from(above % other.length).unwrap_or(0) * other.stride;
                above /= other.length;
            }
            let line: Vec<f64> = (0..)
                .take(along.length)
                .map(|place| values[usize::try_from(start + place * along.stride).unwrap_or(0)])
                .collect();
            result.push(match reduction {
                Reduction::Sum => add(&line) / divisor::<f64>(),
                Reduction::Squares | Reduction::Root => {
                    let mean = add(&line) / f64::of(line.len());
                    let squares: Vec<f64> = line
                        .iter()
                        .map(|value| (value - mean) * (value - mean))
                        .collect();
                    let sum = add(&squares) / divisor::<f64>();
                    if reduction == Reduction::Root {
                        sum.sqrt()
                    } else {
                        sum
                    }
                }
                Reduction::Min | Reduction::Max => line.iter().fold(line[0], |best, &value| {
                    let better = if reduction == Reduction::Min {
                        value < best
                    } else {
                        value > best
                    };
                    if better || value.is_nan() {
                        value
                    } else {
                        best
                    }
                }),
            });
        }
        result
    }

    /// `count` numbers without a pattern, among them zeros of both signs.
    fn numbers(count: usize) -> Vec<f64> {
        let mut value = 0.1_f64;
        (0..count)
            .map(|place| {
                value = 3.9 * value * (1.0 - value);
                match place % 97 {
                    5 => 0.0,
                    6 => -0.0,
                    _ => value - 0.4,
                }
            })
            .collect()
    }

    /// The bits of `values`, which tell zeros and NaNs apart.
    fn bits(values: &[f64]) -> Vec<u64> {
        values.iter().map(|value| value.to_bits()).collect()
    }

    /// Whole arrays along each axis, and views of them that are transposed, reversed and thinned,
    /// small and large enough for the cores to share, give the bits of going element by element.
    #[test]
    fn every_layout_has_the_bits_described() {
        let plain = numbers(3 * SHARED);
        let wide = WIDTH + 7;
        let step = isize::try_from(wide).unwrap_or(0);
        let rows = SHARED / wide + 3;
        let cases = [
            // 5 matrices of 6 by 7, along each axis.
            (0, axis(5, 42), vec![axis(6, 7), axis(7, 1)]),
            (0, axis(6, 7), vec![axis(5, 42), axis(7, 1)]),
            (0, axis(7, 1), vec![axis(5, 42), axis(6, 7)]),
            // Backwards, every second element, and transposed.
            (209, axis(5, -42), vec![axis(6, 7), axis(3, -2)]),
            (209, axis(3, -2), vec![axis(5, -42), axis(6, -7)]),
            (0, axis(6, 7), vec![axis(7, 1), axis(5, 42)]),
            // Axes of length 1, which are no loops.
            (0, axis(300, 1), vec![axis(1, 1)]),
            (0, axis(1, 300), vec![axis(300, 1)]),
            // A row longer than a core takes at once, small and shared.
            (0, axis(3, step), vec![axis(wide, 1)]),
            (0, axis(rows, step), vec![axis(wide, 1)]),
            (0, axis(rows, step), vec![axis(2, 1), axis(wide / 3, 3)]),
            (1, axis(wide - 1, 1), vec![axis(rows, step)]),
            (0, axis(wide / 2, 2), vec![axis(rows, step)]),
            // Few long lines, and many short ones.
            (0, axis(SHARED, 1), vec![axis(FEW - 5, 1 << 19)]),
            (0, axis(40, 1), vec![axis(SHARED / 40 + 9, 40)]),
        ];
        let signed = |sign: f64| {
            // The zeros keep their signs, so that they are the extremes.
            let far = |&value: &f64| {
                if value == 0.0 {
                    value
                } else {
                    sign * value.abs()
                }
            };
            plain.iter().map(far).collect::<Vec<f64>>()
        };
        let mut missing = plain.clone();
        for place in [3, 200, 5000, SHARED / 2] {
            missing[place] = f64::NAN;
        }
        for values in [&plain, &signed(1.0), &signed(-1.0), &missing] {
            for (first, along, others) in &cases {
                for reduction in ALL {
                    let array = (&values[..], *first);
                    let found = reduced(array, *along, others, reduction);
                    let expected = described(array, *along, others, reduction);
                    assert_eq!(
                        bits(&found),
                        bits(&expected),
                        "{reduction:?} along {along:?} of {others:?}"
                    );
                }
            }
        }
    }

    /// An array with an axis of no elements has sums of zero along it, and none along the others.
    #[test]
    fn empty_axes_give_zeros_or_nothing() {
        let values = [1.0, 2.0];
        for reduction in [Reduction::Sum, Reduction::Squares] {
            let sums = reduced((&values, 0), axis(0, 3), &[axis(3, 1)], reduction);
            assert_eq!(bits(&sums), bits(&[0.0; 3]));
            assert!(reduced((&values, 0), axis(3, 1), &[axis(0, 3)], reduction).is_empty());
        }
    }

    /// `f32` elements are added as `f32`, as `NumPy` adds them.
    #[test]
    fn narrow_floats_stay_narrow() {
        let values = [1.0_f32, 1e8, -1e8, 1.0, 2.0, 3.0];
        let sums = reduced((&values, 0), axis(3, 1), &[axis(2, 3)], Reduction::Sum);
        assert_eq!(sums, [0.0, 2.0]);
        let sums = reduced((&values, 0), axis(2, 3), &[axis(3, 1)], Reduction::Sum);
        assert_eq!(sums, [2.0 / 3.0, (1e8 + 2.0) / 3.0, (-1e8 + 3.0) / 3.0]);
    }
}
