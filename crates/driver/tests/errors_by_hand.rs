//! Errors that say what to write where a real `NumPy` or `SciPy` program had to be changed by hand
//! (roadmap 1.14.81): each program goes through every stage of `baryon check`, and the notes are
//! compared in full. The code that the notes for `Array.name` show is built and run in
//! `build/borrowed_names.rs`.

use driver::Session;

/// The notes of the errors in the program `text`, in order.
fn notes(text: &str) -> Vec<String> {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text) {
        return vec![error.to_string()];
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .flat_map(|text| {
            text.lines()
                .filter_map(|line| line.trim_start().strip_prefix("= note: "))
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Modules that Baryon does not have say what there is, whichever way they are imported.
#[test]
fn a_missing_module_says_what_there_is() {
    let sparse = "Baryon has no sparse matrices yet: `linalg.solve_banded` solves a matrix with \
                  few diagonals, and an `Array` holds all the numbers of any other";
    let pictures = "SciPy downloads these pictures and signals: open a file of your own, \
                    `from images import Image`, then `Image.open(path)`";
    let polynomial = "arrays are built in, with no import: write `Array.polynomial` where the \
                      program uses it, and the compiler says what does its job";
    let pairs = [
        ("from scipy.sparse.linalg import spsolve", sparse),
        ("import sparse", sparse),
        ("from scipy.datasets import face", pictures),
        ("from numpy.polynomial import Polynomial", polynomial),
    ];
    for (line, expected) in pairs {
        let program = format!("{line}\n\n\ndef main():\n    pass\n");
        assert_eq!(notes(&program), [expected], "{line}");
    }
}

/// Parts of `NumPy` that do their job another way here.
#[test]
fn parts_of_numpy_say_what_does_their_job() {
    let polynomial = "a polynomial is an array of its coefficients, the highest power first: \
                      `Array.polyval(c, x)`, `Array.polyder(c)` and `Array.roots(c)`";
    let pairs = [
        ("Array.poly1d(a)", polynomial),
        ("Array.polynomial.Polynomial(a)", polynomial),
        (
            "Array.ma.masked_where(a > 1.0, a)",
            "choose the values that count with a mask, `a[a > 1.0]`, or mark the others NaN and \
             use `nanmean` and its kind from `stats`",
        ),
        (
            "Array.testing.assert_allclose(a, a)",
            "write `assert Array.allclose(a, b)`, which stops the program when two arrays differ",
        ),
        (
            "Array.block([[a]])",
            "join each row of blocks, then the rows: `Array.vstack([Array.hstack([a, b]), \
             Array.hstack([c, d])])`",
        ),
        (
            "Array.apply_along_axis(len, 0, a)",
            "call the function on each row: \
             `Array([f(m[i, :]) for i in range(m.shape[0])])`",
        ),
        (
            "np.complex128(1.0)",
            "the type is `complex128` here, built in",
        ),
    ];
    for (call, expected) in pairs {
        let program = format!("def main():\n    a = Array([1.0, 2.0])\n    print({call})\n");
        assert_eq!(notes(&program), [expected], "{call}");
    }
}

/// `*` in a call and in a definition: `product` counts its own repeats, a fit's parameters are
/// written out, and arguments are handed on with `*Ts`.
#[test]
fn a_star_says_what_to_write() {
    let program = "\
from itertools import product


def line(x: f64, a: f64, b: f64) -> f64:
    return a * x + b


def main():
    for signs in product(*[(-1, 1)] * 3):
        print(signs)
    for dice in product(*[[1, 2]] * 2):
        print(dice)
    fitted = (2.0, 3.0)
    print(line(1.0, *fitted))
";
    assert_eq!(
        notes(program),
        [
            "say how many times: `product((-1, 1), repeat=3)`",
            "say how many times: `product([1, 2], repeat=2)`",
            "only a tuple, as the last argument of a call to a `Callable` value, is unpacked: \
             `fun(t, y, *args)`; pass each other argument by position or by name, such as \
             `fitted[0], fitted[1]`",
        ]
    );
    assert_eq!(
        notes("def step(u: f64, *args) -> f64:\n    return u\n"),
        [
            "declare each parameter, or take a `list[T]` or an `Array`",
            "to hand them on to a function: `def call[*Ts](f: Callable[[f64, *Ts], f64], x: f64, \
             args: tuple[*Ts]) -> f64:`, which calls `f(x, *args)`",
        ]
    );
}

/// What `SciPy` converts without a word: the tuple that the right side of an equation returns, a
/// starting tuple, and a mask given for whole numbers.
#[test]
fn a_value_scipy_converts_is_told_how() {
    let program = "\
from integrate import solve_ivp
from ndimage import find_objects


def decay(t: f64, y: Array[f64, 1]) -> tuple[f64, f64]:
    return (y[1], -y[0])


def fall(t: f64, y: Array[f64, 1]) -> Array[f64, 1]:
    return -y


def main():
    a = Array([1.0, 2.0])
    solution = solve_ivp(decay, (0.0, 1.0), a)
    other = solve_ivp(fall, (0.0, 1.0), (0.0, 1.0))
    mask = Array.zeros((3, 3)) > 1.0
    print(find_objects(mask), find_objects(Array.zeros((3, 3)) > 1.0))
";
    assert_eq!(
        notes(program),
        [
            "return an array: `return Array([...])`, and `-> Array[f64, 1]` in the function's \
             first line",
            "an array is made from a list: `Array([0.0, 1.0])`",
            "a mask as 0 and 1: `mask.astype(i64)`",
            "a mask as 0 and 1: `(Array.zeros((3, 3)) > 1.0).astype(i64)`",
        ]
    );
}

/// A call that no overload takes says which argument is wrong before it lists the overloads.
#[test]
fn a_refused_call_names_the_argument() {
    let program = "\
import stats
from math import inf


def gap(x: Array[f64, 1], y: Array[f64, 1]) -> f64:
    return x.sum() - y.sum()


def spread(x: Array[f64, 1], y: Array[f64, 1]) -> Raises[f64, ValueError]:
    return stats.wilcoxon(x, y).statistic


def main():
    k = Array([1, 2])
    stats.permutation_test((Array([1.0]), Array([1.0])), gap, n_resamples=inf)
    stats.permutation_test((Array([1.0]), Array([1.0])), spread)
    stats.permutation_test((k, Array([1.0])), gap)
";
    let found = notes(program);
    let starts = [
        "`n_resamples` takes `i64`, found `f64`; the overloads are `def permutation_test(",
        "`statistic` takes `Callable[[Array[f64, 1], Array[f64, 1]], f64]`",
        "`data` takes `tuple[Array[f64, 1], Array[f64, 1]]`",
    ];
    assert_eq!(found.len(), starts.len(), "{found:#?}");
    for (note, start) in found.iter().zip(starts) {
        assert!(note.starts_with(start), "{note}");
    }
    assert!(
        found[1].contains("it can raise `ValueError`"),
        "{}",
        found[1]
    );
    assert!(
        found[2].ends_with("; convert it: `k.astype(f64)`"),
        "{}",
        found[2]
    );
}
