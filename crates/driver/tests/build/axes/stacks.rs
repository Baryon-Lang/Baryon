//! `min`, `max`, `var` and `std` along the axes before the last, as images of a stack are combined
//! (roadmap 3.10.29), against loops and stored squares written out by hand.

use super::run;
use std::io;

/// Stacks of several shapes, axes of length 1 before and after the reduced one among them, of
/// numbers of 8 to 64 bits, with NaNs, infinities and zeros of both signs in some, each also read
/// backwards. Prints the number of results that differ, the sign of a zero counted.
const PROGRAM: &str = "\
from math import copysign, inf, nan
from random import Philox


def differ(a: Array[f64, 2], b: Array[f64, 2]) -> int:
    count = 0
    for i in range(a.shape[0]):
        for j in range(a.shape[1]):
            x = a[i, j]
            y = b[i, j]
            if not ((x == y and copysign(1.0, x) == copysign(1.0, y)) or (x != x and y != y)):
                count += 1
    return count


def scan(a: Array[f64, 3], largest: bool) -> Array[f64, 2]:
    best = a[0, :, :].copy()
    for i in range(a.shape[0]):
        for j in range(a.shape[1]):
            for k in range(a.shape[2]):
                x = a[i, j, k]
                if (x > best[j, k] if largest else x < best[j, k]) or x != x:
                    best[j, k] = x
    return best


def extremes(a: Array[f64, 3]) -> int:
    turned = a.transpose((1, 0, 2)).copy()
    wrong = differ(a.max(axis=0), scan(a, True)) + differ(a.min(axis=0), scan(a, False))
    wrong += differ(a.max(axis=1), scan(turned, True))
    return wrong + differ(a.min(axis=1), scan(turned, False))


def narrow(a: Array[f64, 3]) -> int:
    whole = a.astype(i32)
    small = a.astype(u8)
    wide = a.astype(int)
    single = a.astype(f32)
    b = whole.astype(f64)
    turned = b.transpose((1, 0, 2)).copy()
    wrong = differ(whole.max(axis=0).astype(f64), scan(b, True))
    wrong += differ(whole.min(axis=1).astype(f64), scan(turned, False))
    wrong += differ(small.max(axis=0).astype(f64), scan(b, True))
    wrong += differ(small.min(axis=1).astype(f64), scan(turned, False))
    wrong += differ(small.max(axis=2).astype(f64), scan(b.transpose((2, 0, 1)), True))
    wrong += differ(wide.max(axis=0).astype(f64), scan(b, True))
    wrong += differ(wide.min(axis=1).astype(f64), scan(turned, False))
    wrong += differ(single.max(axis=0).astype(f64), scan(single.astype(f64), True))
    return wrong


def spreads(a: Array[f64, 3]) -> int:
    first = a - a.mean(axis=0, keepdims=True)
    middle = a - a.mean(axis=1, keepdims=True)
    both = a - a.mean(axis=(0, 1), keepdims=True)
    squares = first * first
    beside = middle * middle
    planes = both * both
    n = f64(a.shape[0])
    m = f64(a.shape[1])
    wrong = differ(a.var(axis=0), squares.sum(axis=0) / n)
    wrong += differ(a.std(axis=1), (beside.sum(axis=1) / m) ** 0.5)
    lines = a.var(axis=(0, 1)).reshape((1, a.shape[2])).copy()
    return wrong + differ(lines, (planes.sum(axis=(0, 1)) / (n * m)).reshape((1, a.shape[2])))


def main():
    rng = Philox(8)
    special = [0.0, -0.0, nan, inf, -inf]
    counts = [0, 0, 0]
    shapes = [(1, 1, 1), (2, 3, 4), (9, 1, 5), (12, 7, 1), (300, 1, 1), (5, 40, 33), (30, 9, 70)]
    for shape in shapes:
        a = Array.zeros(shape)
        for i in range(shape[0]):
            for j in range(shape[1]):
                for k in range(shape[2]):
                    a[i, j, k] = rng.uniform() * 250.0
        counts[0] += narrow(a)
        counts[1] += spreads(a) + spreads(a[::-1, :, ::-1])
        counts[2] += extremes(a) + extremes(a[::-1, :, ::-1])
        for i in range(shape[0]):
            for j in range(shape[1]):
                for k in range(shape[2]):
                    a[i, j, k] = f64(int(a[i, j, k])) - 125.0
                    if rng.uniform() < 0.05:
                        a[i, j, k] = special[int(rng.uniform() * 5.0)]
        counts[2] += extremes(a) + extremes(a[::-1, :, ::-1])
    print(counts[0], counts[1], counts[2])
";

/// Every result is the one written out by hand, down to the sign of a zero.
#[test]
fn stacks_combine_as_plain_loops_do() -> io::Result<()> {
    let (code, stdout, report) = run("axes-stacks", PROGRAM)?;
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, "0 0 0\n");
    Ok(())
}
