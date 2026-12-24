//! `min` and `max` along the last axes, whose rows are scanned a stretch of 64 elements at a time
//! (roadmap 3.10.18), against a scan written out by hand.

use super::run;
use std::io;

/// Rows of every length from 1 to 200, so with and without whole stretches and with every number
/// left over, of `f64`, `f32` and `int`; NaNs, infinities and zeros of both signs among them, where
/// the order of the scan shows; two last axes together, a transposed array and one read backwards
/// with a step. Prints the number of results that differ from the scan, the sign of a zero counted.
const PROGRAM: &str = "\
from math import copysign, inf, nan
from random import Philox


def line_best(line: Array[f64, 1], largest: bool) -> f64:
    best = line[0]
    for x in line:
        if (x > best if largest else x < best) or x != x:
            best = x
    return best


def same(a: f64, b: f64) -> bool:
    return (a == b and copysign(1.0, a) == copysign(1.0, b)) or (a != a and b != b)


def wrong(a: Array[f64, 2], low: Array[f64, 1], high: Array[f64, 1]) -> int:
    count = 0
    for i in range(a.shape[0]):
        if not same(low[i], line_best(a[i, :].copy(), False)):
            count += 1
        if not same(high[i], line_best(a[i, :].copy(), True)):
            count += 1
    return count


def main():
    rng = Philox(8)
    special = [0.0, -0.0, nan, inf, -inf]
    plain = 0
    single = 0
    whole = 0
    turned = 0
    for length in range(1, 201):
        a = Array.zeros((6, length))
        for i in range(6):
            for j in range(length):
                a[i, j] = f64(int(rng.uniform() * 40.0)) - (0.0 if i < 2 else 39.0 * f64(i - 2))
                if i > 3 and rng.uniform() < 0.02:
                    a[i, j] = special[int(rng.uniform() * 5.0)]
                if i == 1 and rng.uniform() < 0.3:
                    a[i, j] = -0.0
        plain += wrong(a, a.min(axis=1), a.max(axis=1))
        b = Array.zeros((length, 6))
        b[:, :] = a.T
        turned += wrong(a, b.T.min(axis=1), b.T.max(axis=1))
        back = a[::-1, ::-3].copy()
        turned += wrong(back, a[::-1, ::-3].min(axis=1), a[::-1, ::-3].max(axis=1))
        c = a.astype(f32)
        single += wrong(a, c.min(axis=1).astype(f64), c.max(axis=1).astype(f64))
        n = Array.zeros((4, length), int)
        for i in range(4):
            for j in range(length):
                n[i, j] = int(a[i, j])
        d = n.astype(f64)
        whole += wrong(d, n.min(axis=1).astype(f64), n.max(axis=1).astype(f64))
    print(plain, turned, single, whole)
    deep = Array.zeros((3, 5, 70))
    for i in range(3):
        for j in range(5):
            for k in range(70):
                deep[i, j, k] = rng.uniform()
    flat = deep.reshape((3, 350)).copy()
    print(wrong(flat, deep.min(axis=(1, 2)), deep.max(axis=(1, 2))))
";

/// Every result is the one the plain scan gives, down to the sign of a zero.
#[test]
fn extremes_along_the_last_axes_are_those_of_a_plain_scan() -> io::Result<()> {
    let (code, stdout, report) = run("axis-extremes", PROGRAM)?;
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, "0 0 0 0\n0\n");
    Ok(())
}
