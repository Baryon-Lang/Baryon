//! Classes that say how they are written (decision 0108), built and run: `print`, `str`,
//! f-strings and the report of an uncaught error call a class's `__str__`, `__repr__` or
//! `__format__`. The ownership sweep's `writes_itself` site runs the same paths under Valgrind for
//! every kind of value a class can hold; `tests/shown.rs` holds the diagnostics.

use super::{baryon_build, package, panic_report, program_command, stderr};
use std::io;
use std::process::Output;

/// Builds the program `text` as the `main.byn` of the package `name` and runs it.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
fn run(name: &str, text: &str) -> io::Result<Output> {
    let directory = package(name, &[("main.byn", text)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    program_command(&program).output()
}

/// `__str__` alone, `__repr__` alone, both and neither, on plain, `Copy`, generic, recursive and
/// fieldless classes: by themselves, inside lists, tuples, dicts, fields and optionals, in a
/// generic function, on standard error, and in the error that ends `main`.
#[test]
fn a_class_is_written_as_its_methods_say() -> io::Result<()> {
    let ran = run(
        "shown-written",
        include_str!("../fixtures/shown/written.byn"),
    )?;
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/shown/written.expected")
    );
    assert_eq!(stderr(&ran), "nothing\nerror: Bad: tired\n");
    assert_eq!(ran.status.code(), Some(1));
    Ok(())
}

/// `__format__` gets the specification of the f-string that writes the value, computed ones too.
#[test]
fn a_specification_goes_to_the_class_s_format() -> io::Result<()> {
    let ran = run(
        "shown-formatted",
        include_str!("../fixtures/shown/formatted.byn"),
    )?;
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/shown/formatted.expected")
    );
    assert_eq!(stderr(&ran), "");
    Ok(())
}

/// A `__str__` that shows its own value ends in a message, not in an exhausted stack.
#[test]
fn a_method_that_shows_its_own_value_is_reported() -> io::Result<()> {
    let ran = run(
        "shown-endless",
        include_str!("../fixtures/shown/endless.byn"),
    )?;
    assert_ne!(ran.status.code(), Some(0));
    let report = panic_report(&ran);
    assert!(
        report.contains(
            "writing a `Loop` as text went more than 1000 values deep; does its `__str__` or \
             `__repr__` show the value itself?"
        ),
        "{report}"
    );
    Ok(())
}
