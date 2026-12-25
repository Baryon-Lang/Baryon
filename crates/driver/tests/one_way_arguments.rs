//! Parameters that a call may pass only by position, before `/`, or only by name, after `*`, end to
//! end: programs go through every stage up to the type checker, and the diagnostics are compared
//! in full (issue #2707). That the calls Python takes run is tested in `build/one_way_arguments.rs`.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean. The program's first newline, which only lets a test start
/// it on its own line, is dropped.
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

/// A function's and a method's argument passed the way its definition rules out.
#[test]
fn calls_pass_each_argument_the_way_the_definition_says() {
    let program = r"
class Car(Struct):
    x: int

    def moved(self, by: int, /, *, twice: bool) -> int:
        return self.x + by


def less(a: int, /, b: int) -> int:
    return a - b


def main():
    print(less(a=5, b=2), less(b=2, a=5))
    print(Car(1).moved(2, True))
    print(Car(1).moved(by=2, twice=True))
";
    assert_eq!(
        check_one(program),
        r"error: `a` of `less` is passed by position only
  --> main.byn:13:16
   |
13 |     print(less(a=5, b=2), less(b=2, a=5))
   |                ^ passed by name
   = note: it stands before `/` in the definition: write the value alone, in its place among the arguments

error: `a` of `less` is passed by position only
  --> main.byn:13:37
   |
13 |     print(less(a=5, b=2), less(b=2, a=5))
   |                                     ^ passed by name
   = note: it stands before `/` in the definition: write the value alone, in its place among the arguments

error: `twice` of `moved` is passed by name only
  --> main.byn:14:27
   |
14 |     print(Car(1).moved(2, True))
   |                           ^^^^ passed by position
   = note: `twice` stands after `*` in the definition: if you mean it, write `Car(1).moved(2, twice=True)`

error: `by` of `moved` is passed by position only
  --> main.byn:15:24
   |
15 |     print(Car(1).moved(by=2, twice=True))
   |                        ^^ passed by name
   = note: it stands before `/` in the definition: write the value alone, in its place among the arguments"
    );
}

/// A trait's method implemented by one that refuses calls the trait's takes. One that takes more
/// is right.
#[test]
fn a_trait_method_takes_every_call_of_the_trait() {
    let program = r"
class Mover(Protocol):
    def move(self, by: int, fast: bool) -> int: ...

    def stop(self, after: int) -> int: ...

    def turn(self, *, by: int) -> int: ...


class Car(Struct, Mover):
    x: int

    def move(self, by: int, *, fast: bool) -> int:
        return self.x + by

    def stop(self, after: int, /) -> int:
        return self.x + after

    def turn(self, by: int) -> int:
        return self.x - by


def main():
    print(Car(1).move(2, fast=True))
";
    assert_eq!(
        check_one(program),
        r"error: `Car.move` does not take every call of `move` in the trait `Mover`
  --> main.byn:9:19
   |
 9 | class Car(Struct, Mover):
   |                   ^^^^^ the trait is named here
  ::: main.byn:12:9
   |
12 |     def move(self, by: int, *, fast: bool) -> int:
   |         ---- defined here
   = note: it takes `fast` by name only: write `*` in the trait's method too

error: `Car.stop` does not take every call of `stop` in the trait `Mover`
  --> main.byn:9:19
   |
 9 | class Car(Struct, Mover):
   |                   ^^^^^ the trait is named here
  ::: main.byn:15:9
   |
15 |     def stop(self, after: int, /) -> int:
   |         ---- defined here
   = note: it takes `after` by position only: write `/` in the trait's method too"
    );
}

/// A function kept as a value cannot be given its parameters after `*`.
#[test]
fn a_value_is_never_given_an_argument_by_name() {
    let program = r"
def less(a: int, *, b: int = 1) -> int:
    return a - b


def needs(a: int, *, b: int) -> int:
    return a - b


def two(g: Callable[[int, int], int]) -> int:
    return g(5, 2)


def main():
    print(two(less))
    g = less
    print(g(5, 2))
    h = needs
";
    assert_eq!(
        check_one(program),
        r"error: `g` has type `Callable[[i64, i64], i64]`, found `Callable[[i64, i64], i64]`
  --> main.byn:14:15
   |
14 |     print(two(less))
   |               ^^^^ type `Callable[[i64, i64], i64]`
   = note: `less` takes 1 of its parameters by name only, which a call of a value cannot give

error: `g` takes 1 argument, found 2
  --> main.byn:16:11
   |
16 |     print(g(5, 2))
   |           ^^^^^^^ too many arguments

error: `needs` needs `b` by name, so it cannot be used as a value
  --> main.byn:17:9
   |
17 |     h = needs
   |         ^^^^^ a function, not called
   = note: a call of a value passes every argument by position; use a function without `*` that calls this one"
    );
}

/// The error for arguments past a `*` repeats the call with their names put in, before the
/// parentheses written around a value.
#[test]
fn the_error_shows_the_call_with_its_names() {
    let program = r#"
def f(*, x: f64, ddof: i64 = 0, alt: str = "") -> f64:
    return x


def main() -> None:
    print(f((1.0), ((0)), ("s")))
    print(f( 1.0, ( 0 ), alt="s"))
    print(f((1.0 + 2.0) * 3.0, (0 + 1) * 2))
"#;
    assert_eq!(
        check_one(program),
        r#"error: `x`, `ddof` and `alt` of `f` are passed by name only
 --> main.byn:6:14
  |
6 |     print(f((1.0), ((0)), ("s")))
  |              ^^^ passed by position
  = note: `x`, `ddof` and `alt` stand after `*` in the definition: if you mean them, write `f(x=(1.0), ddof=((0)), alt=("s"))`

error: `x` and `ddof` of `f` are passed by name only
 --> main.byn:7:14
  |
7 |     print(f( 1.0, ( 0 ), alt="s"))
  |              ^^^ passed by position
  = note: `x` and `ddof` stand after `*` in the definition: if you mean them, write `f( x=1.0, ddof=( 0 ), alt="s")`

error: `x` and `ddof` of `f` are passed by name only
 --> main.byn:8:13
  |
8 |     print(f((1.0 + 2.0) * 3.0, (0 + 1) * 2))
  |             ^^^^^^^^^^^^^^^^^ passed by position
  = note: `x` and `ddof` stand after `*` in the definition: if you mean them, write `f(x=(1.0 + 2.0) * 3.0, ddof=(0 + 1) * 2)`"#
    );
}

/// `SciPy`, ccdproc and Python have an argument that these ten library functions leave out, so the
/// ones after it are by name only (decision 0123). The calls of the last eight were accepted and
/// set another argument than the original's; `sem` and `describe`, which were the first two, have
/// their `axis` now, and `trim_mean` and `linregress` stand for them.
#[test]
fn library_functions_take_what_follows_a_left_out_argument_by_name() {
    let program = r#"
from ccdproc import cosmicray_lacosmic
from integrate import IntegrationError, cumulative_trapezoid, quad
from interpolate import RBFInterpolator, bisplrep, splprep
from linalg import LinAlgError
import lzma
import signal
import stats


def area(x: f64) -> f64:
    return x * x


def spectrum(a: Array[f64, 1], z: Array[complex128, 2]) -> Raises[None, OSError]:
    print(stats.trim_mean(a, 0.1, 0, "omit"), stats.linregress(a, a, "less", (0), "omit").slope)
    print(cumulative_trapezoid(a, None, 1.0, 0.0))
    print(signal.istft(z, 1.0, "hann", None, None, None, False)[1])
    print(lzma.compress(Array.zeros(9, u8), 1))


def surface(places: Array[f64, 2], levels: Array[f64, 1]) -> Raises[None, LinAlgError]:
    rbf = RBFInterpolator(places, levels, 5)
    curve = splprep([levels.copy(), levels.copy()], None, None, None, None, 3, 0, None, None, 9)
    x, y, z = levels.copy(), levels.copy(), levels.copy()
    fit = bisplrep(x, y, z, None, None, None, None, None, 3, 3, 0, None, 1e-16, None, None, 9, 9)


def rays(frame: Array[f64, 2]) -> Raises[None, IntegrationError | ValueError]:
    print(quad(area, 0.0, 1.0, (), 1))
    clean, hit = cosmicray_lacosmic(frame, 4.5, 0.3, 5.0, 1.0, 6.5, 65535.0, 2)
    print(cosmicray_lacosmic(
        frame, 4.5, 0.3, 5.0, 1.0, 6.5, 65535.0, 2, False, "median")[0])
"#;
    assert_eq!(
        check_one(program),
        r#"error: `nan_policy` of `stats.trim_mean` is passed by name only
  --> main.byn:15:38
   |
15 |     print(stats.trim_mean(a, 0.1, 0, "omit"), stats.linregress(a, a, "less", (0), "omit").slope)
   |                                      ^^^^^^ passed by position
   = note: `nan_policy` stands after `*` in the definition: if you mean it, write `stats.trim_mean(a, 0.1, 0, nan_policy="omit")`

error: `axis` and `nan_policy` of `stats.linregress` are passed by name only
  --> main.byn:15:79
   |
15 |     print(stats.trim_mean(a, 0.1, 0, "omit"), stats.linregress(a, a, "less", (0), "omit").slope)
   |                                                                               ^ passed by position
   = note: `axis` and `nan_policy` stand after `*` in the definition: if you mean them, write `stats.linregress(a, a, "less", axis=(0), nan_policy="omit")`

error: `initial` of `cumulative_trapezoid` is passed by name only
  --> main.byn:16:46
   |
16 |     print(cumulative_trapezoid(a, None, 1.0, 0.0))
   |                                              ^^^ passed by position
   = note: `initial` stands after `*` in the definition: if you mean it, write `cumulative_trapezoid(a, None, 1.0, initial=0.0)`

error: no overload of `signal.istft` takes these arguments
  --> main.byn:17:11
   |
17 |     print(signal.istft(z, 1.0, "hann", None, None, None, False)[1])
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: `boundary` stands after `*` in the definition: if you mean it, write `signal.istft(z, 1.0, "hann", None, None, None, boundary=False)`

error: `preset` of `lzma.compress` is passed by name only
  --> main.byn:18:45
   |
18 |     print(lzma.compress(Array.zeros(9, u8), 1))
   |                                             ^ passed by position
   = note: `preset` stands after `*` in the definition: if you mean it, write `lzma.compress(Array.zeros(9, u8), preset=1)`

error: `smoothing` of `RBFInterpolator` is passed by name only
  --> main.byn:22:43
   |
22 |     rbf = RBFInterpolator(places, levels, 5)
   |                                           ^ passed by position
   = note: `smoothing` stands after `*` in the definition: if you mean it, write `RBFInterpolator(places, levels, smoothing=5)`

error: `nest` of `splprep` is passed by name only
  --> main.byn:23:95
   |
23 |     curve = splprep([levels.copy(), levels.copy()], None, None, None, None, 3, 0, None, None, 9)
   |                                                                                               ^ passed by position
   = note: `nest` stands after `*` in the definition: if you mean it, write `splprep([levels.copy(), levels.copy()], None, None, None, None, 3, 0, None, None, nest=9)`

error: no overload of `bisplrep` takes these arguments
  --> main.byn:25:11
   |
25 |     fit = bisplrep(x, y, z, None, None, None, None, None, 3, 3, 0, None, 1e-16, None, None, 9, 9)
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: `nxest` and `nyest` stand after `*` in the definition: if you mean them, write `bisplrep(x, y, z, None, None, None, None, None, 3, 3, 0, None, 1e-16, None, None, nxest=9, nyest=9)`

error: `epsabs` of `quad` is passed by name only
  --> main.byn:29:36
   |
29 |     print(quad(area, 0.0, 1.0, (), 1))
   |                                    ^ passed by position
   = note: `epsabs` stands after `*` in the definition: if you mean it, write `quad(area, 0.0, 1.0, (), epsabs=1)`

error: no overload of `cosmicray_lacosmic` takes these arguments
  --> main.byn:30:18
   |
30 |     clean, hit = cosmicray_lacosmic(frame, 4.5, 0.3, 5.0, 1.0, 6.5, 65535.0, 2)
   |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: `niter` stands after `*` in the definition: if you mean it, write `cosmicray_lacosmic(frame, 4.5, 0.3, 5.0, 1.0, 6.5, 65535.0, niter=2)`

error: no overload of `cosmicray_lacosmic` takes these arguments
  --> main.byn:31:11
   |
31 |     print(cosmicray_lacosmic(
   |           ^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: `niter`, `sepmed` and `cleantype` stand after `*` in the definition: if you mean them, write each name and `=` before its value"#
    );
}

/// The same rule for functions where a value after the left-out argument mostly met an error, if
/// one that did not say why: `SciPy`'s `gaussian_filter` takes `order` and `output` before `mode`,
/// and matplotlib's `LogLocator` takes `base` before `subs`.
#[test]
fn other_functions_with_a_left_out_argument_show_the_call_with_names() {
    let program = r#"
from linalg import LinAlgError
from ndimage import binary_erosion, gaussian_filter, maximum_filter, zoom
from optimize import newton
from photutils.background import ModeEstimatorBackground
import signal
import stats
from ticker import LogLocator


def cube(x: f64) -> f64:
    return x ** 3.0 - 2.0


def filters(image: Array[f64, 2], near: Array[bool, 2]) -> Raises[None, RuntimeError | ValueError]:
    print(gaussian_filter(image, 2.0, 0, "nearest"))
    print(maximum_filter(image, near))
    print(maximum_filter(image, 3, "constant", 0.0))
    print(binary_erosion(near, near, 1, near, 1))
    print(zoom(image, 2.0, 1))


def lines(a: Array[f64, 1]) -> Raises[None, LinAlgError | RuntimeError]:
    print(stats.gmean(a, 0, a), stats.wilcoxon(a, "pratt").pvalue)
    print(signal.welch(a, 1.0, "hann", 8, 4, 8, "constant", True, "density", "median")[1])
    print(newton(cube, 1.0, ()))
    print(Array.polyfit(a, a, 1, 0.1, a))
    print(LogLocator([1.0], 9).tick_values(1.0, 1e3))
    print(ModeEstimatorBackground(None, 2.5, 1.5).median_factor)
"#;
    assert_eq!(
        check_one(program),
        r#"error: no overload of `gaussian_filter` takes these arguments
  --> main.byn:15:11
   |
15 |     print(gaussian_filter(image, 2.0, 0, "nearest"))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: `mode` stands after `*` in the definition: if you mean it, write `gaussian_filter(image, 2.0, 0, mode="nearest")`

error: no overload of `maximum_filter` takes these arguments
  --> main.byn:16:11
   |
16 |     print(maximum_filter(image, near))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: `footprint` stands after `*` in the definition: if you mean it, write `maximum_filter(image, footprint=near)`

error: no overload of `maximum_filter` takes these arguments
  --> main.byn:17:11
   |
17 |     print(maximum_filter(image, 3, "constant", 0.0))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: `mode` and `cval` stand after `*` in the definition: if you mean them, write `maximum_filter(image, 3, mode="constant", cval=0.0)`

error: no overload of `binary_erosion` takes these arguments
  --> main.byn:18:11
   |
18 |     print(binary_erosion(near, near, 1, near, 1))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: `border_value` stands after `*` in the definition: if you mean it, write `binary_erosion(near, near, 1, near, border_value=1)`

error: no overload of `zoom` takes these arguments
  --> main.byn:19:11
   |
19 |     print(zoom(image, 2.0, 1))
   |           ^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: `order` stands after `*` in the definition: if you mean it, write `zoom(image, 2.0, order=1)`

error: `weights` of `stats.gmean` is passed by name only
  --> main.byn:23:29
   |
23 |     print(stats.gmean(a, 0, a), stats.wilcoxon(a, "pratt").pvalue)
   |                             ^ passed by position
   = note: `weights` stands after `*` in the definition: if you mean it, write `stats.gmean(a, 0, weights=a)`

error: no overload of `stats.wilcoxon` takes these arguments
  --> main.byn:23:33
   |
23 |     print(stats.gmean(a, 0, a), stats.wilcoxon(a, "pratt").pvalue)
   |                                 ^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: `zero_method` stands after `*` in the definition: if you mean it, write `stats.wilcoxon(a, zero_method="pratt")`

error: no overload of `signal.welch` takes these arguments
  --> main.byn:24:11
   |
24 |     print(signal.welch(a, 1.0, "hann", 8, 4, 8, "constant", True, "density", "median")[1])
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: `average` stands after `*` in the definition: if you mean it, write `signal.welch(a, 1.0, "hann", 8, 4, 8, "constant", True, "density", average="median")`

error: no overload of `newton` takes these arguments
  --> main.byn:25:11
   |
25 |     print(newton(cube, 1.0, ()))
   |           ^^^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: `args` stands after `*` in the definition: if you mean it, write `newton(cube, 1.0, args=())`

error: `w` of `Array.polyfit` is passed by name only
  --> main.byn:26:39
   |
26 |     print(Array.polyfit(a, a, 1, 0.1, a))
   |                                       ^ passed by position
   = note: `w` stands after `*` in the definition: if you mean it, write `Array.polyfit(a, a, 1, 0.1, w=a)`

error: `subs` and `numticks` of `LogLocator` are passed by name only
  --> main.byn:27:22
   |
27 |     print(LogLocator([1.0], 9).tick_values(1.0, 1e3))
   |                      ^^^^^ passed by position
   = note: `subs` and `numticks` stand after `*` in the definition: if you mean them, write `LogLocator(subs=[1.0], numticks=9)`

error: no overload of `ModeEstimatorBackground` takes these arguments
  --> main.byn:28:11
   |
28 |     print(ModeEstimatorBackground(None, 2.5, 1.5).median_factor)
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: `sigma_clip`, `median_factor` and `mean_factor` stand after `*` in the definition: if you mean them, write `ModeEstimatorBackground(sigma_clip=None, median_factor=2.5, mean_factor=1.5)`"#
    );
}

/// `SciPy`'s own order has an argument that the library leaves out: `shapiro(x, axis, nan_policy, keepdims)` and
/// `map_coordinates(input, coordinates, output, order)`. No value can be matched with its name
/// then, so the note lists the names; it was a list of every definition, or missing.
#[test]
fn a_call_in_the_order_of_scipy_is_told_the_names() {
    let program = r#"
import ndimage
import signal
import stats


def one(x: f64, *, scale: f64 = 1.0) -> f64:
    return x * scale


def none(*, x: f64) -> f64:
    return x


def look(a: Array[f64, 1], image: Array[f64, 2]) -> Raises[None, RuntimeError]:
    print(stats.shapiro(a, 0, "omit", True))
    print(ndimage.map_coordinates(image, image, None, 3))
    print(signal.sosfiltfilt(image, a, -1, "odd", 3))
    print(one(1.0, 2.0, 3.0), none(1.0, 2.0))
"#;
    assert_eq!(
        check_one(program),
        r#"error: `stats.shapiro` takes 3 arguments, found 4
  --> main.byn:15:11
   |
15 |     print(stats.shapiro(a, 0, "omit", True))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ too many arguments
   = note: it takes one value by position, and any other by name: `axis=` and `nan_policy=`

error: no overload of `ndimage.map_coordinates` takes these arguments
  --> main.byn:16:11
   |
16 |     print(ndimage.map_coordinates(image, image, None, 3))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: it takes 2 values by position, and any other by name: `order=`, `mode=`, `cval=` and `prefilter=`

error: `signal.sosfiltfilt` takes 4 arguments, found 5
  --> main.byn:17:11
   |
17 |     print(signal.sosfiltfilt(image, a, -1, "odd", 3))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ too many arguments
   = note: it takes 2 values by position, and any other by name: `padtype=` and `padlen=`

error: `one` takes 2 arguments, found 3
  --> main.byn:18:11
   |
18 |     print(one(1.0, 2.0, 3.0), none(1.0, 2.0))
   |           ^^^^^^^^^^^^^^^^^^ too many arguments
   = note: it takes one value by position, and any other by name: `scale=`

error: `none` takes 1 argument, found 2
  --> main.byn:18:31
   |
18 |     print(one(1.0, 2.0, 3.0), none(1.0, 2.0))
   |                               ^^^^^^^^^^^^^^ too many arguments
   = note: it takes every value by name: `x=`"#
    );
}

/// matplotlib colors every marker alike with `c="crimson"` too, where `c` is an array here. The
/// note named the types of `c` and not the argument to use.
#[test]
fn one_color_given_as_c_is_told_color() {
    let program = r#"
import byplot as plt


def main() -> Raises[None, OSError]:
    t = Array([1.0, 2.0])
    ax = plt.axes()
    ax.scatter(t, t, c="crimson")
    ax.scatter(t, t, s=9.0, color="crimson")
    ax.scatter(t, t, c=t)
"#;
    assert_eq!(
        check_one(program),
        r#"error: no overload of `scatter` takes these arguments
 --> main.byn:7:5
  |
7 |     ax.scatter(t, t, c="crimson")
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
  = note: `c` takes an array of values; for one color, write `color="crimson"`"#
    );
}

/// A program's own `c` may be anything, so the note about colors is for an array alone.
#[test]
fn a_text_given_as_another_c_is_not_told_color() {
    let program = r#"
class Shelf(Struct):
    size: int

    def put(self, x: int, *, c: int) -> int:
        return x + c

    def put(self, x: int, *, color: str) -> int:
        return x + len(color)


def main() -> None:
    print(Shelf(3).put(1, c="red"))
"#;
    assert_eq!(
        check_one(program),
        r#"error: no overload of `put` takes these arguments
  --> main.byn:12:11
   |
12 |     print(Shelf(3).put(1, c="red"))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: the overloads are `def put(self, x: int, *, c: int) -> int`, `def put(self, x: int, *, color: str) -> int`"#
    );
}
