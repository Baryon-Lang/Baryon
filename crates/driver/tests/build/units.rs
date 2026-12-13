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

/// Quantities converted where a definition is chosen or converted twice (roadmap 1.9.452):
/// an operator method's and an overloaded `__init__`'s parameter convert as a plain
/// parameter does; `.to(...)` given where another unit is named, also into an overlapping
/// slice; a reversed slice of an array quantity stored into a slice; and a scalar quantity
/// as a `Copy` struct's field and a `Copy` type argument.
#[test]
fn quantities_convert_at_chosen_definitions_and_twice() {
    let printed = run(
        "quantities-converted-again",
        include_str!("../fixtures/quantities/converted_again.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        concat!(
            "1.5 km 1.75 km\n",
            "0.5 km 0.008333333333333333 h 2.0 km\n",
            "[1. 3. 5. 7.] m\n",
            "[ 2.  6. 10. 14.] m\n",
            "[-12.  -4.   4.  12.] m\n",
            "[ 24.   8.  -8. -24.] m\n",
            "[[1. 3.]\n",
            " [2. 4.]] m\n",
            "[1001. 2002.] m [2.002 1.001] km\n",
            "[3. 2. 1.] m\n",
            "2.0 km 2.0 km 3000.0 m\n",
        )
    );
}
