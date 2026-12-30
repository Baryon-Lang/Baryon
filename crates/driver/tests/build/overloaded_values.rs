//! A library function with several versions, passed to a function of the program where a `Callable`
//! takes fewer parameters than the version has, built and run (the decision 0067 amendment of
//! 2026-12-25, roadmap 1.7.159).

use super::examples::prints;

/// Passes, as programs for 0.5.0 do, the six functions of 0.5.0 that have gained a version since.
const SIX_FUNCTIONS: &str = r#"from byplot import Figure, subplots
from fft import fft, ifft
from integrate import trapezoid
from interpolate import interpn, splev, splrep


def transformed(
    f: Callable[[Array[complex128, 1]], Array[complex128, 1]], x: Array[complex128, 1]
) -> Array[complex128, 1]:
    return f(x)


def area(rule: Callable[[Array[f64, 1]], f64], y: Array[f64, 1]) -> f64:
    return rule(y)


def area_over(
    rule: Callable[[Array[f64, 1], Array[f64, 1] | None], f64], y: Array[f64, 1], x: Array[f64, 1]
) -> f64:
    return rule(y, x)


def on_curve(
    f: Callable[[f64, tuple[Array[f64, 1], Array[f64, 1], int]], f64], x: f64,
    curve: tuple[Array[f64, 1], Array[f64, 1], int],
) -> f64:
    return f(x, curve)


def on_grid(
    f: Callable[[tuple[Array[f64, 1], Array[f64, 1]], Array[f64, 2], tuple[f64, f64]], f64],
    axes: tuple[Array[f64, 1], Array[f64, 1]], values: Array[f64, 2],
) -> f64:
    return f(axes, values, (0.5, 0.25))


def drawn(new: Callable[[int, int], Figure]) -> Figure:
    return new(1, 2)


def main() -> Raises[None, OSError | ValueError]:
    x = Array([1.0 + 0.0j, 2.0 + 0.0j, 3.0 + 0.0j, 4.0 + 0.0j])
    print(transformed(fft, x), transformed(ifft, x))
    y = Array([1.0, 2.0, 4.0])
    print(area(trapezoid, y), area_over(trapezoid, y, Array([0.0, 2.0, 3.0])))
    at = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    print(on_curve(splev, 2.0, splrep(at, at * at)))
    axes = (Array([0.0, 1.0]), Array([0.0, 1.0]))
    print(on_grid(interpn, axes, Array([[0.0, 1.0], [2.0, 3.0]])))
    fig = drawn(subplots)
    fig.savefig("two.svg")
"#;

/// The six build as they did with 0.5.0, whose output this is: each call through the `Callable`
/// passes the defaults of the parameters it leaves out.
#[test]
fn functions_that_gained_a_version_still_fit() {
    prints(
        "overloaded-values",
        SIX_FUNCTIONS,
        "\
[10.+0.j -2.+2.j -2.+0.j -2.-2.j] [ 2.5+0.j  -0.5-0.5j -0.5+0.j  -0.5+0.5j]
4.5 6.0
4.0
1.25
",
    )
    .unwrap();
}
