//! Indexing, membership, length and loops on the program's own classes (roadmap 3.34.3, decision
//! 0101), built and run: every value printed is what Python prints for the same class. The
//! programs and their output are in `tests/fixtures/class_items/`; the ownership sweep's `items`
//! sites run the same paths under Valgrind for every kind of value.

use super::examples::prints;
use super::{baryon_build, package, panic_report, program_command, stderr};
use std::io;

/// Builds the program `text` as the `main.byn` of the package `name`, runs it, and returns the
/// report of the panic it ends in, without the backtrace.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
fn panics(name: &str, text: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", text)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).output()?;
    assert_ne!(ran.status.code(), Some(0));
    Ok(panic_report(&ran))
}

/// `x[i]`, `x[i] = v`, `del x[i]`, `v in x` and `len(x)` pick the method by the index's type;
/// `x[i] += v` computes `x` and `i` once, before the value.
#[test]
fn a_class_answers_indexing_membership_and_length() {
    prints(
        "class-items-methods",
        include_str!("../fixtures/class_items/methods.byn"),
        include_str!("../fixtures/class_items/methods.expected"),
    )
    .unwrap();
}

/// A generic class, items that own memory and move into `__setitem__`, methods that raise, and
/// items that are lists and arrays, indexed and changed themselves.
#[test]
fn items_that_own_memory_are_read_and_stored() {
    prints(
        "class-items-holders",
        include_str!("../fixtures/class_items/holders.byn"),
        include_str!("../fixtures/class_items/holders.expected"),
    )
    .unwrap();
}

/// A class with `__len__` and a `__getitem__` that takes an `int` is looped over in order.
#[test]
fn a_class_with_a_length_is_looped_over() {
    prints(
        "class-items-loops",
        include_str!("../fixtures/class_items/loops.byn"),
        include_str!("../fixtures/class_items/loops.expected"),
    )
    .unwrap();
}

/// Comprehensions, `enumerate`, `zip` and `reversed` walk a class by its length and index, its
/// new values freed on each pass, when a later one raises too.
#[test]
fn a_class_is_walked_in_comprehensions_and_iterators() {
    prints(
        "class-items-walks",
        include_str!("../fixtures/class_items/walks.byn"),
        include_str!("../fixtures/class_items/walks.expected"),
    )
    .unwrap();
}

/// `x[i]`, its stores, `len(x)` and `in` on a type parameter call the methods its trait lists, in
/// a class and in a generic one.
#[test]
fn a_type_parameter_is_indexed_through_its_trait() {
    prints(
        "class-items-traits",
        include_str!("../fixtures/class_items/traits.byn"),
        include_str!("../fixtures/class_items/traits.expected"),
    )
    .unwrap();
}

/// A loop over a type parameter calls the `__len__` and `__getitem__` its trait lists, its own or
/// one it requires, in a statement, a comprehension, `enumerate`, `zip` and `reversed`.
#[test]
fn a_type_parameter_is_looped_over_through_its_trait() {
    prints(
        "class-items-trait-loops",
        include_str!("../fixtures/class_items/trait_loops.byn"),
        include_str!("../fixtures/class_items/trait_loops.expected"),
    )
    .unwrap();
}

/// `-> Borrow[T]` hands out the element where it is: reading copies nothing, and a change
/// through `x[i]` changes the class.
#[test]
fn borrowed_elements_are_changed_in_place() {
    prints(
        "class-items-elements",
        include_str!("../fixtures/class_items/elements.byn"),
        include_str!("../fixtures/class_items/elements.expected"),
    )
    .unwrap();
}

/// `x[i] += v` with structs: an in-place method, an operator that gives a new value, one that
/// raises, and elements handed out by `Borrow`; `x` and `i` are computed once.
#[test]
fn items_are_updated_by_the_operators_of_structs() {
    prints(
        "class-items-updates",
        include_str!("../fixtures/class_items/updates.byn"),
        include_str!("../fixtures/class_items/updates.expected"),
    )
    .unwrap();
}

/// `x[i] += v` where the operator takes its receiver `Owned` or belongs to `v`, where
/// `__getitem__` raises, and on a type parameter through its trait.
#[test]
fn items_are_updated_through_every_form_of_call() {
    prints(
        "class-items-updates-through",
        include_str!("../fixtures/class_items/updates_through.byn"),
        include_str!("../fixtures/class_items/updates_through.expected"),
    )
    .unwrap();
}

/// `x[i], y = pair` and `for x[i] in values` store each part with `__setitem__`, from left to
/// right.
#[test]
fn parts_are_stored_in_items() {
    prints(
        "class-items-parts",
        include_str!("../fixtures/class_items/parts.byn"),
        include_str!("../fixtures/class_items/parts.expected"),
    )
    .unwrap();
    prints(
        "class-items-part-loops",
        include_str!("../fixtures/class_items/part_loops.byn"),
        include_str!("../fixtures/class_items/part_loops.expected"),
    )
    .unwrap();
}

/// `return self.row[i]`, where `row` is a class that hands out its elements, hands out the same
/// element, through several classes, a dict, an optional field and errors.
#[test]
fn elements_are_handed_out_through_other_classes() {
    prints(
        "class-items-nested",
        include_str!("../fixtures/class_items/nested.byn"),
        include_str!("../fixtures/class_items/nested.expected"),
    )
    .unwrap();
}

/// A `slice` value indexes arrays of text, arrays with missing values and frames as the range
/// written there does, in reads and stores, and a list takes an assignment at one.
#[test]
fn slices_index_arrays_of_text_missing_values_and_frames() {
    prints(
        "class-items-slice-indices",
        include_str!("../fixtures/class_items/slice_indices.byn"),
        include_str!("../fixtures/class_items/slice_indices.expected"),
    )
    .unwrap();
}

/// A `__getitem__` that hands out what it hands out itself names no element: the build stops.
#[test]
fn an_element_handed_out_without_end_is_an_error() -> io::Result<()> {
    let program = include_str!("../fixtures/class_items/bad_endless.byn");
    let directory = package("class-items-endless", &[("main.byn", program)])?;
    let (output, _) = baryon_build(&directory)?;
    assert!(!output.status.success());
    let expected = include_str!("../fixtures/class_items/bad_endless.expected");
    assert_eq!(stderr(&output).trim_end(), expected.trim_end());
    Ok(())
}

/// `x[1:3]` passes a `slice`, which indexes a list, a text and an array as the range written
/// there would.
#[test]
fn slices_are_passed_on() {
    prints(
        "class-items-slices",
        include_str!("../fixtures/class_items/slices.byn"),
        include_str!("../fixtures/class_items/slices.expected"),
    )
    .unwrap();
}

/// A `slice` value outside what it indexes, or with a step of 0, panics as the written range
/// does; a negative bound is counted from the end first.
#[test]
fn a_slice_out_of_range_panics() {
    let program = |slice: &str| format!("def main():\n    print([1, 2, 3][{slice}])\n");
    for (name, slice, message) in [
        ("step", "slice(5, 1, 0)", "slice step cannot be zero"),
        (
            "start",
            "slice(-9, None)",
            "slice -6:3 is out of range for dimension 0 of length 3",
        ),
        (
            "stop",
            "slice(1, 4)",
            "slice 1:4 is out of range for dimension 0 of length 3",
        ),
        (
            "back",
            "slice(3, None, -1)",
            "slice 3:-1 is out of range for dimension 0 of length 3",
        ),
    ] {
        let report = panics(&format!("class-items-slice-{name}"), &program(slice)).unwrap();
        assert_eq!(report, format!("panic: {message}\n  --> main.byn:2:21\n"));
    }
}

/// In the brackets of a class only a literal bound counts from the end, as in an array's range: a
/// computed one that is negative panics where it is written, before the method runs.
#[test]
fn a_computed_negative_bound_panics() {
    let class = "\
class Track(Struct):
    names: list[str]

    def __getitem__(self, rows: slice) -> list[str]:
        print(rows.start, rows.stop)
        return self.names[rows]


def main():
    n = 3
    track = Track([\"a\", \"b\", \"c\"])
    print(track[-2:-1], track[slice(n - 5, None)])
";
    for (name, slice, bound, column) in [
        ("start", "n - 5:", "n - 5", 17),
        ("stop", "1:n - 4", "n - 4", 19),
    ] {
        let program = format!("{class}    print(track[{slice}])\n");
        let report = panics(&format!("class-items-bound-{name}"), &program).unwrap();
        assert_eq!(
            report,
            format!(
                "panic: the bound `{bound}` is negative, and only a literal such as `-1` counts \
                 from the end\n  --> main.byn:13:{column}\n"
            )
        );
    }
}

/// A negative `__len__` panics, where Python raises `ValueError`, in `len(x)` and in a loop.
#[test]
fn a_negative_length_panics() {
    let class = "\
class Odd(Struct):
    size: int

    def __getitem__(self, i: int) -> int:
        return i

    def __len__(self) -> int:
        return self.size


def main():
";
    let measured = panics(
        "class-items-negative-length",
        &format!("{class}    print(len(Odd(-4)))\n"),
    );
    let looped = panics(
        "class-items-negative-loop",
        &format!("{class}    for i in Odd(-1):\n        print(i)\n"),
    );
    assert_eq!(
        measured.unwrap(),
        "panic: the length `len(Odd(-4))` gives is negative\n  --> main.byn:12:11\n"
    );
    assert_eq!(
        looped.unwrap(),
        "panic: the length `Odd(-1)` gives is negative\n  --> main.byn:12:14\n"
    );
}

/// `float(x)`, `int(x)` and `bool(x)` call the class's `__float__`, `__int__` and `__bool__`, which
/// may raise, and `__getitem__` hands out an item of a field that may be `None` (decision 0110).
#[test]
fn conversions_call_the_class_and_items_come_from_optional_fields() {
    prints(
        "class-items-conversions",
        include_str!("../fixtures/class_items/conversions.byn"),
        include_str!("../fixtures/class_items/conversions.txt"),
    )
    .unwrap();
}
