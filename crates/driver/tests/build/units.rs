//! Units of measure (roadmap 3.35, decision 0078), built and run under Valgrind. Each program
//! prints, line for line, what the same program prints in `AstroPy` 8.0.3: the expected text
//! was recorded with `tests/fixtures/quantities/record.py`, where every conversion Baryon
//! makes at a type that names a unit is written out with `.to(...)`.
//!
//! Units leave nothing in the compiled program but the multiply of a conversion, so the
//! programs also show that a quantity's array is owned, borrowed and dropped as the array is.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// The units the programs import as `u`.
const UNITS: &str = include_str!("../fixtures/quantities/units.byn");

/// Builds `program` with [`UNITS`] as the package `name` and runs it, under Valgrind when
/// `valgrind` is on the search path, which must find no invalid access and no memory
/// definitely lost. Returns what the program printed.
///
/// # Errors
///
/// When writing the package or starting `baryon`, Valgrind or the program fails.
fn run(name: &str, program: &str) -> io::Result<String> {
    let directory = package(name, &[("units.byn", UNITS), ("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let mut command = if there {
        let mut command = Command::new("valgrind");
        command.args([
            "--quiet",
            "--error-exitcode=99",
            "--leak-check=full",
            "--errors-for-leak-kinds=definite",
        ]);
        command.arg(&executable);
        command
    } else {
        Command::new(&executable)
    };
    let ran = command.output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// Single numbers with units: arithmetic that multiplies and divides units, sums and
/// comparisons that convert the right side, conversion at a parameter, a return type, a
/// struct's field and an annotation, `to`, `to_value`, `value` and `unit`, and printing.
#[test]
fn scalar_quantities_print_what_astropy_prints() {
    let printed = run(
        "quantities-scalars",
        include_str!("../fixtures/quantities/scalars.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        include_str!("../fixtures/quantities/scalars.expected")
    );
}

/// Arrays with units: element-by-element arithmetic with a conversion folded into the loop,
/// comparison, indexing, slices, `len`, a loop, the reductions that keep the unit, and an
/// element store and `+=` that convert what they are given.
#[test]
fn array_quantities_print_what_astropy_prints() {
    let printed = run(
        "quantities-arrays",
        include_str!("../fixtures/quantities/arrays.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        include_str!("../fixtures/quantities/arrays.expected")
    );
}
