//! Parts of a tuple read as new values, `names[i]` and `names[1:]` (roadmap 1.9.2257), built and
//! run. `tests/tuple_items.rs` holds what the check refuses.

use super::class_aliases::valgrind;
use super::examples::prints;
use super::{baryon_build, package, panic_report, program_command, stderr};

/// An item at a position known only when the program runs, and slices with every kind of bound, in
/// calls, loops, displays, comparisons and f-strings. Python prints the same lines.
#[test]
fn items_and_slices_are_those_of_python() {
    prints(
        "tuple-items-everyday",
        include_str!("../fixtures/tuple_items/everyday.byn"),
        include_str!("../fixtures/tuple_items/everyday.expected"),
    )
    .unwrap();
}

/// `a.shape[i]` and `a.shape[1:]` of arrays and of views, and a shape made from another's slice.
#[test]
fn parts_of_a_shape_are_read() {
    prints(
        "tuple-items-shapes",
        include_str!("../fixtures/tuple_items/shapes.byn"),
        include_str!("../fixtures/tuple_items/shapes.expected"),
    )
    .unwrap();
}

/// Text is copied out of a variable, a field, a parameter and a call's result: under Valgrind
/// nothing is freed twice or lost, and a call is made once.
#[test]
fn text_is_copied_out_of_a_tuple() {
    let program = include_str!("../fixtures/tuple_items/owned.byn");
    let directory = package("tuple-items-owned", &[("main.byn", program)]).unwrap();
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
        include_str!("../fixtures/tuple_items/owned.expected")
    );
}

/// A position past the end stops the program, as for a list.
#[test]
fn a_position_past_the_end_panics() {
    let program = r#"
def main():
    names = ("a", "bb", "ccc")
    i = 3
    print(names[i])
"#;
    let directory = package("tuple-items-past-the-end", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable).output().unwrap();
    assert_eq!(ran.status.code(), Some(101));
    let report = panic_report(&ran);
    assert!(
        report.contains("index 3 is out of range for dimension 0 of length 3"),
        "{report}"
    );
}
