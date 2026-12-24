//! `linalg.norm` (roadmap 3.10.13): every order of vector and matrix norm against `NumPy` 2.5.5's
//! answers, the empty, infinite and NaN cases, and lengths whose squares leave the range of the
//! type, where `NumPy` itself gives `inf` or 0.

use super::{baryon_build, package, panic_report, prints, stderr};
use std::process::Command;

/// Vectors: each kind of `ord`, `f32` and complex entries, no entries, infinities and NaN.
#[test]
fn norm_of_vectors_matches_numpy() {
    let program = "\
from math import inf, nan
import linalg
from linalg import norm


def show(values: list[f64]):
    for value in values:
        print(f\"{value:.12g}\", end=\" \")
    print()


def main():
    v = Array([3.0, -4.0, 0.0])
    show([norm(v), linalg.norm(v, 1), norm(v, inf), norm(v, -inf), norm(v, 0), norm(v, 3)])
    show([norm(v, ord=0.5), norm(v, -1), norm(Array([3.0, -4.0]), -2), norm(v[:2], 4)])
    narrow = v.astype(f32)
    print(norm(narrow), norm(narrow, 1), norm(narrow, 0))
    z = Array([3.0 + 4.0j, 12.0j])
    show([norm(z), norm(z, 1), norm(z, inf)])
    none = Array.zeros(0)
    show([norm(none), norm(none, 1), norm(none, inf), norm(none, -1)])
    show([norm(Array([inf, nan])), norm(Array([inf, 1.0])), norm(Array([inf, nan]), 3)])
    show([norm(Array([-inf, 1.0]), 3), norm(Array([3.0]), nan), norm(Array([inf, inf]), -2)])
";
    prints(
        "linalg-norm-vectors",
        program,
        "5 7 4 0 2 4.49794144528 \n\
         13.9282032303 0 2.4 4.28457229495 \n\
         5.0 7.0 2.0\n\
         13 17 12 \n\
         0 0 0 inf \n\
         nan inf nan \n\
         inf nan inf \n",
    )
    .unwrap();
}

/// Matrices: the Frobenius norm, each order by number and by name, the norm of every row and of
/// every column, a transpose, a slice, `f32` and complex entries, no rows, and the `LinAlgError` of
/// a matrix with a NaN.
#[test]
fn norm_of_matrices_matches_numpy() {
    let program = "\
from math import inf, nan
from linalg import LinAlgError, norm


def show(values: list[f64]):
    for value in values:
        print(f\"{value:.12g}\", end=\" \")
    print()


def main() -> Raises[None, LinAlgError]:
    m = Array([[1.0, -2.0, 3.0], [4.0, 5.0, -6.0]])
    show([norm(m), norm(m, \"fro\"), norm(m, \"nuc\"), norm(m, 2), norm(m, -2)])
    show([norm(m, 1), norm(m, -1), norm(m, inf), norm(m, -inf), norm(m[:, 1:])])
    print(norm(m, axis=1), norm(m, axis=0), norm(m, axis=-1))
    print(norm(m, 1, axis=1), norm(m, ord=inf, axis=-2), norm(m.T, axis=0))
    narrow = m.astype(f32)
    print(norm(narrow), norm(narrow, 1), norm(narrow, \"fro\"), norm(narrow, axis=1))
    z = Array([[3.0 + 4.0j, 12.0], [0.0, 2.0j]])
    show([norm(z)])
    print(norm(z, axis=1))
    none = Array.zeros((0, 3))
    print(norm(none), norm(none, 1), norm(none, 2), norm(none, \"nuc\"), norm(none, axis=0))
    try:
        norm(Array([[nan, 1.0], [1.0, 1.0]]), 2)
    except LinAlgError as error:
        print(error.message)
";
    prints(
        "linalg-norm-matrices",
        program,
        "9.53939201417 9.53939201417 11.6537853509 9.22502771526 2.42875763564 \n\
         9 5 15 6 8.60232526704 \n\
         [3.74165739 8.77496439] [4.12310563 5.38516481 6.70820393] [3.74165739 8.77496439]\n\
         [ 6. 15.] [4. 5. 6.] [3.74165739 8.77496439]\n\
         9.539392 9.0 9.539392 [3.7416575 8.774964 ]\n\
         13.152946438 \n\
         [13.  2.]\n\
         0.0 0.0 0.0 0.0 [0. 0. 0.]\n\
         SVD did not converge\n",
    )
    .unwrap();
}

/// Lengths whose sum of squares overflows or vanishes, where `NumPy` gives `inf` or 0: right to a
/// few units in the last place, for a vector, a matrix, a line of one and an order of 3, down to
/// the least `f64`; and still `inf` where the length itself passes the largest number.
#[test]
fn norm_does_not_overflow_or_underflow() {
    let program = "\
from linalg import norm


def close(value: f64, known: f64) -> bool:
    return abs(value / known - 1.0) < 1e-15


def main():
    v = Array([3.0, -4.0])
    huge = v * 1e200
    tiny = v * 1e-200
    print(close(norm(huge), 5e200), close(norm(tiny), 5e-200), norm(Array([5e-324])))
    print(close(norm(huge, 3), 4.497941445275415e200), close(norm(tiny, 3), 4.497941445275415e-200))
    print(close(norm(v * 1e-130), 5e-130), close(norm(v * 1e-155), 5e-155))
    narrow = v.astype(f32)
    print(abs(norm(narrow * f32(1e30)) / f32(5e30) - 1.0) < 3e-7)
    print(abs(norm(narrow * f32(1e-30)) / f32(5e-30) - 1.0) < 3e-7)
    rows = Array([[3e200, -4e200], [3e-200, -4e-200], [3.0, 4.0]])
    lengths = norm(rows, axis=1)
    print(close(lengths[0], 5e200), close(lengths[1], 5e-200), lengths[2])
    print(close(norm(rows), 5e200), close(norm(rows[1:2, :]), 5e-200))
    print(norm(Array([1.5e308, 1.5e308])), norm(Array([0.0, -0.0])))
";
    prints(
        "linalg-norm-range",
        program,
        "True True 5e-324\n\
         True True\n\
         True True\n\
         True\n\
         True\n\
         True True 5.0\n\
         True True\n\
         inf 0.0\n",
    )
    .unwrap();
}

/// An order no matrix norm has, by number and by name, and an axis a matrix does not have, each
/// panic with the text of `NumPy`'s error, and so does the smallest value of an empty array, with
/// a text of our own: it used to be 0 or `inf`.
#[test]
fn norm_refuses_what_has_no_answer() {
    for (name, call, message) in [
        ("number", "norm(m, 3)", "Invalid norm order for matrices."),
        (
            "name",
            "norm(m, \"max\")",
            "Invalid norm order for matrices.",
        ),
        (
            "axis",
            "norm(m, axis=2)[0]",
            "axis 2 is out of bounds for array of dimension 2",
        ),
        (
            "empty-vector",
            "norm(m[0, :0], -inf)",
            "norm: an empty array has no smallest entry",
        ),
        (
            "empty-lines",
            "norm(m[:, :0], -inf, axis=1)[0]",
            "norm: an empty array has no smallest entry",
        ),
        (
            "empty-rows",
            "norm(m[:0, :], -inf)",
            "norm: an empty matrix has no smallest row, column or singular value",
        ),
        (
            "empty-columns",
            "norm(m[:, :0], -1)",
            "norm: an empty matrix has no smallest row, column or singular value",
        ),
        (
            "empty-values",
            "norm(m[:0, :], -2)",
            "norm: an empty matrix has no smallest row, column or singular value",
        ),
    ] {
        let program = format!(
            "from math import inf\nfrom linalg import LinAlgError, norm\n\n\n\
             def main() -> Raises[None, LinAlgError]:\n    \
             m = Array.zeros((2, 2))\n    print({call})\n"
        );
        let directory = package(&format!("linalg-norm-{name}"), &[("main.byn", &program)]).unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).output().unwrap();
        assert_eq!(ran.status.code(), Some(101));
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
}

/// The worked example in the reference's `norm` section builds and prints what the chapter says.
#[test]
fn the_reference_example_of_norm_runs() {
    let chapter = include_str!("../../../../../docs/reference/linear-algebra.md");
    let section = &chapter[chapter.find("## `linalg.norm`").unwrap()..];
    let block = |fence: &str, index: usize| {
        let opened = section.split(fence).nth(index).unwrap();
        opened.split("```").next().unwrap()
    };
    prints(
        "linalg-norm-example",
        block("```python\n", 2),
        block("```text\n", 1),
    )
    .unwrap();
}
