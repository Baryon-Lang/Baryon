//! `NumPy`'s `z.real`, `z.imag`, `z.conjugate()`, `z.sum()` and `z.mean()` of arrays of complex
//! numbers (roadmap 3.10.14), built and run.

use super::examples::prints;

/// The parts and the conjugate alone, inside larger expressions, of slices, transposes, a
/// struct's field, a `complex64` and a `Fixed` array, in a loop and in reductions. `x` is a new
/// array, so changing it leaves `z` as it was, and the sign of a zero and a NaN are kept.
#[test]
fn complex_arrays_give_their_parts() {
    let program = "\
from fft import fft, ifft
from math import inf, nan, pi, sin


class Wave(Struct):
    z: Array[complex128, 1]


def parts(z: Array[complex128, 2]) -> Array[f64, 2]:
    return z.real ** 2 + z.imag ** 2


def main():
    z = Array([3.0 + 4.0j, -2.0j, complex(1.0, -0.0), complex(inf, nan)])
    x = z.real
    y: Array[f64, 1] = z.imag
    x[0] = 7.0
    print(x, y, z[0])
    print(2.0 * z.real + 1.0, z[:2].imag.sum(), (z * 1j)[:2].real, z.real[1], len(z.imag))
    print(z.conjugate(), z.conj()[0])
    print((z[:3] * z[:3].conjugate()).real)
    print(z[:3].sum(), z[:3].mean(), (2.0 * z[:3]).sum())
    n = z[:3].astype(complex64)
    nr: Array[f32, 1] = n.real
    print(nr, n.imag, n.conjugate(), n.sum(), n.mean(), abs(n.sum()))
    m = Array([[1.0 + 2.0j, 3.0], [4.0j, 5.0 - 1.0j]])
    print(parts(m), m.T.imag, m.sum(), m.mean(), m[:, 0].sum(), m.real.sum(axis=0), m.T.sum())
    print(m.conjugate().T @ m)
    f = Fixed[complex128, (2,)].fill(1.0 - 2.0j)
    print(f.real, f.imag, f.conjugate())
    t = Array.arange(8) / 8.0
    w = Wave(fft(sin(2.0 * pi * t).astype(complex128)))
    print(ifft(w.z).real.round(6), w.z.real.max() < 1e-9, w.z.imag.argmin())
    print(abs(w.z.sum()) < 1e-12)
    both = w.z.real + w.z.imag
    print(both.shape, w.z.shape)
    e = Array.zeros(0, dtype=complex128)
    print(e.sum(), e.real)
    for v in z[:2].real:
        print(v)
    print(sum(z[:2].real), max(z[:2].imag))
";
    let expected = r"
[ 7. -0.  1. inf] [ 4. -2. -0. nan] (3+4j)
[ 7.  1.  3. inf] 2.0 [-4.  2.] -0.0 4
[ 3. -4.j -0. +2.j  1. +0.j inf+nanj] (3-4j)
[25.  4.  1.]
(4+2j) (1.3333333333333333+0.6666666666666666j) (8+4j)
[ 3. -0.  1.] [ 4. -2. -0.] [ 3.-4.j -0.+2.j  1.+0.j] (4+2j) (1.3333334+0.6666667j) 4.472136
[[ 5.  9.]
 [16. 26.]] [[ 2.  4.]
 [ 0. -1.]] (9+5j) (2.25+1.25j) (1+6j) [1. 8.] (9+5j)
[[21. +0.j -1.-26.j]
 [-1.+26.j 35. +0.j]]
[1. 1.] [-2. -2.] [1.+2.j 1.+2.j]
[ 0.        0.707107  1.        0.707107  0.       -0.707107 -1.
 -0.707107] True 1
True
(8,) (8,)
0j []
3.0
-0.0
3.0 4.0
";
    prints("complex-array-parts", program, &expected[1..]).unwrap();
}

/// `prod` of complex numbers multiplies from 1 in row-major order, as `NumPy` does, whole and
/// along an axis, of an `Array` and of a `Fixed` array, and `copy` copies one.
#[test]
fn complex_products_and_fixed_copies_are_numpys() {
    let program = "\
from math import inf

Pair = Fixed[complex128, (2,)]
Vec3 = Fixed[f64, (3,)]
Grid = Fixed[complex64, (2, 2)]


def main():
    m = Array([[1.0 + 2.0j, 3.0], [4.0j, 5.0 - 1.0j]])
    print(m.prod(), m.prod(axis=0), m.prod(axis=-1), m[:, 0].prod(), m.astype(complex64).prod())
    print(m.prod(axis=(0, 1)), m.prod(axis=0, keepdims=True), Array.zeros(0, dtype=complex128).prod())
    print(Array([complex(inf, 0.0)]).prod(), Pair(1.0j, 2.0 + 1.0j).prod())
    g = Grid((complex64(1.0j), complex64(2.0)), (complex64(3.0), complex64(1.0 + 1.0j)))
    print(g.prod(), g.prod(axis=1))
    v = Vec3(1.0, 2.0, 3.0)
    w = v.copy()
    w[0] = 9.0
    print(v, w, (v + w).copy().sum(), g.copy()[1, 1])
";
    let expected = "\
(-108+84j) [-8.+4.j 15.-3.j] [3. +6.j 4.+20.j] (-8+4j) (-108+84j)
(-108+84j) [[-8.+4.j 15.-3.j]] (1+0j)
(inf+nanj) (-1+2j)
(-6+6j) [0.+2.j 3.+3.j]
[1. 2. 3.] [9. 2. 3.] 20.0 (1+1j)
";
    prints("complex_products_and_fixed_copies", program, expected).unwrap();
}

/// Sums and means have the bits of `NumPy` 2.5.5's: at every length that takes another path through
/// its pairwise tree, whose blocks hold 64 complex numbers, in `complex128` and `complex64`; and of
/// a matrix, a row, a column and a stepped view, the last as `NumPy` sums a copy of it.
#[test]
fn complex_sums_have_the_bits_of_numpy() {
    let program = "\
def main():
    for n in [1, 3, 4, 5, 63, 64, 65, 67, 127, 128, 129, 200, 1000, 12345]:
        a = Array.arange(n) + 1.0
        z = 1.0 / a + 1j * (1e3 / (a * a + 0.7))
        print(n, z.sum(), z.mean())
        c = z.astype(complex64)
        print(n, c.sum(), c.mean())
    b = Array.arange(931) + 1.0
    v = 1.0 / b + 1j * (3.0 / (b + 0.3))
    w = v.reshape((7, 133)).copy()
    print(w.sum(), w.mean())
    print(w[2, :].sum(), w[:, 3].sum())
    print(w[:, ::2].sum())
";
    let expected = r"
1 (1+588.2352941176471j) (1+588.2352941176471j)
1 (1+588.2353j) (1+588.2353j)
3 (1.8333333333333333+904.0940350696102j) (0.611111111111111+301.36467835653673j)
3 (1.8333334+904.094j) (0.6111111+301.36465j)
4 (2.083333333333333+963.9742745905683j) (0.5208333333333333+240.99356864764206j)
4 (2.0833335+963.97424j) (0.5208334+240.99356j)
5 (2.283333333333333+1002.8847804271442j) (0.45666666666666667+200.57695608542883j)
5 (2.2833335+1002.88477j) (0.4566667+200.57695j)
63 (4.728265903705769+1167.099441819598j) (0.07505183974136141+18.525387965390443j)
63 (4.7282662+1167.0996j) (0.075051844+18.52539j)
64 (4.743890903705769+1167.343540728476j) (0.07412329537040264+18.239742823882438j)
64 (4.7438912+1167.3438j) (0.0741233+18.239746j)
65 (4.759275519090385+1167.5801879111912j) (0.07321962337062131+17.962772121710636j)
65 (4.759276+1167.5803j) (0.07321963+17.962774j)
67 (4.789352407376228+1168.0324514684398j) (0.071482871751884+17.43332017117074j)
67 (4.789353+1168.0325j) (0.07148288+17.433321j)
127 (5.425334592589173+1175.0032523236023j) (0.042719170020387186+9.25199411278427j)
127 (5.425335+1175.0034j) (0.042719174+9.251995j)
128 (5.433147092589173+1175.0642848722607j) (0.04244646166085291+9.180189725564537j)
128 (5.4331474+1175.0645j) (0.042446464+9.180191j)
129 (5.440899030573669+1175.124374887103j) (0.042177511864912164+9.109491278194596j)
129 (5.4408994+1175.1246j) (0.042177513+9.109493j)
200 (5.878030948121444+1177.8587449189934j) (0.029390154740607223+5.889293724594967j)
200 (5.8780313+1177.8588j) (0.029390156+5.8892937j)
1000 (7.485470860550346+1181.8467368701963j) (0.007485470860550346+1.1818467368701964j)
1000 (7.485471+1181.8468j) (0.0074854707+1.1818469j)
12345 (9.998262568361627+1182.765235629531j) (0.0008099038127469929+0.09580925359493973j)
12345 (9.998262+1182.7654j) (0.0008099038+0.095809266j)
(7.4140119029632645+21.018927408716003j) (0.007963492914031433+0.022576721169404942j)
(0.4048391959999114+1.2133943500537856j) (0.26809168610058043+0.751877221226563j)
(4.063037374844189+11.299816386437376j)
";
    prints("complex-array-sums", program, &expected[1..]).unwrap();
}

/// The program of [`complex_sums_along_an_axis_have_the_bits_of_numpy`].
const ALONG_AN_AXIS: &str = "\
def make(rows: int, columns: int) -> Array[complex128, 2]:
    a = (Array.arange(rows * columns) + 1.0).reshape((rows, columns))
    return 1.0 / a + 1j * (1e3 / (a * a + 0.7))


def cube(planes: int, rows: int, columns: int) -> Array[complex128, 3]:
    a = (Array.arange(planes * rows * columns) + 1.0).reshape((planes, rows, columns))
    return 1.0 / a + 1j * (1e3 / (a * a + 0.7))


def doubles():
    z = make(3, 133).copy()
    w = make(200, 2).copy()
    q = cube(3, 5, 2).copy()
    d = cube(4, 9, 33).copy()
    for v in z.sum(axis=1):
        print(v)
    for v in w.sum(axis=0):
        print(v)
    for v in w.mean(axis=0):
        print(v)
    print(w.mean(axis=1)[199])
    for v in w.T.copy().sum(axis=-1):
        print(v)
    print(q.sum(axis=0)[4, 1])
    print(q.sum(axis=1)[2, 0])
    print(q.mean(axis=2)[1, 3])
    print(d.sum(axis=2)[3, 8])
    print(d.sum())
    print(d.mean())


def singles():
    zs = make(3, 133).astype(complex64)
    ws = make(200, 2).astype(complex64)
    qs = cube(3, 5, 2).astype(complex64)
    ds = cube(4, 9, 33).astype(complex64)
    for v in zs.sum(axis=1):
        print(v)
    for v in ws.sum(axis=0):
        print(v)
    for v in ws.mean(axis=0):
        print(v)
    print(ws.mean(axis=1)[199])
    for v in ws.T.copy().sum(axis=-1):
        print(v)
    print(qs.sum(axis=0)[4, 1])
    print(qs.sum(axis=1)[2, 0])
    print(qs.mean(axis=2)[1, 3])
    print(ds.sum(axis=2)[3, 8])
    print(ds.sum())
    print(ds.mean())




def main():
    doubles()
    singles()
    print(sum(make(1, 70)[0, :]))
";

/// Sums and means along each axis of arrays of rank 2 and 3, of an array of rank 3 as a whole, and
/// the built-in `sum` of a line have the bits of `NumPy` 2.5.5's, in `complex128` and `complex64`:
/// lines longer than a block of its pairwise tree, a transpose, and blocks that cross the end of a
/// line.
#[test]
fn complex_sums_along_an_axis_have_the_bits_of_numpy() {
    let expected = r"
(5.471319480620474+1175.355733188033j)
(0.691271014556121+3.738175130474164j)
(0.4048391959999114+1.2492045407272225j)
(3.6309142171157838+811.070865224331j)
(2.939015474060723+369.27849760756015j)
(0.01815457108557892+4.055354326121655j)
(0.014695077370303615+1.8463924880378009j)
(0.0025031328320802007+0.006265656308467688j)
(3.630914217115785+811.0708652243304j)
(2.939015474060722+369.2784976075601j)
(0.18333333333333335+13.536366821929567j)
(0.20261710414633954+8.30854909727969j)
(0.05718954248366013+3.2658063378967803j)
(0.028158855376892448+0.024029487234751082j)
(7.657662981199629+1182.004840273954j)
(0.006445844260269048+0.99495356925417j)
(5.4713197+1175.356j)
(0.691271+3.738175j)
(0.4048392+1.2492045j)
(3.6309152+811.071j)
(2.939016+369.2784j)
(0.018154576+4.055355j)
(0.014695081+1.846392j)
(0.002503133+0.006265656j)
(3.6309142+811.07086j)
(2.9390156+369.27853j)
(0.18333334+13.536366j)
(0.20261712+8.308549j)
(0.057189543+3.2658064j)
(0.028158855+0.024029488j)
(7.657663+1182.0048j)
(0.006445844+0.9949535j)
(4.832836757638072+1168.6627432230882j)
";
    prints("complex-axis-sums", ALONG_AN_AXIS, &expected[1..]).unwrap();
}

/// An array without elements sums to zero along any axis, and to no number where none is left.
#[test]
fn complex_sums_of_nothing_are_zero() {
    let program = "\
def main():
    z = Array.zeros((0, 3), dtype=complex128)
    c = Array.zeros((2, 0, 3), dtype=complex64)
    print(z.sum(axis=0), z.sum(axis=1), z.sum())
    print(c.sum(axis=2).shape, c.sum(axis=1)[1, 2], c.sum(), sum(z[:, 0]))
";
    prints(
        "complex-empty-sums",
        program,
        "[0.+0.j 0.+0.j 0.+0.j] [] 0j\n(2, 0) 0j 0j 0j\n",
    )
    .unwrap();
}
