//! `a.T` and `a.reshape(shape)` as views (decision 0074), built and run: each line is what
//! `NumPy` prints for the same program, writes through a view reach the array, and lengths that
//! do not hold the array's elements panic where the call is.

use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name`, runs it, and returns its exit code, standard output
/// and panic report.
fn run(name: &str, program: &str) -> io::Result<(Option<i32>, String, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    Ok((
        run.status.code(),
        String::from_utf8_lossy(&run.stdout).into_owned(),
        panic_report(&run),
    ))
}

/// Transposes and reshapes read, passed to a function, used in arithmetic, `@` and a mask, and
/// written through, element by element and with `+=`, of an `Array`, a slice, a `Fixed` array
/// and a new array; every line is what `NumPy` 2.5 prints for the same program.
#[test]
fn views_print_what_numpy_prints() {
    let (code, stdout, report) = run("views", PROGRAM).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, NUMPY);
}

/// A view in an f-string is written where it stands, a slice, a transpose or a reshape, of a
/// variable or a parameter (issue #2383): a compiler with its own checks on refused to build it.
#[test]
fn views_are_written_in_an_f_string() {
    let program = r#"def show(m: Array[f64, 2], row: i64) -> str:
    return f"{m[row, :]} and {m.T[1:, 0]}"


def main():
    a = Array.zeros((2, 3), f64)
    a[1, 2] = 4.0
    print(f"{a[1, :]}, {a[:, 2]}")
    print(f"{a[:, 1:]}")
    print(f"{a[1, ::-1]} {a.reshape(6)[4:]}")
    print(show(a, 1), len(f"{a[1, :]}" + "!"))
"#;
    let (code, stdout, report) = run("views-in-text", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(
        stdout,
        "\
[0. 0. 4.], [0. 4.]
[[0. 0.]
 [0. 4.]]
[4. 0. 0.] [0. 4.]
[0. 0. 4.] and [0. 0.] 11
"
    );
}

/// A copy of a long array holds every element, whether its last piece of 1 MiB is whole, one
/// element long or one short, of numbers, small integers and structs; and so does one of long rows
/// cut out of an array.
#[test]
fn long_arrays_are_copied_whole() {
    let program = "\
class Star(Struct, Copy):
    x: f64
    y: f64
    z: f64


def main():
    for size in [131071, 131072, 131073, 262144, 300001]:
        a = Array.arange(size)
        b = a.copy()
        a[0] = -1
        assert b.size == size
        for i in range(size):
            assert b[i] == i
    c = Array.zeros(1048577 + 7, dtype=u8)
    for i in range(c.size):
        c[i] = u8(i % 251)
    d = c.copy()
    for i in range(c.size):
        assert d[i] == u8(i % 251)
    stars = Array([Star(i * 1.0, i * 2.0, i * 3.0) for i in range(50000)])
    others = stars.copy()
    for i in range(50000):
        assert others[i].x == i and others[i].z == i * 3.0
    rows = Array.arange(600000).reshape(3, 200000).copy()
    part = rows[1:, 5:199000].copy()
    for i in range(2):
        for j in range(198995):
            assert part[i, j] == (i + 1) * 200000 + j + 5
    print(rows.copy().sum(), part.shape)
";
    let (code, stdout, report) = run("copy-long", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, "179999700000 (2, 198995)\n");
}

/// One length written `-1` is worked out from the others, in any place, of a new array, a
/// `Fixed` array, a quantity and an empty array, and the view is written through: the shapes are
/// `NumPy`'s (decision 0074, amended 2026-12-24).
#[test]
fn a_length_of_minus_one_is_worked_out() {
    let program = "\
from astrobaryon import units as u

Four = Fixed[f64, (4,)]


def main():
    a = Array.arange(24)
    print(a.reshape(2, -1).shape, a.reshape(-1).shape, a.reshape(2, -1, 4).shape)
    print(a.reshape((-1, 6)).shape, a.reshape(-1, 1, 24, 1).shape)
    print(a.reshape(4, -1)[3, 5], a.reshape(-1, 3)[7, 2])
    print(Array.zeros(0).reshape(3, -1).shape, Array.zeros(0).reshape(-1).shape)
    a.reshape(-1, 12)[1, 0] = 99
    print(a[12])
    rows = 3
    b = a.reshape(rows, -1).copy()
    print(b.shape, b.reshape(-1).sum())
    print(Four(1.0, 2.0, 3.0, 4.0).reshape(-1, 2))
    lengths = Array.linspace(0.0, 5.0, 6) * u.m
    print(lengths.reshape(2, -1))
";
    let (code, stdout, report) = run("reshape-inferred", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(
        stdout,
        "\
(2, 12) (24,) (2, 3, 4)
(4, 6) (1, 1, 24, 1)
23 23
(3, 0) (0,)
99
(3, 8) 363
[[1. 2.]
 [3. 4.]]
[[0. 1. 2.]
 [3. 4. 5.]] m
"
    );
}

/// Lengths whose product is not the array's size panic with both counts, as `NumPy` raises
/// `ValueError`; a negative length panics saying so, even where the product is the size, and even
/// where it is a -1 that the program computes. A length written `-1` that the others do not
/// divide the array into panics with the elements the nearest shape below holds.
#[test]
fn lengths_of_another_size_panic() {
    let negative = "panic: cannot reshape an array of size 6: a length of the new shape is \
                    negative, or the lengths' product does not fit in an int\n  \
                    --> main.byn:3:11\n";
    for (name, lengths, expected) in [
        (
            "reshape-larger",
            "4, 2",
            "panic: cannot reshape an array of size 6 into a shape of 8 elements\n  \
             --> main.byn:3:11\n",
        ),
        ("reshape-negative", "-2, -3", negative),
        ("reshape-computed", "3, a.size - 7", negative),
        ("reshape-negative-beside", "-2, -1", negative),
        (
            "reshape-uneven",
            "4, -1",
            "panic: cannot reshape an array of size 6 into a shape of 4 elements\n  \
             --> main.byn:3:11\n",
        ),
        (
            "reshape-none-beside",
            "0, -1",
            "panic: cannot reshape an array of size 6 into a shape of 0 elements\n  \
             --> main.byn:3:11\n",
        ),
    ] {
        let program = format!(
            "def main():\n    a = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])\n    \
             print(a.reshape({lengths}))\n"
        );
        let (code, _, report) = run(name, &program).unwrap();
        assert_eq!((code, report.as_str()), (Some(101), expected));
    }
}

/// The program of [`views_print_what_numpy_prints`].
const PROGRAM: &str = "\
Mat = Fixed[f64, (2, 3)]


def total(a: Array[f64, 2]) -> f64:
    return a.sum()


def first_to(a: InOut[Array[f64, 2]], value: f64):
    a[0, 0] = value


def main():
    a = Array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])
    print(a.T)
    print(a.T.shape, total(a.T))
    print(a.T * 2.0 + 1.0)
    a.T[0, 1] = 50.0
    print(a)
    b = a.T.copy()
    b[0, 0] = -1.0
    print(a[0, 0], b)
    m = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    print(m.reshape(2, 3))
    print(m.reshape((3, 2)) + 0.5)
    m.reshape(2, 3)[1, :] = 0.0
    print(m)
    print(a.T[1:, :])
    print(a.T @ a)
    print(a[0:2, 1:].T)
    a.T += 1.0
    print(a)
    print(len(a.T), a.T.max(), a.T[a.T > 4.0])
    f: Mat = Mat((1.0, 2.0, 3.0), (4.0, 5.0, 6.0))
    print(f.T, f.reshape(3, 2))
    first_to(m.reshape(3, 2).T, 9.0)
    rows = 2
    print(m, (m * 2.0).reshape(rows, m.size // rows))
";

/// What `NumPy` 2.5 prints for [`PROGRAM`].
const NUMPY: &str = "\
[[1. 4.]
 [2. 5.]
 [3. 6.]]
(3, 2) 21.0
[[ 3.  9.]
 [ 5. 11.]
 [ 7. 13.]]
[[ 1.  2.  3.]
 [50.  5.  6.]]
1.0 [[-1. 50.]
 [ 2.  5.]
 [ 3.  6.]]
[[1. 2. 3.]
 [4. 5. 6.]]
[[1.5 2.5]
 [3.5 4.5]
 [5.5 6.5]]
[1. 2. 3. 0. 0. 0.]
[[2. 5.]
 [3. 6.]]
[[2501.  252.  303.]
 [ 252.   29.   36.]
 [ 303.   36.   45.]]
[[2. 5.]
 [3. 6.]]
[[ 2.  3.  4.]
 [51.  6.  7.]]
3 51.0 [51.  6.  7.]
[[1. 4.]
 [2. 5.]
 [3. 6.]] [[1. 2.]
 [3. 4.]
 [5. 6.]]
[9. 2. 3. 0. 0. 0.] [[18.  4.  6.]
 [ 0.  0.  0.]]
";

/// `x.copy()` in two and three dimensions, of arrays whose elements lie next to each other and
/// of views whose elements do not, in a field, a parameter and a generic function, and into a
/// view (roadmap 2.29); every array line is what `NumPy` 2.5 prints for the same program.
#[test]
fn a_copy_holds_what_its_view_shows() -> io::Result<()> {
    let program = "\
class Photo(Struct):
    samples: Array[u8, 3]

    def taken(self) -> Array[u8, 3]:
        return self.samples.copy()


def twin[T: Number](a: Array[T, 2]) -> Array[T, 2]:
    return a.copy()


def main() -> None:
    table = Array([[1, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12]])
    print(twin(table)[2, :], twin(table[::2, 1:3]), twin(table.T)[3, :])
    print(table[::-1, :].copy()[0, :], table[1:2, :].copy(), table[:, 2:3].copy()[:, 0])
    print(table[2:1, :].copy(), table[2:1, :].copy().shape)
    samples = Array.zeros((2, 3, 2), u8)
    for row in range(2):
        for column in range(3):
            samples[row, column, 1] = u8(10 * row + column)
    photo = Photo(samples)
    kept = photo.taken()
    photo.samples[1, 2, 1] = u8(99)
    print(kept[:, :, 1], photo.samples[1:2, 1:3, :].copy())
    table[0:2, 0:2] = table[1:3, 2:4].copy()
    print(table)
";
    let expected = "\
[ 9 10 11 12] [[ 2  3]
 [10 11]] [ 4  8 12]
[ 9 10 11 12] [[5 6 7 8]] [ 3  7 11]
[] (0, 4)
[[ 0  1  2]
 [10 11 12]] [[[ 0 11]
  [ 0 99]]]
[[ 7  8  3  4]
 [11 12  7  8]
 [ 9 10 11 12]]
";
    let (code, output, report) = run("copied_views", program)?;
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(output, expected);
    Ok(())
}

/// An array made in the expression that reshapes it is kept in its new shape, in every place a
/// value is kept, and in a `prange` (decision 0074, amended 2026-12-24): made by a call, by
/// arithmetic, by a comparison, by a function that copies a borrowed view, with a length of `-1`
/// and with none; every array line is what `NumPy` 2.5 prints for the same program.
#[test]
fn a_new_array_is_kept_in_its_new_shape() -> io::Result<()> {
    let program = "\
def table[T: Number](values: Array[T, 1], rows: int) -> Array[T, 2]:
    return values.copy().reshape(rows, -1)


def corners(n: int) -> Array[int, 1]:
    out = Array.zeros(n, int)
    for i in prange(n):
        cells = Array.arange(6 * (i + 1)).reshape(2, -1)
        out[i] = cells[1, 0]
    return out


def main() -> None:
    a = Array.arange(15).reshape(3, 5)
    print(a)
    b = (a * 2).reshape(5, 3)
    print(b[4, :], a[2, 4])
    b[0, 0] = 7
    c = b[1:3, :].copy().reshape((3, 2))
    print(c.T.copy(), (c > 9).reshape(-1), (-c).reshape(6))
    print(table(b[:, 0], 5).shape, table(Array([1.5, 2.5]), 1))
    print(Array.arange(24).reshape(2, 3, 4)[1, 2, :], Array.zeros(0).reshape(3, 0).shape)
    print(corners(5))
";
    let expected = "\
[[ 0  1  2  3  4]
 [ 5  6  7  8  9]
 [10 11 12 13 14]]
[24 26 28] 14
[[ 6 10 14]
 [ 8 12 16]] [False False  True  True  True  True] [ -6  -8 -10 -12 -14 -16]
(5, 1) [[1.5 2.5]]
[20 21 22 23] (3, 0)
[ 3  6  9 12 15]
";
    let (code, output, report) = run("reshaped_new_arrays", program)?;
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(output, expected);
    Ok(())
}

/// A new array that does not fit its new shape panics with both counts, as a view does.
#[test]
fn a_new_array_that_does_not_fit_panics() -> io::Result<()> {
    let program = "\
def main() -> None:
    a = Array.arange(15).reshape(4, 4)
    print(a)
";
    let (code, output, report) = run("reshaped_misfit", program)?;
    assert_eq!((code, output.as_str()), (Some(101), ""));
    assert_eq!(
        report,
        "\
panic: cannot reshape an array of size 15 into a shape of 16 elements
  --> main.byn:2:9
"
    );
    Ok(())
}
