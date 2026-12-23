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

/// Lengths whose product is not the array's size panic with both counts, as `NumPy` raises
/// `ValueError`; a negative length panics saying so, even where the product is the size.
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
