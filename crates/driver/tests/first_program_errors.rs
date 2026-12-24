//! The notes under the type errors of a first program written as Python or `NumPy` would have it:
//! each shows the line that works, with the program's own names in it (roadmap 1.7.90).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. The
/// program's first newline is dropped.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text.strip_prefix('\n').unwrap_or(text)) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The notes of the errors in `text`, in order.
fn notes(text: &str) -> Vec<String> {
    check_one(text)
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("= note: "))
        .map(str::to_owned)
        .collect()
}

/// Every unhandled error of a function names the one `Raises` that lets them all pass on.
#[test]
fn unhandled_errors_share_one_signature() {
    let program = r#"
def main():
    text = open("n.txt").read()
    print(int(text))
"#;
    let whole = "or let it pass on by declaring `-> Raises[None, OSError | ValueError]`";
    assert_eq!(
        notes(program),
        [
            format!("catch it with `try:` and `except OSError:`, {whole}"),
            format!("catch it with `try:` and `except OSError:`, {whole}"),
            format!("catch it with `try:` and `except ValueError:`, {whole}"),
        ]
    );
}

/// An error type the file has not imported is imported first; one it has imported is not.
#[test]
fn an_error_type_of_another_module_is_imported_first() {
    let program = r"
import linalg


def main():
    print(linalg.inv(Array([[1.0]])))
";
    let advice = "catch it with `try:` and `except LinAlgError:`, or let it pass on by declaring \
                  `-> Raises[None, LinAlgError]`";
    assert_eq!(
        notes(program),
        [format!(
            "import `LinAlgError` from the module that raises it, then {advice}"
        )]
    );
    let imported = program.replace(
        "import linalg",
        "import linalg\nfrom linalg import LinAlgError",
    );
    assert_eq!(notes(&imported), [advice]);
}

/// A list where an array is needed, a whole number stored among floats, and text joined to a
/// number each show the conversion.
#[test]
fn a_value_of_the_wrong_type_shows_its_conversion() {
    let program = r#"
def total(values: Array[f64, 1]) -> f64:
    return values.sum()


def main():
    readings = [1.0, 2.0]
    print(total(readings))
    print(total([1, 2]))
    grid = Array.zeros(3)
    counts = Array([1, 2])
    grid[0] = counts[0]
    print("n = " + 5)
    print(readings * 2.0)
"#;
    assert_eq!(
        notes(program),
        [
            "an array is made from a list: `Array(readings)`",
            "an array is made from a list: `Array([1, 2]).astype(f64)`",
            "convert it: `f64(counts[0])`",
            "write the number inside an f-string: `f\"n = {n}\"`",
            "arithmetic on every element is an array's: make one from the list, `Array(values)`",
        ]
    );
}

/// Calls of the library's functions that lack one conversion show it, also where the function has
/// overloads, which were listed instead, or takes a function: whole degrees of freedom, a list as
/// the first guess, and a function that can fail (roadmap 1.7.139).
#[test]
fn a_library_call_shows_the_conversion_it_lacks() {
    let program = r#"
from optimize import brentq, fsolve, minimize
from special import factorial
from stats import chi2


def shifted(x: f64) -> Raises[f64, ValueError]:
    if x < 0.0:
        raise ValueError("negative")
    return x - 1.0


def square(x: Array[f64, 1]) -> Array[f64, 1]:
    return x * x - 2.0


def total(x: Array[f64, 1]) -> f64:
    return (x * x).sum()


def main() -> Raises[None, ValueError | RuntimeError]:
    dof = 17
    points = Array([1.0, 2.0])
    print(chi2.sf(12.0, dof))
    print(chi2.sf(points, len(points) - 1))
    print(chi2.pdf(dof, df=dof))
    print(fsolve(square, [1.0]))
    print(minimize(total, [1, 2], method="BFGS"))
    print(brentq(shifted, 0.0, 2.0))
    print(factorial(points))
    whole = Array([1, 2])
    print(chi2.sf(whole, 3.0))
    print(total(whole))
    print(total(whole * 2 + 1))
"#;
    assert_eq!(
        notes(program),
        [
            "convert it: `f64(dof)`",
            "convert it: `f64(len(points) - 1)`",
            "convert it: `f64(dof)`",
            "an array is made from a list: `Array([1.0])`",
            "an array is made from a list: `Array([1, 2]).astype(f64)`",
            "`shifted` can fail, and this call has no way to pass its error on: catch \
             `ValueError` inside `shifted` and return a value there, such as `nan` for an `f64`",
            "this takes one number at a time: `Array([f(x) for x in points])`, with the function's \
             name for `f`",
            "convert it: `whole.astype(f64)`",
            "convert it: `whole.astype(f64)`",
            "convert it: `(whole * 2 + 1).astype(f64)`",
        ]
    );
}

/// A shape written as two arguments and a row read as `NumPy` reads it show the form that works.
#[test]
fn a_grid_shows_its_shape_and_its_rows() {
    let program = r"
def main():
    wrong = Array.zeros(20, 30)
    grid = Array.zeros((20, 30))
    row = 4
    print(grid[row])
";
    let expected = r"
error: `Array.zeros` takes the shape as one tuple
 --> main.byn:2:29
  |
2 |     wrong = Array.zeros(20, 30)
  |                             ^^ a second length
  = note: write `Array.zeros((20, 30))`

error: `Array[f64, 2]` takes 2 indices, found 1
 --> main.byn:5:11
  |
5 |     print(grid[row])
  |           ^^^^^^^^^ one index per dimension
  = note: take a row or column with a slice: `grid[row, :]`";
    assert_eq!(check_one(program), expected.trim_start());
}

/// A call that no overload of a long list takes says what is wrong with it, and lists no
/// signatures: the note was 8,000 characters. Two plain numbers fit the form that takes `unit=`.
#[test]
fn a_call_of_many_overloads_names_what_it_lacks() {
    let program = r"
from astrobaryon.coordinates import SkyCoord


def main():
    print(SkyCoord(ra=10.68, dec=41.27))
";
    let expected = r"
error: no overload of `SkyCoord` takes these arguments
 --> main.byn:5:11
  |
5 |     print(SkyCoord(ra=10.68, dec=41.27))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
  = note: with these arguments it also needs `unit`";
    assert_eq!(check_one(program), expected.trim_start());
}

/// A keyword no overload has is named, with those there are.
#[test]
fn a_call_of_many_overloads_names_the_unknown_keyword() {
    let program = r#"
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord


def main():
    print(SkyCoord(ra=10.0 * u.deg, dec=41.0 * u.deg, colour="red"))
"#;
    let found = notes(program);
    assert_eq!(found.len(), 1);
    assert!(
        found[0].starts_with("there is no parameter `colour`; the parameters are `ra`, `dec`,"),
        "{}",
        found[0]
    );
}

/// A parameter without a type is offered the type of its default.
#[test]
fn an_untyped_parameter_is_offered_its_defaults_type() {
    let program = r#"
def show(verbose=False, name="a", count=3, scale=1.5):
    print(verbose, name, count, scale)
"#;
    assert_eq!(
        notes(program),
        [
            "every parameter's type is written: `verbose: bool`",
            "every parameter's type is written: `name: str`",
            "every parameter's type is written: `count: int`",
            "every parameter's type is written: `scale: f64`",
        ]
    );
}

/// A failed import is one error: nothing is said of what is read from it.
#[test]
fn a_failed_import_is_reported_alone() {
    let program = r#"
from missing import load


def main():
    table = load("stars.csv")
    print(table["mag"])
"#;
    assert_eq!(check_one(program).matches("error:").count(), 1);
}

/// A new column, `fig, ax`, `except Exception` and a list at the top of a module each show how
/// the same is done here.
#[test]
fn a_python_habit_shows_how_it_is_done_here() {
    let program = r#"
import byplot as plt


class Row(Struct):
    flux: f64


def main() -> Raises[None, OSError | ValueError]:
    table: DataFrame[Row] = DataFrame.read_csv("a.csv")
    table["snr"] = table["flux"] / 2.0
    fig, ax = plt.subplots()
    try:
        print(int("1"))
    except Exception:
        print("no")
"#;
    assert_eq!(
        notes(program),
        [
            "its columns are `flux`",
            "a new column makes a new frame: `with_snr = table.assign(snr=...)`",
            "a figure owns its axes: for one set write `ax = plt.axes()`, and for a grid `fig = plt.subplots(2, 2)`, then `fig.axes[0].plot(x, y)`",
            "it is a base of a class, not a type; after `except`, name each error the block can raise: `except (OSError, ValueError):`",
        ]
    );
    let listed = notes("NAMES = [\"a\"]\n");
    assert_eq!(
        listed.last().map(String::as_str),
        Some("make `NAMES` in the function that uses it, or pass it in")
    );
}

/// An argument whose place is another one's in `AstroPy` or matplotlib is given by name alone, so a
/// moved program cannot set the wrong one in silence (roadmap 4.2.19.28).
#[test]
fn arguments_with_another_place_in_astropy_are_named() {
    let program = r#"
import byplot as plt
from astrobaryon.convolution import convolve_fft


def main() -> Raises[None, ValueError | IndexError]:
    x = Array([1.0, 2.0, 3.0])
    smooth = convolve_fft(x, x, "fill", 0.0, "interpolate", True, 1e-8, False, None, True, False)
    ax = plt.axes()
    ax.errorbar(x, x, x, x, "o", "red")
"#;
    let report = check_one(program);
    assert_eq!(report.matches("error:").count(), 2, "{report}");
    assert!(report.contains("give the arguments by name"), "{report}");
}

/// matplotlib's `top = ax.twiny()` cannot be, since a value has one owner, so the error writes the
/// form Baryon has, for `twinx` too, and the axes cannot be used once they are attached
/// (decision 0046).
#[test]
fn matplotlibs_twin_axes_show_how_to_attach_them() {
    let program = r"
import byplot as plt


def main():
    ax = plt.axes()
    top = ax.twiny()
    right = ax.twinx()
";
    assert_eq!(
        notes(program),
        [
            "draw the second axes, then attach them: `top = plt.axes()`, `top.plot(x, y)`, then `ax.twiny(top)`",
            "draw the second axes, then attach them: `right = plt.axes()`, `right.plot(x, y)`, then `ax.twinx(right)`",
        ]
    );
    let late = r#"
import byplot as plt


def main():
    ax = plt.axes()
    top = plt.axes()
    ax.twiny(top)
    top.set_xlabel("late")
"#;
    assert_eq!(notes(late), ["to keep both, move a copy: `top.copy()`"]);
}
