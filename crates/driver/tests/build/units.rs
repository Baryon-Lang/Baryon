//! Units of measure (roadmap 3.35, decision 0078), built and run under Valgrind. Each program
//! prints, line for line, what the same program prints in `AstroPy` 8.0.3: the expected text
//! was recorded with `tests/fixtures/quantities/record.py`, where every conversion Baryon
//! makes at a type that names a unit is written out with `.to(...)`.
//!
//! Units leave nothing in the compiled program but the multiply of a conversion, so the
//! programs also show that a quantity's array is owned, borrowed and dropped as the array is.

use super::examples::prints;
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

/// Builds `program` as the package `name` and runs it without Valgrind, as a program with a
/// parallel loop needs. Returns what it printed.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
fn run_on_threads(name: &str, program: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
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

/// Quantities whose unit reduces to a plain number, `km / m`, added to, subtracted from and
/// compared with plain numbers, single and in arrays: each becomes a plain number first, as in
/// `AstroPy` (roadmap 3.35.1).
#[test]
fn dimensionless_quantities_mix_with_plain_numbers_as_astropy_mixes_them() {
    let printed = run(
        "quantities-dimensionless",
        include_str!("../fixtures/quantities/dimensionless.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        include_str!("../fixtures/quantities/dimensionless.expected")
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

/// A list times a unit (roadmap 4.2.18.29, decision 0112): given where another unit is named, with
/// items that can raise, a list from a function, one of `f32`s or `i32`s, one from a
/// comprehension, a tuple and a list of them, a branch, and read while it is still whole.
#[test]
fn lists_times_a_unit_print_what_astropy_prints() {
    let printed = run(
        "quantities-lists",
        include_str!("../fixtures/quantities/lists.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        include_str!("../fixtures/quantities/lists.expected")
    );
}

/// Quantities as module-level constants (roadmap 3.35.2): computed left to right from units,
/// numbers and other quantity constants, converted to an annotated unit, read in a function
/// that converts them, and used for `to`, `value`, `unit` and in arithmetic.
#[test]
fn quantity_constants_print_what_astropy_prints() {
    let printed = run(
        "quantities-constants",
        include_str!("../fixtures/quantities/constants.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        include_str!("../fixtures/quantities/constants.expected")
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

/// A quantity is converted once wherever the checker checks an expression again: the body of a
/// loop over text or of one that moves a value, nested ones, a `while`, a generic function and
/// a chosen definition in one, a comprehension, and a function passed as a
/// value. Each value is one degree but where its line says otherwise; one conversion too many
/// made it 1/60 (issue #2088, roadmap 1.9.2095).
#[test]
fn quantities_convert_once_in_every_loop() -> io::Result<()> {
    let printed = run(
        "units-in-loops",
        include_str!("../fixtures/quantities/loops.byn"),
    )?;
    assert_eq!(
        printed,
        "nested 1.0 1.0 1.0\nnested 1.0 1.0 1.0\ncalls 1.0 1.0 1.0 1.0 1.0\n\
         two degrees 2.0 2.0 True\nchanged 3.0\narray [1. 2.]\noptional 1.0 1.0\nmatch 1.0\n\
         while 1.0 1.0\nrange 1.0 1.0 True\ngeneric 2.0 2.0\nreturned 1.0\ncallable 1.0\n\
         comprehension [1.0] [1.0]\n"
    );
    Ok(())
}

/// A `prange` loop inside a loop over text converts a quantity once too (issue #2088). It runs
/// without Valgrind, which counts the thread pool's memory as possibly lost.
#[test]
fn quantities_convert_once_in_a_parallel_loop() -> io::Result<()> {
    let program = "import astrobaryon.units as u\n\n\n\
        def degrees(size: Quantity[u.deg]) -> f64:\n    return size.value\n\n\n\
        def main():\n    totals = Array.zeros(2)\n    for name in [\"a\"]:\n        \
        for i in prange(2):\n            totals[i] = degrees(60.0 * u.arcmin)\n    \
        print(totals)\n";
    assert_eq!(run_on_threads("units-in-prange", program)?, "[1. 1.]\n");
    Ok(())
}

/// Each iteration of a parallel loop writes its own element of an array with a unit, converted
/// to the array's unit, as it does for a plain array (roadmap 3.35.5).
#[test]
fn a_parallel_loop_writes_an_array_with_a_unit() -> io::Result<()> {
    let program = "\
from astrobaryon import units as u


def main():
    apart = Array.arange(5.0) * u.km
    total = Array.zeros(5) * u.m
    for i in prange(5):
        total[i] = apart[i]
        total[i] += 0.5 * u.m
    print(total)
";
    assert_eq!(
        run_on_threads("quantities-parallel-writes", program)?,
        "[5.0000e-01 1.0005e+03 2.0005e+03 3.0005e+03 4.0005e+03] m\n"
    );
    Ok(())
}

/// A quantity given where `Quantity[unit] | None` is named converts as it does where the unit
/// alone is named: at a parameter, its default left `None`, at a struct's field and at an
/// annotation, as `SkyCoord(distance=...)` needs.
#[test]
fn quantities_convert_into_an_optional_quantity() {
    let program = "\
import units as u


class Star(Struct):
    distance: Quantity[u.pc] | None


def parsecs(d: Quantity[u.pc] | None = None) -> f64:
    if d is None:
        return -1.0
    return d.value


def main():
    print(parsecs(), parsecs(2.0 * u.kpc), parsecs(3.0 * u.pc))
    d: Quantity[u.pc] | None = 1.5 * u.kpc
    if d is not None:
        print(d)
    star = Star(4.0 * u.kpc)
    far = star.distance
    if far is not None:
        print(far)
";
    let printed = run("quantities-optional", program).unwrap();
    assert_eq!(printed, "-1.0 2000.0 3.0\n1500.0 pc\n4000.0 pc\n");
}

/// A quantity given for a type parameter prints with its unit, as `AstroPy` prints it:
/// `print(x)` and `f"{x}"` with `x: T`, through a second generic call, for a scalar, a
/// compound unit and an array, while a plain number at the same function prints as it is
/// (roadmap 1.9.453).
#[test]
fn a_quantity_through_a_type_parameter_prints_its_unit() {
    let program = "\
import units as u


def show[T](x: T):
    print(x)
    print(f\"[{x}]\", x, \"end\")


def again[T: Copy](x: T) -> T:
    show(x)
    return x


def label[T](x: T) -> str:
    return f\"{x}\"


def main():
    q = 2.0 * u.km
    show(q)
    show(3.0)
    show(5.0 * u.km / u.s)
    print(again(q), label(1.5 * u.m), label(7))
    show(Array([1.0, 2.0]) * u.m)
";
    let printed = run("quantities-generic-print", program).unwrap();
    assert_eq!(
        printed,
        concat!(
            "2.0 km\n",
            "[2.0 km] 2.0 km end\n",
            "3.0\n",
            "[3.0] 3.0 end\n",
            "5.0 km / s\n",
            "[5.0 km / s] 5.0 km / s end\n",
            "2.0 km\n",
            "[2.0 km] 2.0 km end\n",
            "2.0 km 1.5 m 7\n",
            "[1. 2.] m\n",
            "[[1. 2.] m] [1. 2.] m end\n",
        )
    );
}

/// A `Quantity[unit] | None` that is not narrowed prints its unit, or `None`, as `AstroPy`
/// prints the quantity or `None` it holds: at a variable, a field, a call's result in an
/// f-string and an array quantity (roadmap 1.9.484).
#[test]
fn an_optional_quantity_prints_its_unit_or_none() {
    let program = "\
import units as u


class Star(Struct):
    distance: Quantity[u.pc] | None


def speed(given: bool) -> Quantity[u.km / u.s] | None:
    if given:
        return 220.0 * u.km / u.s
    return None


def main():
    d: Quantity[u.pc] | None = 1.5 * u.pc
    print(d)
    near = Star(2.0 * u.pc)
    print(near.distance, \"after\")
    star = Star(None)
    print(star.distance)
    print(f\"speed {speed(True)} and {speed(False)}\")
    xs: Quantity[Array[f64, 1], u.m] | None = Array([1.0, 2.5]) * u.m
    print(xs)
";
    let printed = run("quantities-optional-print", program).unwrap();
    assert_eq!(
        printed,
        "1.5 pc\n2.0 pc after\nNone\nspeed 220.0 km / s and None\n[1.  2.5] m\n"
    );
}

/// A quantity whose unit is the target's spelled another way, `u.N * u.m` for `u.J`, unpacks
/// into a field or an item that may be `None`, and so does one a loop gives, an array included:
/// the program passed the check and then did not compile (issue #2095, roadmap 1.9.2101).
#[test]
fn another_spelling_of_a_unit_unpacks_into_an_optional_target() {
    let program = "\
import units as u


class Spring(Struct):
    energy: Quantity[u.J] | None
    energies: Quantity[Array[f64, 1], u.J] | None
    count: i64


def pair(value: f64) -> tuple[Quantity[u.N * u.m], i64]:
    return value * u.N * u.m, 2


def main():
    spring = Spring(None, None, 0)
    spring.energy, spring.count = 3.0 * u.N * u.m, 7
    print(spring.energy, spring.count)
    (spring.energy, spring.count), other = pair(4.0), 1
    print(spring.energy, spring.count, other)
    for spring.energy in [5.0 * u.N * u.m, 6.0 * u.N * u.m]:
        print(spring.energy)
    for count in range(2):
        spring.energies, spring.count = Array([1.0, 2.5]) * u.N * u.m, count
        print(spring.energies, spring.count)
    items: list[Quantity[u.J] | None] = [None, 1.0 * u.J]
    items[0], other = 8.0 * u.N * u.m, 2
    print(items[0], items[1], other)
";
    let printed = run("quantities-respelled-unpacked", program).unwrap();
    assert_eq!(
        printed,
        concat!(
            "3.0 J 7\n",
            "4.0 J 2 1\n",
            "5.0 J\n",
            "6.0 J\n",
            "[1.  2.5] J 0\n",
            "[1.  2.5] J 1\n",
            "8.0 J 1.0 J 2\n",
        )
    );
}

/// Quantities in a tuple written out convert one by one to the units a parameter, a field, an
/// annotation or a return type names, `| None` included, once each in a loop, and choose among an
/// overloaded method's definitions, one in exactly its units first (roadmap 4.2.19.6).
#[test]
fn quantities_convert_in_a_tuple_written_out() {
    let program = "\
from astrobaryon import units as u


class Slab(Struct):
    side: tuple[Quantity[u.m], Quantity[u.m]]

    def __init__(self, side: tuple[Quantity[u.m], Quantity[u.m]]) -> None:
        self.side = side

    def __init__(self, side: tuple[Quantity[u.km], Quantity[u.km]], twice: bool = True) -> None:
        self.side = (2.0 * side[0], 2.0 * side[1])

    def __init__(self, side: tuple[f64, f64]) -> None:
        self.side = (side[0] * u.m, side[1] * u.m)


class Ramp(Struct):
    side: tuple[Quantity[u.m], Quantity[u.s] | None]


def times() -> tuple[Quantity[u.m], Quantity[u.s] | None]:
    return (1.0 * u.km, 1.0 * u.minute)


def nested(at: tuple[int, tuple[Quantity[u.m], Quantity[u.m]]]) -> Quantity[u.m]:
    return float(at[0]) * at[1][0] + at[1][1]


def main():
    exact = Slab((1.0 * u.km, 2.0 * u.km))
    print(exact.side[0], exact.side[1])
    metres = Slab((1.0 * u.m, 2.0 * u.m))
    print(metres.side[0], metres.side[1])
    plain = Slab((1, 2))
    print(plain.side[0], plain.side[1])
    plain.side = (3.0 * u.km, 4.0 * u.cm)
    print(plain.side[0], plain.side[1])
    ramp = Ramp((5.0 * u.km, None))
    print(ramp.side[0], ramp.side[1] is None)
    first, second = times()
    if second is not None:
        print(first, second)
    print(nested((2, (1.0 * u.km, 50.0 * u.cm))))
    step = 7.0 * u.km
    for _ in range(2):
        pair: tuple[Quantity[u.m], int] = (step.to(u.cm), 4)
        print(pair[0], step)
";
    let printed = run("quantities-in-tuples", program).unwrap();
    assert_eq!(
        printed,
        concat!(
            "2000.0 m 4000.0 m\n",
            "1.0 m 2.0 m\n",
            "1.0 m 2.0 m\n",
            "3000.0 m 0.04 m\n",
            "5000.0 m True\n",
            "1000.0 m 60.0 s\n",
            "2000.5 m\n",
            "7000.0 m 7.0 km\n",
            "7000.0 m 7.0 km\n",
        )
    );
}

/// The physical type of a quantity read from an array that a call returns, from a field and in a
/// list: each is a value of its own, so it can be kept (issue #3197).
#[test]
fn a_physical_type_read_from_a_value_is_kept() -> io::Result<()> {
    prints(
        "kept-physical-types",
        r"
from astrobaryon import units as u


class Star(Struct):
    distance: Quantity[u.pc]


def lengths() -> Quantity[Array[f64, 1], u.km]:
    return Array([1.0, 2.0]) * u.km


def main():
    kept = lengths()[1].unit.physical_type
    star = Star(2.0 * u.pc)
    of_field = star.distance.unit.physical_type
    both = [lengths()[0].unit.physical_type, (3.0 * u.s).unit.physical_type]
    print(kept, of_field, both, kept == of_field)
",
        "length length [PhysicalType('length'), PhysicalType('time')] True\n",
    )
}
