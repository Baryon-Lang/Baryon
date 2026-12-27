//! The `json` module built and run (roadmap 3.29.4, decision 0110): values, structs that name
//! `json.Record`, and what `json.dumps` writes. `values.byn` and `writing.byn` are Python programs
//! too, and what is expected of them is what Python 3.14 prints.

use super::examples::prints;
use super::unwind_leaks::memchecked;
use super::{baryon_build, package, stderr};
use std::process::Command;

/// Parts of a value read by name and by index and taken as text and numbers, its names, copies of
/// its parts, `==`, every kind of value, and the error for each way a text can fail to be JSON.
#[test]
fn json_values_are_pythons() {
    prints(
        "json-values",
        include_str!("../fixtures/json/values.byn"),
        include_str!("../fixtures/json/values.txt"),
    )
    .unwrap();
}

/// Displays that mix types, variables of every type JSON holds, and each keyword of `json.dumps`.
#[test]
fn json_is_written_byte_for_byte_as_python_does() {
    prints(
        "json-writing",
        include_str!("../fixtures/json/writing.byn"),
        include_str!("../fixtures/json/writing.txt"),
    )
    .unwrap();
}

/// A part of what is written raises after others are made, in displays inside others, in one that a
/// condition chooses and in a loop: what was made is freed, and nothing is lost.
#[test]
fn parts_made_before_one_that_raises_are_dropped() {
    assert_eq!(
        memchecked("json-raising", include_str!("../fixtures/json/raising.byn")).unwrap(),
        include_str!("../fixtures/json/raising.txt")
    );
}

/// Dicts joined with `**` and `|`, whole, inside a display and in a field, are written as the dict
/// they give, and nothing is lost or freed twice (roadmap 1.9.2258).
#[test]
fn joined_dicts_are_written() {
    assert_eq!(
        memchecked("json-joined", include_str!("../fixtures/json/joined.byn")).unwrap(),
        include_str!("../fixtures/json/joined.txt")
    );
}

/// Structs read from a text and from a file, alone, in a list and in a dict, and written; names in
/// any order, twice, with escapes, missing or unknown; and the place each error names.
#[test]
fn records_are_read_and_written() {
    prints(
        "json-records",
        include_str!("../fixtures/json/records.byn"),
        include_str!("../fixtures/json/records.txt"),
    )
    .unwrap();
}

/// A record that holds a record of another module, `json`'s names imported by themselves, and the
/// errors of a value whose parts are not what the program expects.
#[test]
fn records_of_two_modules_and_values_that_do_not_fit() {
    let directory = package(
        "json-parts",
        &[
            ("sky.byn", include_str!("../fixtures/json/parts_sky.byn")),
            ("main.byn", include_str!("../fixtures/json/parts.byn")),
        ],
    )
    .unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&program).output().unwrap();
    assert_eq!(stderr(&run), "");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        include_str!("../fixtures/json/parts.txt")
    );
}

/// Classes and modules of a program that have the names the written code uses, `json` imported
/// under another name, a module named as a file of the library is, and a private record.
#[test]
fn records_keep_apart_from_the_names_the_compiler_uses() {
    let directory = package(
        "json-names",
        &[
            (
                "deep/sky.byn",
                include_str!("../fixtures/json/names/deep_sky.byn"),
            ),
            (
                "legend.byn",
                include_str!("../fixtures/json/names/legend.byn"),
            ),
            (
                "value.byn",
                include_str!("../fixtures/json/names/value.byn"),
            ),
            ("main.byn", include_str!("../fixtures/json/names/main.byn")),
        ],
    )
    .unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&program).output().unwrap();
    assert_eq!(stderr(&run), "");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        include_str!("../fixtures/json/names/expected.txt")
    );
}
