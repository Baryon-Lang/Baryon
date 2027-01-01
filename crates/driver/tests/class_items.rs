//! Checking indexing, membership, length and loops on the program's own classes (decision
//! 0101), end to end: programs that misuse them go through the parser, the syntax check, the
//! resolver and the checker, and the rendered diagnostics are compared in full. The programs
//! and what is reported for each are in `tests/fixtures/class_items/`; the ones that build are
//! run by `tests/build/class_items.rs`.

use driver::Session;

/// Checks a package of one file, `main.byn`, and returns every diagnostic, rendered and joined
/// by blank lines, with a newline at the end.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text) {
        return error.to_string();
    }
    let rendered: Vec<String> = session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect();
    rendered.join("\n\n") + "\n"
}

/// A class with none of the methods is told which to define.
#[test]
fn a_class_without_the_methods_is_told_what_to_define() {
    assert_eq!(
        check_one(include_str!("fixtures/class_items/bad_undefined.byn")),
        include_str!("fixtures/class_items/bad_undefined.expected")
    );
}

/// An index of the wrong type, a method that returns the wrong type or takes `self` read-only,
/// a change to an item `__getitem__` computes, a call that changes the class and is passed its
/// item, and the forms that are not built yet.
#[test]
fn misused_items_are_explained() {
    assert_eq!(
        check_one(include_str!("fixtures/class_items/bad_misuse.byn")),
        include_str!("fixtures/class_items/bad_misuse.expected")
    );
}

/// `Borrow` in the wrong place, a `return` that names no part of `self` or another part, and an
/// element moved out, changed through a read-only class, or changed beside another use of the
/// class: each would leave a reference to freed or shared memory.
#[test]
fn misused_borrowed_elements_are_explained() {
    assert_eq!(
        check_one(include_str!("fixtures/class_items/bad_borrow.byn")),
        include_str!("fixtures/class_items/bad_borrow.expected")
    );
}

/// `x[i] += v` that cannot be built: a lent element that would change in place, a class that
/// stores nothing, and an operator that is missing or gives another type.
#[test]
fn items_that_cannot_be_updated_are_explained() {
    assert_eq!(
        check_one(include_str!("fixtures/class_items/bad_updates.byn")),
        include_str!("fixtures/class_items/bad_updates.expected")
    );
}

/// A part stored in an item of a class that takes another type, stores nothing, is read-only or
/// is looped over, and a store that can fail.
#[test]
fn parts_that_cannot_be_stored_are_explained() {
    assert_eq!(
        check_one(include_str!("fixtures/class_items/bad_parts.byn")),
        include_str!("fixtures/class_items/bad_parts.expected")
    );
}

/// An element of another class that is not the same at every `return`, or that its class gives as a
/// new value.
#[test]
fn elements_of_other_classes_that_cannot_be_handed_out_are_explained() {
    assert_eq!(
        check_one(include_str!("fixtures/class_items/bad_nested.byn")),
        include_str!("fixtures/class_items/bad_nested.expected")
    );
}

/// A range or a `slice` value where none is taken.
#[test]
fn misplaced_slices_are_explained() {
    assert_eq!(
        check_one(include_str!("fixtures/class_items/bad_slices.byn")),
        include_str!("fixtures/class_items/bad_slices.expected")
    );
}

/// A `Borrow` through a trait, a loop over a type parameter, a method the trait does not list, and
/// a class whose method hands out an element where its trait promises a new value.
#[test]
fn misused_traits_are_explained() {
    assert_eq!(
        check_one(include_str!("fixtures/class_items/bad_traits.byn")),
        include_str!("fixtures/class_items/bad_traits.expected")
    );
}

/// A `__getitem__` that can raise, walked by a `reversed`, an `enumerate` or a `zip` that a list, a
/// set, `max` or `sorted` is made from, has to be handled where that stands, as in a loop
/// (issue #3389).
#[test]
fn errors_of_a_walk_outside_a_loop_are_reported() {
    assert_eq!(
        check_one(include_str!("fixtures/class_items/bad_raises.byn")),
        include_str!("fixtures/class_items/bad_raises.expected")
    );
}
