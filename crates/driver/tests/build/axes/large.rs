//! Reductions along one axis of arrays large enough for the runtime to make them on every core
//! (roadmap 3.10.32), against the same arrays cut into pieces that the loops of a small array
//! reduce.

use super::run;
use std::io;

/// Arrays of 120,000 numbers, below the size the cores share, and of 960,000, whole, transposed and
/// reversed, along each axis. A piece holds the lines of one place of a kept axis, fewer than 16384
/// elements. Prints the number of results that differ, the sign of a zero counted.
const PROGRAM: &str = "\
from math import copysign, nan


def filled(planes: int, rows: int, columns: int, spoiled: bool) -> Array[f64, 3]:
    a = Array.zeros((planes, rows, columns))
    x = 0.1
    for i in range(planes):
        for j in range(rows):
            for k in range(columns):
                x = 3.9 * x * (1.0 - x)
                a[i, j, k] = x - 0.4
    if spoiled:
        a[3, 5, 7] = nan
        a[0, 0, 0] = nan
        for i in range(planes):
            a[i, 11, 2] = 0.0 if i == 1 else -0.0
        for j in range(rows):
            a[2, j, 3] = -0.0 if j == 0 else 0.0
    return a


def differ(a: Array[f64, 2], b: Array[f64, 2]) -> int:
    count = 0
    for i in range(a.shape[0]):
        for j in range(a.shape[1]):
            x = a[i, j]
            y = b[i, j]
            if not ((x == y and copysign(1.0, x) == copysign(1.0, y)) or (x != x and y != y)):
                count += 1
    return count


def along_first(a: Array[f64, 3]) -> int:
    assert a.shape[0] * a.shape[2] < 16384
    total = a.sum(axis=0)
    mean = a.mean(axis=0)
    least = a.min(axis=0)
    most = a.max(axis=0)
    spread = a.var(axis=0, ddof=1)
    error = a.std(axis=0)
    wrong = 0
    for j in range(a.shape[1]):
        wrong += differ(total[j : j + 1, :], a[:, j : j + 1, :].sum(axis=0))
        wrong += differ(mean[j : j + 1, :], a[:, j : j + 1, :].mean(axis=0))
        wrong += differ(least[j : j + 1, :], a[:, j : j + 1, :].min(axis=0))
        wrong += differ(most[j : j + 1, :], a[:, j : j + 1, :].max(axis=0))
        wrong += differ(spread[j : j + 1, :], a[:, j : j + 1, :].var(axis=0, ddof=1))
        wrong += differ(error[j : j + 1, :], a[:, j : j + 1, :].std(axis=0))
    return wrong


def along_middle(a: Array[f64, 3]) -> int:
    assert a.shape[1] * a.shape[2] < 16384
    total = a.sum(axis=1)
    mean = a.mean(axis=1)
    least = a.min(axis=1)
    most = a.max(axis=1)
    spread = a.var(axis=1)
    error = a.std(axis=1, ddof=1)
    wrong = 0
    for i in range(a.shape[0]):
        wrong += differ(total[i : i + 1, :], a[i : i + 1, :, :].sum(axis=1))
        wrong += differ(mean[i : i + 1, :], a[i : i + 1, :, :].mean(axis=1))
        wrong += differ(least[i : i + 1, :], a[i : i + 1, :, :].min(axis=1))
        wrong += differ(most[i : i + 1, :], a[i : i + 1, :, :].max(axis=1))
        wrong += differ(spread[i : i + 1, :], a[i : i + 1, :, :].var(axis=1))
        wrong += differ(error[i : i + 1, :], a[i : i + 1, :, :].std(axis=1, ddof=1))
    return wrong


def along_last(a: Array[f64, 3]) -> int:
    assert a.shape[1] * a.shape[2] < 16384
    total = a.sum(axis=-1)
    mean = a.mean(axis=-1)
    least = a.min(axis=-1)
    most = a.max(axis=-1)
    spread = a.var(axis=-1)
    error = a.std(axis=-1)
    wrong = 0
    for i in range(a.shape[0]):
        wrong += differ(total[i : i + 1, :], a[i : i + 1, :, :].sum(axis=-1))
        wrong += differ(mean[i : i + 1, :], a[i : i + 1, :, :].mean(axis=-1))
        wrong += differ(least[i : i + 1, :], a[i : i + 1, :, :].min(axis=-1))
        wrong += differ(most[i : i + 1, :], a[i : i + 1, :, :].max(axis=-1))
        wrong += differ(spread[i : i + 1, :], a[i : i + 1, :, :].var(axis=-1))
        wrong += differ(error[i : i + 1, :], a[i : i + 1, :, :].std(axis=-1))
    return wrong


def along_each(a: Array[f64, 3]) -> int:
    return along_first(a) + along_middle(a) + along_last(a)


def narrow(whole: Array[f64, 3]) -> int:
    a = whole.astype(f32)
    mean = a.mean(axis=0).astype(f64)
    error = a.std(axis=1).astype(f64)
    most = a.max(axis=2).astype(f64)
    wrong = 0
    for j in range(a.shape[1]):
        wrong += differ(mean[j : j + 1, :], a[:, j : j + 1, :].mean(axis=0).astype(f64))
    for i in range(a.shape[0]):
        wrong += differ(error[i : i + 1, :], a[i : i + 1, :, :].std(axis=1).astype(f64))
        wrong += differ(most[i : i + 1, :], a[i : i + 1, :, :].max(axis=2).astype(f64))
    return wrong


def in_a_loop(a: Array[f64, 3]) -> int:
    means = Array.zeros((4, a.shape[1], a.shape[2]))
    for turn in prange(4):
        means[turn, :, :] = a.mean(axis=0)
    mean = a.mean(axis=0)
    wrong = 0
    for turn in range(4):
        wrong += differ(means[turn, :, :], mean)
    return wrong


def main():
    for shape in [(40, 150, 20), (120, 100, 80)]:
        for spoiled in [False, True]:
            a = filled(shape[0], shape[1], shape[2], spoiled)
            wrong = along_each(a) + along_each(a[::-1, :, ::-1])
            # The last axis is left out: a piece would make it the innermost, and add in the tree.
            wrong += along_first(a.transpose((2, 0, 1))) + along_middle(a.transpose((2, 0, 1)))
            print(wrong, narrow(a), in_a_loop(a))
    a = filled(40, 150, 20, False)
    print(a.mean(axis=0)[7, 7], a.std(axis=0, ddof=1)[7, 7], a.sum(axis=2)[3, 100])
    print(a.max(axis=1)[39, 19], a.min(axis=2)[39, 149], a.transpose((2, 0, 1)).sum(axis=0)[3, 100])
";

/// Every reduction has the bits of the loops, and the last lines are what `NumPy` 2.5.5 prints for
/// the same array.
#[test]
fn large_arrays_have_the_digits_of_small_ones() -> io::Result<()> {
    let (code, stdout, report) = run("axes-large", PROGRAM)?;
    assert_eq!((code, report.as_str()), (Some(0), ""));
    let expected = "\
0 0 0
0 0 0
0 0 0
0 0 0
0.1387326836207448 0.3029561513695887 3.2914173702452056
0.5749607776659508 -0.30401632594177164 3.2914173702452056
";
    assert_eq!(stdout, expected);
    Ok(())
}
