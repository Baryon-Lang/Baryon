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
//! The squared distances from the mean are added as a new array of them would be, whose innermost
//! axis is its last: a transposed array can take its means in one order and its squares in the
//! other.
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
#[cfg(test)]
mod tests;

/// The lines that one core reduces together along an axis that is not the innermost.
const WIDTH: usize = 1024;

/// The lines along the innermost axis below which the cores share the additions of one line, not
/// the lines.
const FEW: usize = 8;

/// The parts that a small number of lines is cut into for the cores, narrower than [`WIDTH`]: enough
/// to keep four cores busy when one of them is slower.
const PARTS: usize = 8;

/// The fewest lines of such a part. Narrower ones leave more of each row to be fetched again.
const NARROW: usize = 64;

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
    /// Whether no axis longer than 1 follows the axis reduced.
    last: bool,
}

/// The order that numbers along a line are added in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Order {
    /// In the pairwise tree of the [`sum`](crate::sum) module.
    Tree,
    /// From the first to the last, starting at `0.0`.
    OneByOne,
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
    /// The lines along `axis` of the array at `data`, whose other axes are `before` and `after`, in
    /// order.
    ///
    /// # Safety
    ///
    /// Every element the lengths and strides reach from `data` is initialized, and nothing writes
    /// it while the lines live.
    #[allow(unsafe_code, reason = "reads an array compiled code points to")]
    pub(crate) unsafe fn new(data: *const T, axis: Axis, before: &[Axis], after: &[Axis]) -> Self {
        let last = after.iter().all(|other| other.length == 1);
        let mut kept: Vec<Axis> = Vec::new();
        let others = before.iter().chain(after).copied();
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
        Self {
            data,
            axis,
            kept,
            last,
        }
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
        let order = self.order();
        let squares = if self.last {
            Order::Tree
        } else {
            Order::OneByOne
        };
        let spread = matches!(reduction, Reduction::Squares | Reduction::Root);
        if order == Order::Tree || (spread && squares == Order::Tree) {
            let reduce = |line: Line<T>| match reduction {
                Reduction::Sum => line.sum(order),
                Reduction::Min => line.extreme(T::lt, T::ge),
                Reduction::Max => line.extreme(T::gt, T::le),
                Reduction::Squares | Reduction::Root => line.squares(order, squares),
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

    /// The order that the elements of a line are added in: the tree when the axis is the innermost.
    fn order(&self) -> Order {
        let apart = self.axis.stride.unsigned_abs();
        let mut others = self.kept.iter();
        if others.all(|other| other.stride.unsigned_abs() > apart) {
            Order::Tree
        } else {
            Order::OneByOne
        }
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
    let rows = count / across.max(1);
    let width = if rows * across.div_ceil(width) < PARTS {
        across.div_ceil(PARTS).max(NARROW).min(width)
    } else {
        width
    };
    let parts = across.div_ceil(width);
    let to = Apart::new(result.as_mut_ptr());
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
