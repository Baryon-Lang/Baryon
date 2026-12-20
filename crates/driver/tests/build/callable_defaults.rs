//! A `Callable` parameter with a default, a named module-level function (the decision 0026
//! amendment of 2026-12-20, card 200, roadmap 1.7.36), built and run: leaving the argument out
//! passes that function, as if the call had written it, and a call that names another function,
//! by position or by keyword, passes that one. Before, lowering refused the call that left the
//! argument out.

use super::examples::prints;

/// A centroid with a default function, as Photutils' `centroid_sources` has `centroid_com`,
/// called with the default, by position and by keyword.
const DEFAULT_FUNCTIONS: &str = "\
def com(data: Array[f64, 1], mask: Array[bool, 1] | None) -> f64:
    return data.sum()


def first(data: Array[f64, 1], mask: Array[bool, 1] | None) -> f64:
    return data[0]


Centroid = Callable[[Array[f64, 1], Array[bool, 1] | None], f64]


def centroid(data: Array[f64, 1], func: Centroid = com) -> f64:
    return func(data, None)


def main():
    a = Array([1.0, 2.0, 3.0])
    print(centroid(a), centroid(a, first), centroid(a, func=first))
";

#[test]
fn a_callable_parameter_passes_its_default_function() {
    prints("callable_defaults", DEFAULT_FUNCTIONS, "6.0 1.0 1.0\n").unwrap();
}

/// Functions whose parameters past a `Callable`'s all have defaults, passed where that
/// `Callable` is expected, through a default and as arguments (card 201): a call through the
/// `Callable` passes the defaults it leaves out, an optional, a number and a text the call owns
/// and drops.
const SHORTER_CALLABLES: &str = "\
def com(data: Array[f64, 1], mask: Array[bool, 1] | None = None, scale: f64 = 2.0) -> f64:
    if mask is not None:
        return 0.0
    return data.sum() * scale


def first(data: Array[f64, 1], label: str = \"ab\".copy()) -> f64:
    return data[0] + f64(len(label))


def centroid(data: Array[f64, 1], func: Callable[[Array[f64, 1]], f64] = com) -> f64:
    return func(data)


def main():
    a = Array([1.0, 2.0, 3.0])
    print(centroid(a), centroid(a, first), centroid(a, func=com))
";

#[test]
fn a_function_with_defaulted_extras_fits_a_shorter_callable() {
    prints("shorter_callables", SHORTER_CALLABLES, "12.0 3.0 12.0\n").unwrap();
}
