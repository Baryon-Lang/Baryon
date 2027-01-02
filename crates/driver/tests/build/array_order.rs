//! `Array.sort`, `a.sort()`, `Array.flip`, `Array.searchsorted` and `Array.unique` (roadmap
//! 1.14.29), built and run: each program prints what the same lines print in `NumPy` 2.5.5, but
//! where a comment says why not.

use super::examples::prints;
use super::{baryon_build, package};
use std::process::Command;

/// Sorting and reversing by both axes, of floats with NaN, infinities and both zeros, of a slice
/// in place, through an `InOut` parameter and a type parameter, of `bool`s, bytes, a frame's
/// column and nothing. The two zeros keep the order they stand in, where `NumPy`'s default sort
/// may turn them round.
#[test]
fn sorted_and_flipped_arrays_are_numpys() {
    let program = "\
from math import inf, nan


def order(a: InOut[Array[f64, 1]]) -> None:
    a.sort()


def middle[T: Number](a: Array[T, 1]) -> T:
    return Array.sort(a)[len(a) // 2]


def main() -> None:
    x = Array([3.0, nan, -0.0, 0.0, -inf, 2.5, nan, inf])
    print(Array.sort(x), Array.unique(x))
    order(x)
    print(x)
    part = Array([9, 8, 7, 6, 5])
    part[1:4].sort()
    print(part, middle(part[::-1]))
    m = Array([[3, 1, 2], [9, 0, 4]])
    print(Array.sort(m), Array.sort(m, axis=-1), Array.sort(m, -2))
    print(Array.flip(m), Array.flip(m, axis=0), Array.flip(m, axis=1))
    print(Array.flip(Array([True, False])))
    small = Array([3, 1, 3]).astype(u8)
    print(Array.sort(small), Array.unique(small, return_index=False))
    empty: Array[f64, 1] = Array.zeros(0)
    print(len(Array.sort(empty)), len(Array.unique(empty)), len(Array.flip(empty)))
    print(Array.searchsorted(empty, 1.0), len(Array.unique(empty, return_counts=True)[1]))
    df = DataFrame({\"a\": Array([3, 1, 2])})
    print(Array.sort(df.a), Array.unique(m.reshape(m.size)))
";
    let expected = "\
[-inf -0.   0.   2.5  3.   inf  nan  nan] [-inf -0.   2.5  3.   inf  nan]
[-inf -0.   0.   2.5  3.   inf  nan  nan]
[9 6 7 8 5] 7
[[1 2 3]
 [0 4 9]] [[1 2 3]
 [0 4 9]] [[3 0 2]
 [9 1 4]]
[[4 0 9]
 [2 1 3]] [[9 0 4]
 [3 1 2]] [[2 1 3]
 [4 0 9]]
[False  True]
[1 3 3] [1 3]
0 0 0
0 0
[1 2 3] [0 1 2 3 4 9]
";
    prints("array-order-sorted", program, expected).unwrap();
}

/// `Array.flip` of rank 3, along each axis counted from either end and along all three, of
/// numbers and of `bool`s, and of an array without elements (roadmap 1.14.38).
#[test]
fn a_flipped_stack_is_numpys() {
    let program = "\
def main() -> None:
    c = Array.arange(8).reshape(2, 2, 2).copy()
    print(Array.flip(c).flatten(), Array.flip(c, axis=None).flatten())
    print(Array.flip(c, axis=0).flatten(), Array.flip(c, axis=-3).flatten())
    print(Array.flip(c, 1).flatten(), Array.flip(c, axis=-2).flatten())
    print(Array.flip(c, axis=2).flatten(), Array.flip(c, axis=-1).flatten())
    print(Array.flip(c > 6, axis=2)[1, 1, :], Array.flip(c[:, :, 0:1], axis=0).shape)
    print(Array.flip(Array.zeros((2, 0, 3)), axis=1).shape)
";
    let expected = "\
[7 6 5 4 3 2 1 0] [7 6 5 4 3 2 1 0]
[4 5 6 7 0 1 2 3] [4 5 6 7 0 1 2 3]
[2 3 0 1 6 7 4 5] [2 3 0 1 6 7 4 5]
[1 0 3 2 5 4 7 6] [1 0 3 2 5 4 7 6]
[ True False] (2, 2, 1)
(2, 0, 3)
";
    prints("array-order-flipped-stack", program, expected).unwrap();
}

/// Every combination of the three arrays `unique` can add, in the order `NumPy` gives them, and
/// `searchsorted` on both sides, past both ends, of one number and of several, NaN included.
#[test]
fn distinct_elements_and_positions_are_numpys() {
    let program = "\
from math import nan


def main() -> None:
    a = Array([11, 11, 12, 13, 14, 15, 16, 17, 12, 13, 11, 14, 18, 19, 20])
    print(Array.unique(a, return_index=True)[1])
    print(Array.unique(a, return_inverse=True)[1])
    print(Array.unique(a, return_counts=True)[1])
    values, first, inverse = Array.unique(a, return_index=True, return_inverse=True)
    print(values, first, (values[inverse] == a).all())
    values, first, counts = Array.unique(a, return_counts=True, return_index=True)
    print(values, first, counts)
    values, inverse, counts = Array.unique(a, return_inverse=True, return_counts=True)
    print(values, inverse.max(), counts.sum())
    values, first, inverse, counts = Array.unique(
        a, return_index=True, return_inverse=True, return_counts=True
    )
    print(values, first, inverse, counts)
    s = Array([1.0, 2.0, 2.0, 3.5, nan])
    print(Array.searchsorted(s, 2.0), Array.searchsorted(s, 2.0, side=\"right\"))
    print(Array.searchsorted(s, 9), Array.searchsorted(s, nan), Array.searchsorted(s, v=2.0))
    print(Array.searchsorted(s, Array([0.0, 2.0, 3.5, nan]), side=\"right\"))
";
    let expected = "\
[ 0  2  3  4  5  6  7 12 13 14]
[0 0 1 2 3 4 5 6 1 2 0 3 7 8 9]
[3 2 2 2 1 1 1 1 1 1]
[11 12 13 14 15 16 17 18 19 20] [ 0  2  3  4  5  6  7 12 13 14] True
[11 12 13 14 15 16 17 18 19 20] [ 0  2  3  4  5  6  7 12 13 14] [3 2 2 2 1 1 1 1 1 1]
[11 12 13 14 15 16 17 18 19 20] 9 15
[11 12 13 14 15 16 17 18 19 20] [ 0  2  3  4  5  6  7 12 13 14] [0 0 1 2 3 4 5 6 1 2 0 3 7 8 9] [3 2 2 2 1 1 1 1 1 1]
1 3
4 4 1
[0 3 4 5]
";
    prints("array-order-unique", program, expected).unwrap();
}

/// The examples of the reference page print what it says.
#[test]
fn the_reference_examples_print_what_they_say() {
    let page = include_str!("../../../../docs/reference/array-order.md");
    let blocks: Vec<&str> = page
        .split("```")
        .filter_map(|block| {
            block
                .strip_prefix("python\n")
                .or_else(|| block.strip_prefix("text\n"))
        })
        .collect();
    assert_eq!(blocks.len(), 4);
    for (index, example) in blocks.chunks(2).enumerate() {
        prints(&format!("array-order-page-{index}"), example[0], example[1]).unwrap();
    }
}

/// An axis a matrix does not have and a `side` that is neither panic with `NumPy`'s messages.
#[test]
fn an_axis_or_side_that_is_not_one_panics() {
    let calls = [
        (
            "Array.sort(m, axis=2)",
            "axis 2 is out of bounds for array of dimension 2",
        ),
        (
            "Array.flip(m, axis=-3)",
            "axis -3 is out of bounds for array of dimension 2",
        ),
        (
            "Array.flip(Array.zeros((1, 1, 1)), axis=3)",
            "axis 3 is out of bounds for array of dimension 3",
        ),
        (
            "Array.searchsorted(m[0, :], 1, side=\"middle\")",
            "side must be 'left' or 'right' (got 'middle')",
        ),
    ];
    for (index, (call, message)) in calls.into_iter().enumerate() {
        let program = format!("def main() -> None:\n    m = Array([[1, 2]])\n    print({call})\n");
        let name = format!("array-order-refused-{index}");
        let directory = package(&name, &[("main.byn", &program)]).unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{output:?}");
        let ran = Command::new(&executable).output().unwrap();
        assert_eq!(ran.status.code(), Some(101), "{call}");
        let errors = String::from_utf8_lossy(&ran.stderr).into_owned();
        let expected = format!("panic: assertion failed: {message}");
        assert_eq!(errors.lines().next(), Some(expected.as_str()), "{call}");
    }
}

/// A generic function, where the compiler knows a column's type only in each instance, puts an
/// array in the same order as a function that names the type (roadmap 1.14.43): each type, at the
/// lengths where the sorts change their method, with ties, NaN, infinities and both zeros, and
/// integers past 2**53 and 2**62.
#[test]
fn generic_functions_sort_as_named_types_do() {
    let program = "\
from math import inf, nan
from random import Philox


def positions[T: Number](a: Array[T, 1]) -> Array[i64, 1]:
    return a.argsort()


def differ(one: Array[i64, 1], other: Array[i64, 1]) -> int:
    return sum((one != other).astype(i64))


def main() -> None:
    draws = Philox(43)
    for count in [0, 1, 2, 5, 32, 33, 300, 4096, 4097, 100001]:
        floats = Array.zeros(count)
        for at in range(count):
            draw = draws.uniform() * 40.0 - 20.0
            floats[at] = draw if at % 3 > 0 else f64(int(draw))
            if at % 11 == 4:
                floats[at] = nan
            elif at % 97 == 31:
                floats[at] = inf if at % 2 == 0 else -inf
        singles = floats.astype(f32)
        near = Array.zeros(count, i64)
        for at in range(count):
            near[at] = int(draws.uniform() * 50.0)
        wide = near * 1000003 - 20000000
        far = near * 180000000000000007 - 4500000000000000000
        big = near.astype(u64) * u64(360000000000000007)
        wrong = (
            differ(positions(floats), floats.argsort())
            + differ(positions(singles), singles.argsort())
            + differ(positions(near), near.argsort())
            + differ(positions(wide), wide.argsort())
            + differ(positions(far), far.argsort())
            + differ(positions(big), big.argsort())
        )
        kept = 0
        for order in [positions(floats), positions(near), positions(wide), positions(far)]:
            kept += len(Array.unique(order))
        steps = 0
        order = positions(far)
        for at in range(1, count):
            before = far[order[at - 1]]
            value = far[order[at]]
            if before > value or before == value and order[at - 1] > order[at]:
                steps += 1
        print(count, wrong, kept == 4 * count, steps)
";
    let expected: String = [0, 1, 2, 5, 32, 33, 300, 4096, 4097, 100_001]
        .map(|count| format!("{count} 0 True 0\n"))
        .concat();
    prints("generic-order", program, &expected).unwrap();
}

/// Floats and whole numbers sorted by their bits (roadmap 1.14.45) are in rising order with NaN
/// last, equal ones as they came, at the lengths where the sort changes its method, and
/// `Array.sort` gives the numbers at those positions to the bit. The arrays are numbers spread
/// evenly, of very different sizes and signs, already in order, close together but for a few far
/// away, which takes every pass, with both zeros, falling, falling by threes of equal numbers
/// (roadmap 1.14.51), in order but for one NaN, and with NaN and infinities. The length before the last is divided into four
/// parts (roadmap 1.14.68), and the numbers far away are outside the sample's dividers. The last is
/// shared among the cores by the runtime's sort of `f64`s too (roadmap 2.72).
#[test]
fn numbers_sorted_by_their_bits_are_in_stable_order() {
    let program = "\
from math import exp, inf, nan
from random import Philox


def before[T: Number](x: T, y: T) -> bool:
    return x < y or (y != y and x == x)


def misplaced[T: Number](a: Array[T, 1]) -> int:
    order = a.argsort()
    found = Array.fill(len(a), 0)
    for at in order:
        found[at] += 1
    wrong = 0
    for at in range(len(a)):
        wrong += 0 if found[at] == 1 else 1
        if at > 0:
            i = order[at - 1]
            j = order[at]
            wrong += 0 if before(a[i], a[j]) or (not before(a[j], a[i]) and i < j) else 1
    kept = (Array.sort(a).tobytes() == a[order].tobytes()).all()
    return wrong if kept else -1


def made(kind: int, count: int, draws: InOut[Philox]) -> Array[f64, 1]:
    a = Array.zeros(count)
    for at in range(count):
        draw = draws.uniform()
        if kind == 0:
            a[at] = draw
        elif kind == 1:
            a[at] = exp(1200.0 * draw - 600.0) * (1.0 if at % 3 > 0 else -1.0)
        elif kind == 2:
            a[at] = f64(at)
        elif kind == 3:
            a[at] = 1.0 + 1.0e-9 * draw if at % 50 > 0 else 1.0e300
        elif kind == 4:
            a[at] = -0.0 if draw < 0.3 else (0.0 if draw < 0.6 else draw - 0.8)
        elif kind == 5:
            a[at] = -0.5 * f64(at)
        elif kind == 6:
            a[at] = -f64(at // 3)
        elif kind == 7:
            a[at] = nan if at == 70000 else f64(at)
        else:
            a[at] = nan if draw < 0.1 else (inf if draw < 0.2 else (-inf if draw < 0.3 else draw))
    return a


def main():
    draws = Philox(3)
    for count in [0, 1, 2, 32, 33, 300, 5000, 100000, 200001, 300001]:
        wrong = 0
        for kind in range(9):
            wrong += abs(misplaced(made(kind, count, draws)))
        whole = Array.zeros(count, i64)
        for at in range(count):
            whole[at] = int((draws.uniform() - 0.5) * 1.8e19)
            if at % 7 == 3:
                whole[at] = whole[at - 1]
        near = Array([int((draws.uniform() - 0.5) * 3.0 * f64(count)) for at in range(count)])
        print(count, wrong, misplaced(whole), misplaced(near), misplaced(Array.sort(near)))
";
    let expected: String = [0, 1, 2, 32, 33, 300, 5000, 100_000, 200_001, 300_001]
        .map(|count| format!("{count} 0 0 0 0\n"))
        .concat();
    prints("sorted-by-bits", program, &expected).unwrap();
}
