//! `a.max()` and `a.min()` of long arrays, which are scanned a stretch at a time
//! (roadmap 1.14.28), built and run against a plain scan written in the program.

use super::examples::prints;

/// The bits of a plain scan from the front, for lengths on both sides of a stretch, values in no
/// order, rising and falling, ties, zeros of both signs in either order, infinities, a NaN at
/// the start, the middle and the end, views that skip or reverse, matrices by rows and
/// transposed, `f32`s, whole numbers and lists.
#[test]
fn long_extremes_have_the_bits_of_a_plain_scan() {
    let program = "\
from math import copysign, inf, nan


def plain(a: Array[f64, 1], largest: bool) -> f64:
    best = a[0]
    for value in a:
        if ((value > best) if largest else (value < best)) or value != value:
            best = value
    return best


def same(a: f64, b: f64) -> bool:
    return (a != a and b != b) or (a == b and copysign(1.0, a) == copysign(1.0, b))


def grids(a: Array[f64, 2]) -> int:
    top = a[0, 0]
    low = a[0, 0]
    for i in range(a.shape[0]):
        for value in a[i, :]:
            if value > top or value != value:
                top = value
            if value < low or value != value:
                low = value
    return int(not same(a.max(), top)) + int(not same(a.min(), low))


def wrong(a: Array[f64, 1]) -> int:
    values = [value for value in a]
    top = plain(a, True)
    low = plain(a, False)
    count = int(not same(a.max(), top)) + int(not same(a.min(), low))
    count += int(not same(max(values), top)) + int(not same(min(values), low))
    single = a.astype(f32)
    count += int(not same(f64(single.max()), top)) + int(not same(f64(single.min()), low))
    if top - top == 0.0 and low - low == 0.0:
        whole = a.astype(int)
        count += int(whole.max() != int(top)) + int(whole.min() != int(low))
        large = (whole - whole.min()).astype(u64)
        count += int(large.max() != u64(int(top) - int(low))) + int(large.min() != u64(0))
    if len(a) % 2 == 0:
        grid = a.copy().reshape((2, len(a) // 2)).copy()
        count += grids(grid) + grids(grid.T)
    if count > 0:
        print(len(a), top, low, a.max(), a.min())
    return count


def main() -> None:
    count = 0
    seed = 1
    for size in [1, 2, 7, 8, 9, 13, 63, 64, 65, 126, 128, 130, 1000]:
        a: Array[f64, 1] = Array.zeros(size)
        for i in range(size):
            seed = (seed * 16807) % 2147483647
            a[i] = f64(seed % 5000 - 2500)
        rising = a.copy()
        for i in range(size):
            rising[i] = f64(i - size + 1)
        for each in [a.copy(), rising.copy(), -rising]:
            count += wrong(each) + wrong(each[::3].copy()) + wrong(each[::-1].copy())
            count += int(not same(each[::-1].max(), each.max()))
            count += int(not same(each[::3].min(), each[::3].copy().min()))
        for first in [0.0, -0.0]:
            for sign in [1.0, -1.0]:
                zeros = Array.fill(size, first)
                zeros[size // 2:] = -first
                count += wrong(zeros)
                zeros[:size // 3] = sign
                count += wrong(zeros)
        for place in [0, size // 2, size - 1]:
            for value in [inf, -inf, nan, 9999.0, -9999.0]:
                spot = a.copy()
                spot[place] = value
                count += wrong(spot)
    print(count)
";
    prints("long-extremes", program, "0\n").unwrap();
}
