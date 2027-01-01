//! `a.min()` and `a.max()` of arrays of 262,144 floats or more, whose pieces every core searches
//! (roadmap 3.10.41), beside a loop written out.

use super::examples::prints;
use std::io;

/// Lines and images just below, at and above the size, and ones whose rows are longer than a
/// piece, with the extremes in every place where a piece begins or ends; views; zeros of both
/// signs, of which the first wins; a NaN in the first, a middle and the last place; and a large
/// image searched inside a `prange` loop.
const PROGRAM: &str = r#"from math import copysign, nan


def made(count: int) -> Array[f64, 1]:
    """Numbers in no order, none of them 0."""
    line: Array[f64, 1] = Array.zeros(count)
    for k in range(count):
        line[k] = f64((k * 7919) % 10007) + 1.0
    return line


def agrees[T: Float](line: Array[T, 1], rows: int) -> bool:
    """Whether a line and its rows give the extremes of a loop, and again with one element far
    below and above the others in each of some places."""
    count = len(line)
    low = line[0]
    high = line[0]
    for value in line:
        low = min(low, value)
        high = max(high, value)
    image = line.copy().reshape(rows, count // rows)
    if (line.min(), line.max()) != (low, high) or (image.min(), image.max()) != (low, high):
        return False
    width = count // rows
    for place in [0, 1, 131071, 131072, 131073, count // 2, count - 2, count - 1]:
        for far in [T(-5.0), T(20000.0)]:
            changed = line.copy()
            changed[place] = far
            image[place // width, place % width] = far
            found = (changed.min(), changed.max())
            if found != (min(low, far), max(high, far)) or found != (image.min(), image.max()):
                return False
            image[place // width, place % width] = line[place]
    return True


def main() -> None:
    """Prints `True` for every check, and the signs of zeros."""
    for count in [262143, 262144, 262145, 400000]:
        print(agrees(made(count), 1), agrees(made(count).astype(f32), 1))
    print(agrees(made(262144), 512), agrees(made(262144).astype(f32), 262144))
    print(agrees(made(600000), 2), agrees(made(600000).astype(f32), 3))

    image = made(1200 * 1000).reshape(1200, 1000)
    image[1198, 998] = -3.0
    image[2, 996] = 30000.0
    print(image.T.min(), image.T.max(), image[::2, ::2].min(), image[::2, ::2].max())
    print(image[:, 998].max() == image[:, 998].copy().max())

    zeros: Array[f64, 1] = Array.zeros(300000)
    zeros[0] = -0.0
    print(copysign(1.0, zeros.min()), copysign(1.0, zeros.max()))
    zeros[0] = 0.0
    zeros[150000] = -0.0
    print(copysign(1.0, zeros.min()), copysign(1.0, zeros.max()))
    for place in [0, 140000, 299999]:
        holed = zeros.copy()
        holed[place] = nan
        print(holed.min(), holed.max(), holed.reshape(600, 500).max())

    tops: Array[f64, 1] = Array.zeros(3)
    for k in prange(3):
        tops[k] = (image * f64(k + 1))[:, :].max()
    print(tops)
"#;

/// Every extreme is the loop's, to the sign of a zero.
#[test]
fn extremes_of_large_arrays_are_those_of_a_loop() -> io::Result<()> {
    prints(
        "extremes-shared",
        PROGRAM,
        "True True\nTrue True\nTrue True\nTrue True\nTrue True\nTrue True\n\
         -3.0 30000.0 -3.0 30000.0\nTrue\n-1.0 -1.0\n1.0 1.0\n\
         nan nan nan\nnan nan nan\nnan nan nan\n[30000. 60000. 90000.]\n",
    )
}
