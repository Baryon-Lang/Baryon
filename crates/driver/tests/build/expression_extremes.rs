//! The smallest and largest element of a whole-array expression, `abs(a - b).max()`, found
//! without storing the expression (roadmap 3.9.2), built and run: the same bits as the stored
//! array gives, and the same panics.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// Each extreme against that of the same expression kept in a variable, which is stored: rows on
/// both sides of a run of 128, zeros of both signs, infinities, a NaN at the start, the middle
/// and the end, broadcasting, views, matrices and their transposes, `f32`s, every width of
/// integer, `min(e)` and `max(e)`, and arrays the expression uses last.
#[test]
fn expression_extremes_have_the_bits_of_the_stored_array() {
    let program = "\
from math import copysign, inf, nan


def differs(a: f64, b: f64) -> int:
    same = (a != a and b != b) or (a == b and copysign(1.0, a) == copysign(1.0, b))
    return int(not same)


def lines(a: Array[f64, 1], b: Array[f64, 1]) -> int:
    gap = abs(a - b)
    count = differs(abs(a - b).max(), gap.max()) + differs(max(abs(a - b)), gap.max())
    scaled = a * 0.5 - 1.0
    count += differs((a * 0.5 - 1.0).min(), scaled.min())
    count += differs(min(a * 0.5 - 1.0), scaled.min())
    turned = -a
    count += differs((-a).max(), turned.max()) + differs((-a).min(), turned.min())
    skipped = -a[::-2]
    count += differs((-a[::-2]).max(), skipped.max())
    single = a.astype(f32)
    double = single + single
    count += differs(f64((single + single).max()), f64(double.max()))
    count += differs((a.copy() + b.copy()).max(), (a + b).copy().max())
    return count


def grids(a: Array[f64, 2], row: Array[f64, 1]) -> int:
    moved = a - row
    count = differs((a - row).max(), moved.max()) + differs((a - row).min(), moved.min())
    across = a.T * 2.0
    count += differs((a.T * 2.0).max(), across.max())
    table = row[:, None] - row[None, :]
    count += differs((row[:, None] - row[None, :]).max(), table.max())
    return count


def whole(a: Array[int, 1]) -> int:
    kept = 3 - a
    count = int((3 - a).max() != kept.max()) + int((3 - a).min() != kept.min())
    count += int(max(3 - a) != kept.max())
    small = a.astype(i8)
    least = small // i8(2)
    count += int((small // i8(2)).min() != least.min())
    large = abs(a).astype(u64)
    more = large + u64(1)
    count += int((large + u64(1)).max() != more.max())
    count += int((large + u64(1)).min() != more.min())
    return count


def main() -> None:
    count = 0
    seed = 1
    for size in [1, 2, 7, 8, 9, 13, 127, 128, 129, 256, 300]:
        a: Array[f64, 1] = Array.zeros(size)
        for i in range(size):
            seed = (seed * 16807) % 2147483647
            a[i] = f64(seed % 200 - 100)
        b = a[::-1].copy()
        count += lines(a, b) + whole(a.astype(int))
        for place in [0, size // 2, size - 1]:
            for value in [inf, -inf, nan]:
                spot = a.copy()
                spot[place] = value
                count += lines(spot, b) + lines(b, spot)
        for first in [0.0, -0.0]:
            zeros = Array.fill(size, first)
            zeros[size // 2:] = -first
            count += lines(zeros, zeros)
            zeros[:size // 3] = 1.0
            count += lines(zeros, b)
        grid: Array[f64, 2] = Array.zeros((3, size))
        for i in range(3):
            grid[i, :] = a * f64(i - 1)
        count += grids(grid, a) + grids(grid, Array.fill(size, 0.5))
    print(count)
    print((Array.fill(3, -inf) * 1.0).max(), (Array.fill(3, inf) * 1.0).min())
";
    prints("expression-extremes", program, "0\n-inf inf\n").unwrap();
}

/// An expression with no elements panics as an empty array does, lengths that do not match
/// panic first, and an integer overflow inside the expression panics in a debug build.
#[test]
fn expression_extremes_panic_as_before() {
    let cases = [
        (
            ("empty", "0", "0", "(a - b).max()"),
            "panic: `(a - b).max()` of an empty array\n  --> main.byn:2:12\n",
        ),
        (
            ("mismatch", "3", "4", "(a - b).min()"),
            "panic: array lengths differ in dimension 0: 3 and 4\n  --> main.byn:2:13\n",
        ),
        (
            ("overflow", "2", "2", "(a + b + 9223372036854775807).max()"),
            "panic: integer overflow in `+`\n  --> main.byn:2:13\n",
        ),
    ];
    for ((name, left, right, call), expected) in cases {
        let program = format!(
            "\
def largest(a: Array[int, 1], b: Array[int, 1]) -> int:
    return {call}


def main() -> None:
    print(largest(Array.ones({left}).astype(int), Array.ones({right}).astype(int)))
"
        );
        let directory = package(&format!("extreme-{name}"), &[("main.byn", &program)]).unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).output().unwrap();
        assert_eq!(ran.status.code(), Some(101), "{name}");
        assert_eq!(panic_report(&ran), expected, "{name}");
    }
}
