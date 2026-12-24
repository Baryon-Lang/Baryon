//! Array methods and the matrix product built and run (roadmap 1.14.2): `a.min()`, `a.max()`,
//! `a.dot(b)`, `a.round()` and `a.fill(value)` on `Array` and `Fixed` arrays, `@` on matrices
//! and vectors, and the panics for an empty array and for lengths that do not match; and
//! `a.unique()` and `a.nunique()` of rank-1 arrays (roadmap 3.13.9).

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Builds the program `text` as the `main.byn` of the package `name`, runs it, and returns
/// what it printed to standard output, its exit status, and its panic report, if any.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
fn run(name: &str, text: &str) -> io::Result<(String, Option<i32>, String)> {
    let directory = package(name, &[("main.byn", text)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output()?;
    Ok((
        String::from_utf8_lossy(&ran.stdout).into_owned(),
        ran.status.code(),
        panic_report(&ran),
    ))
}

/// `min` and `max` of float, integer and `Fixed` arrays; a NaN anywhere makes the result NaN,
/// as `numpy.min` gives. `round` rounds ties to even and leaves the original alone, and `fill`
/// writes every element of an `Array` and of a `Fixed` vector.
#[test]
fn min_max_round_and_fill_build_and_run() {
    let program = "\
from math import nan

Vec3 = Fixed[f64, (3,)]


def main():
    a = Array.zeros((2, 3))
    a[0, 1] = -2.5
    a[1, 2] = 7.25
    print(a.min(), a.max())
    counts = Array.fill((4,), 3)
    counts[2] = -8
    print(counts.min(), counts.max())
    r = Array.zeros((4,))
    r[0] = 2.5
    r[1] = 3.5
    r[2] = -1.5
    r[3] = 0.75
    rounded = r.round()
    print(rounded[0], rounded[1], rounded[2], rounded[3], r[0])
    print(counts.round().sum())
    a.fill(1.5)
    print(a.sum())
    v = Vec3(3.0, -1.0, 2.0)
    print(v.min(), v.max())
    v.fill(2.0)
    print(v.sum())
    a[1, 0] = nan
    print(a.min(), a.max())
";
    let (printed, status, report) = run("array-min-max", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(
        printed,
        "-2.5 7.25\n-8 3\n2.0 4.0 -2.0 1.0 2.5\n1\n9.0\n-1.0 3.0\n6.0\nnan nan\n"
    );
    assert_eq!(status, Some(0));
}

/// `a.dot(b)` of float `Array`s adds the products in `NumPy`'s pairwise order:
/// `numpy.sum(a * b)` of these arrays is `19.315074487579345`, where adding one product at a
/// time gives `19.31507448757933`. `f32` keeps `f32` arithmetic, integers are exact, and a
/// short `Fixed` vector adds in a loop with the same bits.
#[test]
fn dot_products_match_numpy() {
    let program = "\
Vec3 = Fixed[f64, (3,)]


def main():
    a = Array.zeros((1000,))
    b = Array.zeros((1000,))
    for i in range(1000):
        a[i] = 1.0 / f64(i + 1)
        b[i] = f64(i % 7) + 0.1
    c: Array[f32, 1] = Array.zeros((300,))
    d: Array[f32, 1] = Array.zeros((300,))
    for i in range(300):
        c[i] = f32(1.0) / f32(i + 1)
        d[i] = f32(i % 5) + f32(0.5)
    n = Array.fill((3,), 4)
    v = Vec3(1.0, 2.0, 3.0)
    print(a.dot(b), c.dot(d), n.dot(n), v.dot(v))
";
    let (printed, status, report) = run("array-dot", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(printed, "19.315074487579345 13.50931 48 14.0\n");
    assert_eq!(status, Some(0));
}

/// `@` of a matrix and a matrix, a matrix and a vector, and a vector and a matrix, on
/// `Array`s and on `Fixed` arrays; inside a larger expression; with integer elements; and
/// assigned back to an operand, which reads the old value throughout.
#[test]
fn matrix_products_build_and_run() {
    let program = "\
Mat2 = Fixed[f64, (2, 2)]
Vec2 = Fixed[f64, (2,)]


def main():
    m = Array.zeros((2, 3))
    k = Array.zeros((3, 2))
    for i in range(2):
        for j in range(3):
            m[i, j] = f64(i * 3 + j + 1)
            k[j, i] = f64(j - i)
    p = m @ k
    print(p.shape[0], p.shape[1], p[0, 0], p[0, 1], p[1, 0], p[1, 1])
    x = Array.ones((3,))
    y = m @ x
    print(len(y), y[0], y[1])
    z = y @ m
    print(len(z), z[0], z[1], z[2])
    r = Array.fill((2,), 100.0) - m @ x
    print(r[0], r[1])
    q = Array.fill((2, 2), 2)
    w = Array.fill((2,), 3)
    w = q @ w
    print(w[0], w[1])
    rotate = Mat2((0.0, -1.0), (1.0, 0.0))
    u = Vec2(1.0, 2.0)
    u = rotate @ u
    print(u[0], u[1], (rotate @ rotate)[0, 0], (u @ rotate)[1])
";
    let (printed, status, report) = run("array-matmul", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(
        printed,
        "2 2 8.0 2.0 17.0 2.0\n2 6.0 15.0\n3 66.0 87.0 108.0\n94.0 85.0\n12 12\n-2.0 1.0 -1.0 2.0\n"
    );
    assert_eq!(status, Some(0));
}

/// `@` adds each entry's products one at a time from the first, whatever order its loops run
/// in, so a product with a matrix on the right, which runs row by row to vectorize, has the same
/// bits as a sum written out by hand: for a matrix times a matrix, a vector times a matrix and a
/// matrix times a vector, of random sizes that leave a remainder after vectorizing.
#[test]
fn matrix_products_add_in_textbook_order() {
    let program = "\
from random import Philox


def main():
    rng = Philox(7)
    a = Array.zeros((37, 53))
    b = Array.zeros((53, 29))
    for i in range(37):
        for p in range(53):
            a[i, p] = rng.uniform() - 0.5
    for p in range(53):
        for j in range(29):
            b[p, j] = rng.uniform() * 1e8 - 3e7
    c = a @ b
    row = a[3, :] @ b
    column = a @ b[:, 5]
    same = True
    for i in range(37):
        for j in range(29):
            total = 0.0
            for p in range(53):
                total += a[i, p] * b[p, j]
            same = same and c[i, j] == total
            if i == 3:
                same = same and row[j] == total
            if j == 5:
                same = same and column[i] == total
    print(same)
";
    let (printed, status, report) = run("array-matmul-order", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(printed, "True\n");
    assert_eq!(status, Some(0));
}

/// The runtime multiplies matrices that are large enough and compiled loops the rest (roadmap
/// 3.10.15). Shapes on both sides of that line, one large enough to be shared among the cores, a
/// transposed operand, one read backwards with a step, `f32`, a NaN and an infinity, and a
/// product assigned back to an operand or made inside a `prange` loop all have the bits of a sum
/// written out by hand.
#[test]
fn products_by_the_runtime_have_the_bits_of_the_loops() {
    let program = "\
from math import inf, nan
from random import Philox


def filled[T: Float](a: InOut[Array[T, 2]], seed: int, scale: T):
    rng = Philox(seed)
    for i in range(a.shape[0]):
        for j in range(a.shape[1]):
            a[i, j] = (T(rng.uniform()) - T(0.5)) * scale


def differing[T: Float](c: Array[T, 2], a: Array[T, 2], b: Array[T, 2]) -> int:
    count = 0
    for i in range(a.shape[0]):
        for j in range(b.shape[1]):
            total = T(0.0)
            for p in range(a.shape[1]):
                total += a[i, p] * b[p, j]
            if c[i, j] != total and not (c[i, j] != c[i, j] and total != total):
                count += 1
    return count


def main():
    for shape in [(11, 13, 12), (12, 12, 12), (3, 40, 40), (4, 40, 40), (40, 3, 40), (40, 40, 5)]:
        a = Array.zeros((shape[0], shape[1]))
        b = Array.zeros((shape[1], shape[2]))
        filled(a, 1, 3.0)
        filled(b, 2, 1e8)
        print(differing(a @ b, a, b), end=\" \")
    a = Array.zeros((150, 280))
    b = Array.zeros((280, 131))
    filled(a, 3, 1.0)
    filled(b, 4, 1.0)
    a[149, 279] = inf
    b[3, 130] = nan
    a[7, 5] = -0.0
    print(differing(a @ b, a, b), end=\" \")
    print(differing(b.T @ a.T, b.T, a.T), end=\" \")
    print(differing(a[::-2, 1::3] @ b[:93, ::-1], a[::-2, 1::3], b[:93, ::-1]), end=\" \")
    c = Array.zeros((60, 60), f32)
    filled(c, 5, f32(9.0))
    d = c @ c.T
    print(differing(d, c, c.T), end=\" \")
    old = c.copy()
    c = c @ c
    print(differing(c, old, old), end=\" \")
    many = Array.zeros((8, 150, 131))
    for k in prange(8):
        many[k, :, :] = a @ b
    print(differing(many[5, :, :], a, b))
";
    let (printed, status, report) = run("array-matmul-runtime", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(printed, "0 0 0 0 0 0 0 0 0 0 0 0\n");
    assert_eq!(status, Some(0));
}

/// A matrix times a vector has the bits of the plain loops on either side of the size from which the
/// cores share its rows (roadmap 3.10.19): of `f64` and `f32`, of views, with infinities and NaN,
/// with the vector replaced by the product, and in a function called from a parallel loop.
#[test]
fn a_matrix_times_a_vector_on_every_core_has_the_bits_of_the_loops() {
    let program = "\
from math import inf, nan
from random import Philox


def filled[T: Float](a: InOut[Array[T, 2]], seed: int):
    rng = Philox(seed)
    for i in range(a.shape[0]):
        for j in range(a.shape[1]):
            a[i, j] = (T(rng.uniform()) - T(0.5)) * T(1e6)


def differing[T: Float](a: Array[T, 2], x: Array[T, 1], y: Array[T, 1]) -> int:
    count = abs(len(y) - a.shape[0])
    for i in range(len(y)):
        total = T(0.0)
        for p in range(len(x)):
            total += a[i, p] * x[p]
        if y[i] != total and not (y[i] != y[i] and total != total):
            count += 1
    return count


def check[T: Float](rows: int, columns: int, like: T) -> int:
    a = Array.zeros((rows, columns), T)
    x = Array.zeros((columns, 3), T)
    filled(a, rows)
    filled(x, columns)
    return differing(a, x[:, 1], a @ x[:, 1])


def main():
    for shape in [(199, 1000), (200, 1000), (100001, 2), (2, 100000), (1, 200000), (0, 9), (9, 0)]:
        print(check(shape[0], shape[1], 1.0), check(shape[0], shape[1], f32(1.0)), end=\" \")
    a = Array.zeros((900, 950))
    x = Array.ones((900,))
    filled(a, 3)
    a[899, 57] = inf
    a[450, 58] = nan
    old = x.copy()
    x = a[::-1, 50:] @ x
    print(differing(a[::-1, 50:], old, x), x[0], x[449], end=\" \")
    wrong = 0
    for k in prange(6):
        wrong += check(500 + k, 401, 1.0)
    print(wrong)
";
    let (printed, status, report) = run("array-matrix-vector", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(printed, "0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 inf nan 0\n");
    assert_eq!(status, Some(0));
}

/// Each array method or product that cannot give a value panics with what went wrong and
/// where: `min` of an empty array, a dot product of different lengths, and `@` of a matrix
/// whose columns do not match the vector's length; and, in a debug build, an integer `@`
/// whose product overflows (decision 0030).
#[test]
fn empty_arrays_and_mismatched_lengths_panic() {
    let cases = [
        (
            "    print(Array.zeros((0,)).min())\n",
            "panic: `Array.zeros((0,)).min()` of an empty array\n  --> main.byn:2:11\n",
        ),
        (
            "    print(Array.ones((3,)).dot(Array.ones((4,))))\n",
            "panic: array lengths differ in dimension 0: 3 and 4\n  --> main.byn:2:11\n",
        ),
        (
            "    print((Array.ones((2, 3)) @ Array.ones((2,)))[0])\n",
            "panic: array lengths differ in dimension 1: 3 and 2\n  --> main.byn:2:12\n",
        ),
        (
            "    print((Array.fill((1, 1), 4611686018427387904) @ Array.fill((1,), 4))[0])\n",
            "panic: integer overflow in `*`\n  --> main.byn:2:12\n",
        ),
    ];
    for (index, (line, expected)) in cases.into_iter().enumerate() {
        let program = format!("def main():\n{line}");
        let (printed, status, report) = run(&format!("array-panic-{index}"), &program).unwrap();
        assert_eq!(printed, "");
        assert_eq!(status, Some(101), "{report}");
        assert_eq!(report, expected);
    }
}

/// A program that takes the distinct elements of arrays and counts them: integers, floats
/// with NaN and both zeros, `bool`, `f32`, `u8`, an empty array, a parameter, and columns of
/// a frame.
const DISTINCT: &str = r#"
from math import nan


def distinct(values: Array[i64, 1]) -> Array[i64, 1]:
    return values.unique()


def main():
    days = Array([3, 1, 3, 2, 1, 3, -7])
    print(days.unique(), days.nunique())
    prices = Array([2.5, nan, 1.0, 2.5, nan, 0.0, -0.0, 1.0])
    print(prices.unique(), prices.nunique())
    flags = Array([True, True, False, True])
    print(flags.unique(), flags.nunique())
    small: Array[f32, 1] = Array([1.5, 1.5, 0.25])
    print(small.unique(), small.nunique())
    bytes: Array[u8, 1] = Array([255, 0, 255])
    print(bytes.unique().sum(), bytes.nunique())
    empty = days[days > 100]
    print(empty.unique(), empty.nunique(), len(empty.unique()))
    print(distinct(days)[1], days.unique().sum(), len(days))
    frame = DataFrame({"day": days.copy(), "price": Array.fill(7, 1.5)})
    print(frame.day.unique(), frame.price.nunique(), frame["day"].nunique())
    print(days[days.unique().argsort()])
"#;

/// `unique` gives the distinct elements in the order they first appear, NaN once and `0.0`
/// and `-0.0` as one, and `nunique` counts them without NaN: every line is what pandas 3
/// prints for the same values.
#[test]
fn distinct_elements_are_kept_and_counted() {
    let expected = [
        "[ 3  1  2 -7] 4\n",
        "[2.5 nan 1.  0. ] 3\n",
        "[ True False] 2\n",
        "[1.5  0.25] 2\n",
        "255 2\n",
        "[] 0 0\n",
        "1 -1 7\n",
        "[ 3  1  2 -7] 1 4\n",
        "[2 1 3 3]\n",
    ];
    let (stdout, code, report) = run("array-distinct", DISTINCT).unwrap();
    assert_eq!(stdout, expected.concat());
    assert_eq!((code, report.as_str()), (Some(0), ""));
}

/// A `Fixed` array with a dimension of length 0 has no smallest or largest element, so `min` and
/// `max`, whole or along an axis, panic as they do for an `Array` (roadmap 1.9.871, Neon's issue
/// #1324). Before, they read stack memory past the empty array.
#[test]
fn extremes_of_an_empty_fixed_array_panic() {
    let cases = [
        (
            "Fixed[f64, (0,)]",
            "    print(a.min())\n",
            "panic: `a.min()` of an empty array\n  --> main.byn:6:11\n",
        ),
        (
            "Fixed[f64, (0, 3)]",
            "    print(a.max(axis=0))\n",
            "panic: `a.max(axis=0)` of an empty array\n  --> main.byn:6:11\n",
        ),
        (
            "Fixed[f64, (0,)]",
            "    print(max(a))\n",
            "panic: `max(a)` of an empty array\n  --> main.byn:6:11\n",
        ),
    ];
    for (index, (ty, line, expected)) in cases.into_iter().enumerate() {
        let program = format!("Empty = {ty}\n\n\ndef main():\n    a = Empty.zeros()\n{line}");
        let (printed, status, report) = run(&format!("fixed-empty-{index}"), &program).unwrap();
        assert_eq!(printed, "");
        assert_eq!(status, Some(101));
        assert_eq!(report, expected);
    }
}

/// `Array[f64, 1].zeros(n)`, `Array[f64].ones((n,))` and `Array[i64, 2].fill(shape, value)`,
/// the element type written on the class, build the array `Array.zeros(n, dtype=f64)` builds,
/// and a `prange` loop stores into one element by element (roadmap 1.9.486, issue #1668).
/// Before, the call was not lowered, the stores were refused as indexing strings, and under
/// `prange` the checker refused them as writes every iteration shares.
#[test]
fn an_array_class_with_its_element_type_creates_arrays() {
    let program = "\
def main() -> None:
    n = 4
    days = Array[f64, 1].zeros(n)
    for i in range(n):
        days[i] = 1.0 * i
    grid = Array[f64].ones((n,))
    for i in prange(n):
        grid[i] = 2.0 * i
    flags = Array[i64, 2].fill((2, 3), 7)
    print(days[2], grid[3], grid.sum(), flags[1, 2])
";
    let (printed, status, report) = run("typed-array-class", program).unwrap();
    assert_eq!(report, "");
    assert_eq!((printed.as_str(), status), ("2.0 6.0 12.0 7\n", Some(0)));
}

/// `zeros`, `ones` and `fill` called on a `Fixed` type written out, without an alias, also in a
/// generic function; it passed the checker as an unknown type and failed to build (issue #1992).
#[test]
fn a_fixed_type_written_out_creates_arrays() {
    let program = "\
def pair[T: Number](a: T):
    print(Fixed[T, (2,)].fill(a))


def main():
    v = Fixed[f32, (2,)].fill(1.5)
    v[0] += 1.0
    print(v, v.dot(v), Fixed[f64, (2, 2)].ones().sum(), Fixed[i64, (3,)].zeros())
    pair(2)
    pair(0.5)
";
    let expected = "[2.5 1.5] 8.5 4.0 [0 0 0]\n[2 2]\n[0.5 0.5]\n";
    prints("fixed_type_written_out", program, expected).unwrap();
}

/// Arrays of 32 MiB whose memory is used again (roadmap 2.33) start as zeros and keep their own
/// values, in a loop and on the threads of a parallel one, and a freed one never shares its memory
/// with two new ones.
#[test]
fn arrays_in_memory_used_again_start_as_zeros() {
    let program = "\
def passes(count: int) -> f64:
    total = 0.0
    for k in range(count):
        made = Array.zeros(4194304)
        total += made.sum()
        made[:] = 1.0
        other = Array.zeros(4194304)
        twice = made + made
        total += other.sum() + twice.sum() - 2.0 * made.sum()
        other[:] = 5.0
    return total

def main() -> None:
    print(passes(3))
    found = Array.zeros(8)
    for k in prange(8):
        found[k] = passes(1)
        made = Array.zeros(4194304)
        made[k] = f64(k)
        found[k] += made.sum()
    print(found.sum())
";
    prints("array-memory-used-again", program, "0.0\n28.0\n").unwrap();
}

/// `@` in a function generic over `T: Float`, of two matrices, a matrix and a vector and a vector
/// and a matrix, gives each instance what `@` of its own type gives (roadmap 3.10.16).
#[test]
fn a_generic_function_multiplies_matrices() -> io::Result<()> {
    let program = "\
def products[T: Float](
    a: Array[T, 2], b: Array[T, 2], x: Array[T, 1],
) -> tuple[Array[T, 2], Array[T, 1], Array[T, 1]]:
    return a.T @ b, a @ x, x @ b[:2, :]


def check[T: Float](a: Array[T, 2], b: Array[T, 2]) -> bool:
    n = a.shape[0]
    largest: T = 0.0
    square = a @ b
    for i in range(n):
        for j in range(n):
            total: T = 0.0
            for k in range(n):
                total += a[i, k] * b[k, j]
            largest = max(largest, abs(total - square[i, j]))
    return largest == 0.0


def main():
    a = Array([[1.0, 2.0], [3.0, 4.0]])
    b = Array([[0.5, -1.0], [2.0, 0.1]])
    x = Array([1.0, -1.0])
    print(products(a, b, x))
    print(products(a.astype(f32), b.astype(f32), x.astype(f32)))
    large = Array.fill((70, 70), 0.1)
    print(check(large, large), check(large.astype(f32), large.astype(f32)))
";
    let (output, status, report) = run("generic-matrix-product", program)?;
    assert_eq!((status, report.as_str()), (Some(0), ""));
    let products = "([[ 6.5 -0.7]\n [ 9.  -1.6]], [-1. -1.], [-1.5 -1.1])\n";
    assert_eq!(output, format!("{products}{products}True True\n"));
    Ok(())
}
