//! Slices, rows and reshapes passed to `InOut` parameters, with and without a copy (roadmap
//! 1.9.2261), built and run. The unit tests of `monomorphize::lend_views` check which are copied.

use super::class_aliases::valgrind;
use super::examples::prints;
use super::{baryon_build, package, program_command, stderr};

/// Every kind of view, each given to a function that writes elements, passes the view on, takes a
/// part of it, gives it a new array, raises, calls itself through another, runs a `prange` loop or
/// is generic. The lines are those printed when every view was copied.
#[test]
fn every_kind_of_view_is_changed_in_place() {
    prints(
        "lent-views-kinds",
        include_str!("../fixtures/lent_views/kinds.byn"),
        include_str!("../fixtures/lent_views/kinds.expected"),
    )
    .unwrap();
}

/// A function that raises after changing part of its view leaves what it had written, lent or
/// copied, as it does with a whole array: in ranges, rows, blocks, columns and reshapes, through a
/// second function, and in the iterations of a `prange` loop. The lines are those printed when
/// every view was copied.
#[test]
fn an_error_keeps_what_was_written() {
    prints(
        "lent-views-raises",
        include_str!("../fixtures/lent_views/raises.byn"),
        include_str!("../fixtures/lent_views/raises.expected"),
    )
    .unwrap();
}

/// A function that may give its parameter a new array, itself or two calls further on, frees the
/// array it had. It must be a copy then, never part of the caller's array: Valgrind reports a free
/// of an address inside a block.
#[test]
fn a_replaced_view_is_a_copy() {
    let program = "\
def replace(a: InOut[Array[f64, 1]], b: bool):
    if b:
        a = a.copy() * 2.0


def passes_on(a: InOut[Array[f64, 1]], b: bool):
    a[0] = 5.0
    replace(a, b)


def in_order(a: InOut[Array[f64, 1]], b: bool):
    passes_on(a, b)


def main():
    a = Array.arange(8) * 1.0
    replace(a[2:4], True)
    in_order(a[4:6], True)
    in_order(a[6:], False)
    print(a)
";
    let directory = package("lent-views-replaced", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = match valgrind() {
        Some(mut valgrind) => valgrind.arg(&executable).output(),
        None => program_command(&executable).output(),
    }
    .unwrap();
    assert_eq!(stderr(&ran), "");
    assert!(ran.status.success());
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "[ 0.  1.  4.  6. 10. 10.  5.  7.]\n"
    );
}
