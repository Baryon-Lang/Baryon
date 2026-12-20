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
