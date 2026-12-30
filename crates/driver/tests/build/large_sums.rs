//! Sums and dot products of arrays large enough for the cores to share the tree (roadmap
//! 3.10.30), and of views, whose elements are copied a run at a time.

use super::examples::prints;
use std::io;

/// Arrays of 1,600,003 numbers, more than the 524,288 from which the cores share a sum: whole,
/// stepped and reversed, as `f32`, and as a matrix with a column, its transpose and every other
/// row.
const PROGRAM: &str = "\
def main():
    n = 1600003
    a = Array.zeros(n)
    b = Array.zeros(n)
    for k in range(n):
        a[k] = 1.0 / (f64(k % 1009) + 1.0)
        b[k] = f64(k * 7919 % 1013) / 3.0 - 100.0
    print(a.sum(), b.sum(), a.mean())
    print(a.dot(b), a[1::2].dot(b[1::2]), a[::-1].dot(b))
    print(b[::3].sum(), b[::-1].sum())
    f = b.astype(f32)
    print(f64(f.sum()), f64(f.dot(f)))
    m = b[:1600000].copy().reshape((1000, 1600))
    print(m[:, 7].sum(), m.T.sum(), m[::2, 1::3].sum())
";

/// The program prints what `NumPy` 2.5.5 gives for the same arrays, a transpose and a thinned
/// matrix copied first, with every digit.
#[test]
fn large_sums_have_numpys_bits() -> io::Result<()> {
    prints(
        "large-sums",
        PROGRAM,
        "\
11885.847274355056 109867001.33333334 0.0074286406177707515
815708.5004616696 407324.0716752997 816256.2948337758
36622520.66666667 109867001.33333334
109867000.0 22746728448.0
68594.66666666667 109866860.33333334 18298828.0
",
    )
}
