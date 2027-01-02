//! Overloaded library functions (decision 0067), end to end: programs call `special.loggamma`,
//! whose real and complex forms share the name, and the rendered diagnostics are compared in
//! full. A library file of the test's own, under `<std>/`, holds the overloads the library does
//! not have yet: a generic one beside concrete ones.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks a package of `(path, text)` files and returns every diagnostic, rendered and joined
/// by blank lines. An empty string means the package is clean. A file that cannot be added
/// returns the reason instead, which fails the test's comparison.
fn check(files: &[(&str, &str)]) -> String {
    let mut session = Session::new();
    for (path, text) in files {
        if let Err(error) = session.add_file(*path, *text) {
            return error.to_string();
        }
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Checks a package of one file, `main.byn`. The program's first newline, which only lets a
/// test start it on its own line, is dropped.
fn check_one(text: &str) -> String {
    check(&[("main.byn", text.strip_prefix('\n').unwrap_or(text))])
}

#[test]
fn a_call_takes_the_overload_its_arguments_fit() {
    let program = r"
from special import loggamma


def main():
    real: f64 = loggamma(2.5)
    whole: f64 = loggamma(3)
    z: complex128 = loggamma(complex(1.0, 2.0))
    print(real, whole, z)
";
    assert_eq!(check_one(program), "");
}

#[test]
fn a_call_no_overload_fits_lists_the_overloads() {
    let program = r#"
from special import loggamma


def main():
    print(loggamma("three"))
"#;
    assert_eq!(
        check_one(program),
        "\
error: no overload of `loggamma` takes these arguments
 --> main.byn:5:11
  |
5 |     print(loggamma(\"three\"))
  |           ^^^^^^^^^^^^^^^^^ no overload fits
  = note: `x` takes `f64` or `complex128`, found `str`; the overloads are `def loggamma(x: f64) -> f64`, `def loggamma(z: complex128) -> complex128`"
    );
}

/// The lines of the messages in `report` that say what is wrong and what to do.
fn messages(report: &str) -> Vec<&str> {
    report
        .lines()
        .filter(|line| line.starts_with("error") || line.starts_with("   = note"))
        .collect()
}

/// An argument that fits no overload but can be converted is told how, however short the list of
/// overloads is (roadmap 4.2.19.38).
#[test]
fn an_argument_that_can_be_converted_is_told_how() {
    let program = "
from random import default_rng
from stats import median
import byplot as plt


def main() -> Raises[None, ValueError]:
    counts = Array([3, 4, 5])
    x = Array([1.0, 2.0, 3.0])
    ax = plt.axes()
    ax.errorbar(counts, x, yerr=x)
    ax.plot(x, [1.0, 2.0, 3.0])
    print(median([1.0, 2.0]))
    print(default_rng(1).normal(0.0, 1.0, [3, 3]))
";
    assert_eq!(
        messages(&check_one(program)),
        [
            "error: no overload of `errorbar` takes these arguments",
            "   = note: `x` takes `Array[f64, 1]`, found `Array[i64, 1]`; convert it: \
             `counts.astype(f64)`",
            "error: no overload of `plot` takes these arguments",
            "   = note: with the other arguments, `y` takes `Array[f64, 1]`, found `list[f64]`; an \
             array is made from a list: `Array([1.0, 2.0, 3.0])`",
            "error: no overload of `median` takes these arguments",
            "   = note: `a` takes `Array[f64, 1]` or `Array[f64, 2]` or `Array[f64, 3]`, found \
             `list[f64]`; an array is made from a list: `Array([1.0, 2.0])`",
            "error: no overload of `normal` takes these arguments",
            "   = note: `size` takes `i64` or `tuple[i64, i64]` or `tuple[i64, i64, i64]`, found \
             `list[i64]`; write a tuple: `(3, 3)`",
        ]
    );
}

/// Whole numbers and floats written in one list are floats in any order, as in `Array(...)`, and a
/// whole-number variable beside a float stays an error (issue #3151, roadmap
/// 1.9.2231).
#[test]
fn whole_numbers_beside_floats_in_a_list_fit_a_list_of_floats() {
    let program = "
from stats import percentile


def main():
    x = Array([1.0, 2.0, 3.0])
    first = percentile(x, [2.5, 50, 97.5])
    later = percentile(x, [2, 50, 97.5])
    signed = percentile(x, q=[-0, 100.0])
    half = 50
    print(first, later, signed, percentile(x, [half, 97.5]))
";
    assert_eq!(
        messages(&check_one(program)),
        [
            "error: list items must share one type, found `i64` and `f64`",
            "   = note: write each number as the same type: `1.0` for `1`, and `f64(n)` for an \
             integer `n`",
        ]
    );
}

/// A function of one number given an array says what to do, and a call whose argument has no type,
/// after an error of its own, reports nothing more about its type parameters.
#[test]
fn a_function_of_one_number_given_an_array_says_what_to_do() {
    let program = "
def square(x: f64) -> f64:
    \"\"\"Of one number.\"\"\"
    return x * x


def width[T: Float](x: Array[T, 1]) -> T:
    \"\"\"How far `x` reaches.\"\"\"
    return x[len(x) - 1] - x[0]


def main() -> None:
    x = Array([1.0, 2.0, 3.0])
    print(square(x))
    print(width(0.3 * unknown))
";
    assert_eq!(
        messages(&check_one(program)),
        [
            "error: undefined name `unknown`",
            "error: `x` has type `f64`, found `Array[f64, 1]`",
            "   = note: the parameter takes one number: declare it `Array[f64, 1]` to compute on \
             the whole array, or call the function once for each element",
        ]
    );
}

#[test]
fn an_overloaded_name_as_a_value_takes_the_callable_it_fills() {
    let program = r"
import special


def twice(f: Callable[[complex128], complex128], z: complex128) -> complex128:
    return f(f(z))


def main():
    print(twice(special.loggamma, complex(3.0, 1.0)))
";
    assert_eq!(check_one(program), "");
}

/// An overload whose further parameters all have defaults fits a shorter `Callable`, as a function
/// without overloads does, and the one with exactly the `Callable`'s parameters comes first
/// (roadmap 1.7.159): `trapezoid(y)` stands in 0.5.0 programs that integrate with a function.
#[test]
fn an_overload_with_defaults_fits_a_shorter_callable() {
    let program = r"
from fft import fft
from integrate import trapezoid


def of_line(f: Callable[[Array[f64, 1]], f64], y: Array[f64, 1]) -> f64:
    return f(y)


def of_lines(f: Callable[[Array[f64, 2]], Array[f64, 1]], y: Array[f64, 2]) -> Array[f64, 1]:
    return f(y)


def spectrum(
    f: Callable[[Array[f64, 1], int | None], Array[complex128, 1]], y: Array[f64, 1]
) -> Array[complex128, 1]:
    return f(y, 8)


def main():
    print(of_line(trapezoid, Array([1.0, 2.0])), of_lines(trapezoid, Array([[1.0, 2.0]])))
    print(spectrum(fft, Array([1.0, 2.0])))
";
    assert_eq!(check_one(program), "");
}

/// A parameter after `*` is never one the `Callable` passes, which gives its arguments by position:
/// `sharex` of `subplots` here (roadmap 1.7.159).
#[test]
fn an_overload_is_not_given_a_named_argument_by_position() {
    let program = r"
from byplot import Figure, subplots


def drawn(new: Callable[[int, int, tuple[f64, f64], bool], Figure]) -> Figure:
    return new(1, 2, (6.4, 4.8), True)


def main():
    fig = drawn(subplots)
";
    assert_eq!(
        messages(&check_one(program))[0],
        "error: no overload of `subplots` has the signature this `Callable` needs"
    );
}

/// A parameter without a default is never left out.
#[test]
fn an_overload_that_needs_more_is_refused() {
    let program = r"
from integrate import trapezoid


def needs_less(f: Callable[[], f64]) -> f64:
    return f()


def main():
    print(needs_less(trapezoid))
";
    assert_eq!(
        messages(&check_one(program))[0],
        "error: no overload of `trapezoid` has the signature this `Callable` needs"
    );
}

#[test]
fn an_overloaded_name_needs_a_callable_to_be_a_value() {
    let program = r"
from special import loggamma


def main():
    f = loggamma
";
    assert_eq!(
        check_one(program),
        "\
error: `loggamma` has overloads, so it is a value only where a `Callable` is expected
 --> main.byn:5:9
  |
5 |     f = loggamma
  |         ^^^^^^^^ an overloaded function
  = note: the overloads are `def loggamma(x: f64) -> f64`, `def loggamma(z: complex128) -> complex128`"
    );
}

#[test]
fn a_user_module_cannot_define_a_name_twice() {
    let program = r"
def half(x: f64) -> f64:
    return 0.5 * x


def half(x: complex128) -> complex128:
    return 0.5 * x
";
    assert_eq!(
        check_one(program),
        "\
error: `half` is defined twice in this module
 --> main.byn:5:5
  |
5 | def half(x: complex128) -> complex128:
  |     ^^^^ defined again here
 ::: main.byn:1:5
  |
1 | def half(x: f64) -> f64:
  |     ---- first defined here
  = note: one name means one thing in a module; rename one of them"
    );
}

#[test]
fn a_generic_overload_must_exclude_the_concrete_ones() {
    let library = r"
def scale(x: complex128) -> complex128:
    return x


def scale[T: Number](x: T) -> T:
    return x


def shift(x: complex128) -> complex128:
    return x


def shift[T: Float](x: T) -> T:
    return x
";
    let program = r"
def main():
    pass
";
    assert_eq!(
        check(&[("<std>/overloads_test.byn", library), ("main.byn", program)]),
        "\
error: this generic overload also takes the arguments of `def scale(x: complex128) -> complex128`
 --> <std>/overloads_test.byn:6:5
  |
6 | def scale[T: Number](x: T) -> T:
  |     ^^^^^ overlaps a concrete overload
  = note: a generic overload's bound must exclude every concrete overload's types"
    );
}

/// Two generic overloads of one name are an error where the second is defined (decision 0067,
/// point 6), not at each call, which no overload could take (roadmap 1.9.76).
#[test]
fn a_name_has_at_most_one_generic_overload() {
    let library = r"
def solve(x: complex128) -> complex128:
    return x


def solve[T: Float](x: T) -> T:
    return x


def solve[T: Float](x: Array[T, 1]) -> T:
    return x[0]
";
    let program = r"
def main():
    pass
";
    assert_eq!(
        check(&[("<std>/overloads_test.byn", library), ("main.byn", program)]),
        "\
error: `solve` already has a generic overload, `def solve[T: Float](x: T) -> T`
  --> <std>/overloads_test.byn:10:5
   |
10 | def solve[T: Float](x: Array[T, 1]) -> T:
   |     ^^^^^ a second generic overload
   = note: one generic overload may sit beside concrete ones, never two"
    );
}

/// An argument with an error of its own is the only error its call reports: its unknown type
/// would fit every overload, and an "ambiguous call" on top of the real error hid it
/// (roadmap 1.9.78). One argument's error comes from name resolution, the other's from the
/// body's check.
#[test]
fn an_argument_error_is_not_also_an_ambiguous_call() {
    let program = r#"
from special import loggamma


def main():
    print(loggamma(nothing))
    print(loggamma(1.0 + "a"))
"#;
    assert_eq!(
        check_one(program),
        "\
error: undefined name `nothing`
 --> main.byn:5:20
  |
5 |     print(loggamma(nothing))
  |                    ^^^^^^^ not defined in this scope

error: `+` cannot combine `f64` and `str`
 --> main.byn:6:20
  |
6 |     print(loggamma(1.0 + \"a\"))
  |                    ^^^^^^^^^ no such operation
  = note: write the number inside an f-string, `f\"n = {n}\"`, or turn text that holds a number into one: `int(text)`"
    );
}

#[test]
fn an_argument_that_moves_is_checked_once() {
    // Choosing the overload reads the arguments' types; the move in `first(xs)` must still
    // happen once, or the chosen overload's check reports a read after the move.
    let program = r"
from special import loggamma


def first(xs: Owned[list[f64]]) -> f64:
    return xs[0]


def main():
    xs = [3.0, 4.0]
    print(loggamma(first(xs)))
";
    assert_eq!(check_one(program), "");
}

#[test]
fn an_argument_that_borrows_is_checked_once() {
    let program = r"
from special import loggamma


def grow(xs: InOut[list[f64]]) -> f64:
    xs.append(1.0)
    return xs[0]


def main():
    xs = [3.0, 4.0]
    print(loggamma(grow(xs)))
    xs.append(2.0)
    print(len(xs))
";
    assert_eq!(check_one(program), "");
}

/// A model of `curve_fit` with more parameters than its overloads take is shown the form for any
/// number, whether it is a function or a `lambda` (roadmap 3.20.18).
#[test]
fn a_function_of_too_many_values_is_shown_the_array_form() {
    let program = r"
from optimize import curve_fit


def seven(
    x: Array[f64, 1], a: f64, b: f64, c: f64, d: f64, e: f64, g: f64, h: f64
) -> Array[f64, 1]:
    return a * x + b


def main() -> Raises[None, RuntimeError]:
    x = Array([1.0, 2.0])
    curve_fit(seven, x, x)
    curve_fit(lambda x, a, b, c, d, e, g, h: a * x, x, x)
";
    let note = "`f` takes a function of 2 to 7 values, found one of 8; pass more numbers to it as \
                one array, `Callable[[Array[f64, 1], Array[f64, 1]], Array[f64, 1]]`";
    assert_eq!(
        check_one(program),
        format!(
            "\
error: no overload of `curve_fit` takes these arguments
  --> main.byn:12:5
   |
12 |     curve_fit(seven, x, x)
   |     ^^^^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: {note}

error: no overload of `curve_fit` takes these arguments
  --> main.byn:13:5
   |
13 |     curve_fit(lambda x, a, b, c, d, e, g, h: a * x, x, x)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: {note}"
        )
    );
}

/// A statistic of `permutation_test` that takes three samples one by one is told to take them in a
/// list, as the overload for any number does (roadmap 1.14.85).
#[test]
fn a_statistic_of_three_samples_is_told_of_the_list() {
    let program = "\
from stats import permutation_test


def gap(a: Array[f64, 1], b: Array[f64, 1], c: Array[f64, 1]) -> f64:
    return a.mean() - b.mean() + c.mean()


def main() -> Raises[None, ValueError]:
    permutation_test([Array([1.0]), Array([2.0]), Array([3.0])], gap)
";
    assert_eq!(
        check_one(program),
        "\
error: no overload of `permutation_test` takes these arguments
 --> main.byn:9:5
  |
9 |     permutation_test([Array([1.0]), Array([2.0]), Array([3.0])], gap)
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
  = note: `statistic` takes a function of 1 to 2 values, found one of 3; let it take more in one list, \
            `Callable[[list[Array[f64, 1]]], f64]`"
    );
}

/// A model of `curve_fit` with one parameter takes its guess and its bounds as numbers. Given in a
/// list or an array, as most `SciPy` scripts write them, the note shows the number to write, not
/// that the model should take an array (roadmap 3.20.18). A number that would be refused without
/// the list too is not shown.
#[test]
fn a_guess_in_an_array_for_one_parameter_is_shown_the_number() {
    let program = r"
from optimize import curve_fit


def line(x: Array[f64, 1], a: f64) -> Array[f64, 1]:
    return a * x


def main() -> Raises[None, RuntimeError | ValueError]:
    x = Array([1.0, 2.0])
    guess = Array([1.5])
    curve_fit(line, x, x, p0=[1.5])
    curve_fit(line, x, x, p0=Array([1.5]))
    curve_fit(line, x, x, p0=guess)
    curve_fit(line, x, x, p0=1.5, bounds=([0.0], [5]))
    whole = 2
    curve_fit(line, x, x, p0=[whole])
";
    let output = check_one(program);
    let notes: Vec<&str> = output
        .lines()
        .filter_map(|line| line.trim().strip_prefix("= note: "))
        .collect();
    assert_eq!(
        notes,
        [
            "with the other arguments, `p0` takes `f64 | None`, found `list[f64]`; write `1.5`",
            "with the other arguments, `p0` takes `f64 | None`, found `Array[f64, 1]`; write `1.5`",
            "with the other arguments, `p0` takes `f64 | None`, found `Array[f64, 1]`",
            "`bounds` takes `tuple[Array[f64, 1], Array[f64, 1]]` or `tuple[f64, f64]`, found \
             `tuple[list[f64], list[i64]]`; write `(0.0, 5)`",
            "`p0` takes `Array[f64, 1]` or `f64 | None` or `Array[f64, 1] | None` or 1 more, found \
             `list[i64]`",
        ],
        "{output}"
    );
}
