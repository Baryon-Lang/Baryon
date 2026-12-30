//! Reductions along an axis against going element by element.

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
    (before, after): (&[Axis], &[Axis]),
    reduction: Reduction,
) -> Vec<T> {
    let count = before.iter().chain(after).map(|other| other.length);
    let mut result = vec![T::NEGATIVE_ZERO; count.product()];
    // SAFETY: every case below stays within `values`.
    let lines = unsafe { Lines::new(&raw const values[first], along, before, after) };
    lines.reduce(reduction, divisor(), &mut result);
    result
}

/// The same, one element at a time as the module's documentation says.
fn described(
    (values, first): (&[f64], usize),
    along: Axis,
    (before, after): (&[Axis], &[Axis]),
    reduction: Reduction,
) -> Vec<f64> {
    let others = [before, after].concat();
    let innermost = others
        .iter()
        .all(|other| other.length == 1 || other.stride.abs() > along.stride.abs());
    let last = after.iter().all(|other| other.length == 1);
    let add = |line: &[f64], tree: bool| {
        if tree {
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
            Reduction::Sum => add(&line, innermost) / divisor::<f64>(),
            Reduction::Squares | Reduction::Root => {
                let mean = add(&line, innermost) / f64::of(line.len());
                let squares: Vec<f64> = line
                    .iter()
                    .map(|value| (value - mean) * (value - mean))
                    .collect();
                let sum = add(&squares, last) / divisor::<f64>();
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
        (0, vec![], axis(5, 42), vec![axis(6, 7), axis(7, 1)]),
        (0, vec![axis(5, 42)], axis(6, 7), vec![axis(7, 1)]),
        (0, vec![axis(5, 42), axis(6, 7)], axis(7, 1), vec![]),
        // Backwards and every second element.
        (209, vec![], axis(5, -42), vec![axis(6, 7), axis(3, -2)]),
        (209, vec![axis(5, -42), axis(6, -7)], axis(3, -2), vec![]),
        // Transposed: the innermost axis first, and the last axis not the innermost.
        (0, vec![], axis(7, 1), vec![axis(5, 42), axis(6, 7)]),
        (0, vec![axis(7, 1), axis(5, 42)], axis(6, 7), vec![]),
        (0, vec![axis(7, 1)], axis(5, 42), vec![axis(6, 7)]),
        (0, vec![], axis(wide, 1), vec![axis(rows, step)]),
        (0, vec![axis(wide, 1)], axis(rows, step), vec![]),
        // Axes of length 1, which are no loops.
        (0, vec![], axis(300, 1), vec![axis(1, 1)]),
        (0, vec![], axis(1, 300), vec![axis(300, 1)]),
        // A row longer than a core takes at once, small and shared.
        (0, vec![], axis(3, step), vec![axis(wide, 1)]),
        (0, vec![], axis(rows, step), vec![axis(wide, 1)]),
        (
            0,
            vec![],
            axis(rows, step),
            vec![axis(2, 1), axis(wide / 3, 3)],
        ),
        (1, vec![axis(rows, step)], axis(wide - 1, 1), vec![]),
        (0, vec![axis(rows, step)], axis(wide / 2, 2), vec![]),
        // Few long lines, and many short ones.
        (0, vec![axis(FEW - 5, 1 << 19)], axis(SHARED, 1), vec![]),
        (0, vec![axis(SHARED / 40 + 9, 40)], axis(40, 1), vec![]),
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
        for (first, before, along, after) in &cases {
            for reduction in ALL {
                let array = (&values[..], *first);
                let found = reduced(array, *along, (before, after), reduction);
                let expected = described(array, *along, (before, after), reduction);
                assert_eq!(
                    bits(&found),
                    bits(&expected),
                    "{reduction:?} along {along:?} between {before:?} and {after:?}"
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
        let sums = reduced((&values, 0), axis(0, 3), (&[], &[axis(3, 1)]), reduction);
        assert_eq!(bits(&sums), bits(&[0.0; 3]));
        assert!(reduced((&values, 0), axis(3, 1), (&[axis(0, 3)], &[]), reduction).is_empty());
    }
}

/// `f32` elements are added as `f32`, as `NumPy` adds them.
#[test]
fn narrow_floats_stay_narrow() {
    let values = [1.0_f32, 1e8, -1e8, 1.0, 2.0, 3.0];
    let sums = reduced(
        (&values, 0),
        axis(3, 1),
        (&[axis(2, 3)], &[]),
        Reduction::Sum,
    );
    assert_eq!(sums, [0.0, 2.0]);
    let sums = reduced(
        (&values, 0),
        axis(2, 3),
        (&[], &[axis(3, 1)]),
        Reduction::Sum,
    );
    assert_eq!(sums, [2.0 / 3.0, (1e8 + 2.0) / 3.0, (-1e8 + 3.0) / 3.0]);
}
