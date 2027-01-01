//! Expressions on arrays of several dimensions, which run as one loop where every array lies in
//! one piece and as a nest of loops where one does not (roadmap 2.76): the elements, the order
//! they are computed in and the panics are the same.

use super::{BARYON, build_runtime, package, panic_report, stderr};
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// Expressions on whole arrays, transposes, parts of arrays, arrays without elements and arrays
/// of three dimensions, and updates in place.
const PROGRAM: &str = "\
def counted(shape: tuple[int, int]) -> Array[f64, 2]:
    a = Array.zeros(shape)
    for i in range(shape[0]):
        for j in range(shape[1]):
            a[i, j] = f64(i * shape[1] + j)
    return a


def main():
    a = counted((4, 3))
    b = 12.0 - a
    print(a * 2.0 + b)
    print(a.T - b.T)
    print(a[:, ::2] * b[:, ::2])
    print(a[1:3] + b[2:])
    print(a[:, 1:] - b[:, :2])
    print(a[:1] + b[:1])
    print(a[:, :1] * b[:, :1])
    print((a[:0] + b[:0]).shape, (a[:, :0] + b[:, :0]).shape)
    c = Array.zeros((2, 3, 4))
    for i in range(2):
        for j in range(3):
            for k in range(4):
                c[i, j, k] = f64(12 * i + 4 * j + k)
    print(c / 4.0 + c)
    print(c[:, 1] - c[:, 0])
    print(c[1] * c[0])
    a[1:3] *= 2.0
    a[:, 1] += 1.0
    a += b
    print(a)
";

/// What [`PROGRAM`] prints, which is what `NumPy` 2.5 prints for the same expressions.
const PRINTED: &str = "\
[[12. 13. 14.]
 [15. 16. 17.]
 [18. 19. 20.]
 [21. 22. 23.]]
[[-12.  -6.   0.   6.]
 [-10.  -4.   2.   8.]
 [ -8.  -2.   4.  10.]]
[[ 0. 20.]
 [27. 35.]
 [36. 32.]
 [27. 11.]]
[[9. 9. 9.]
 [9. 9. 9.]]
[[-11.  -9.]
 [ -5.  -3.]
 [  1.   3.]
 [  7.   9.]]
[[12. 12. 12.]]
[[ 0.]
 [27.]
 [36.]
 [27.]]
(0, 3) (4, 0)
[[[ 0.    1.25  2.5   3.75]
  [ 5.    6.25  7.5   8.75]
  [10.   11.25 12.5  13.75]]

 [[15.   16.25 17.5  18.75]
  [20.   21.25 22.5  23.75]
  [25.   26.25 27.5  28.75]]]
[[4. 4. 4. 4.]
 [4. 4. 4. 4.]]
[[  0.  13.  28.  45.]
 [ 64.  85. 108. 133.]
 [160. 189. 220. 253.]]
[[12. 13. 12.]
 [15. 17. 17.]
 [18. 20. 20.]
 [12. 13. 12.]]
";

/// Builds and runs the package in `directory`, with `options` such as `--release`.
fn run(options: &[&str], directory: &Path) -> io::Result<Output> {
    build_runtime();
    Command::new(BARYON)
        .arg("run")
        .args(options)
        .arg(directory.join("package"))
        .output()
}

/// The program in both kinds of build.
#[test]
fn arrays_in_one_piece_and_in_parts_give_numpys_numbers() {
    let directory = package("rows-as-one", &[("main.byn", PROGRAM)]).unwrap();
    for options in [&[][..], &["--release"]] {
        let ran = run(options, &directory).unwrap();
        assert!(ran.status.success(), "{}", stderr(&ran));
        assert_eq!(String::from_utf8_lossy(&ran.stdout), PRINTED);
    }
}

/// The first element that stops the program is the first one in row after row: here the `+` that
/// overflows at the end of the first row, not the division by zero at the start of the second.
#[test]
fn elements_are_computed_row_after_row() {
    let program = "\
def main():
    a = Array([[1, 2, 9223372036854775807], [4, 5, 6]])
    b = Array([[1, 1, 1], [0, 1, 1]])
    print((a + 1) // b)
";
    let parts = program.replace("(a + 1) // b", "(a[:, 1:] + 1) // b[:, :2]");
    for (name, program) in [("one-piece", program), ("parts", &parts)] {
        let name = format!("rows-as-one-{name}");
        let directory = package(&name, &[("main.byn", program)]).unwrap();
        let ran = run(&[], &directory).unwrap();
        let report = panic_report(&ran);
        assert!(
            report.starts_with("panic: integer overflow in `+`\n"),
            "{report}"
        );
    }
}
