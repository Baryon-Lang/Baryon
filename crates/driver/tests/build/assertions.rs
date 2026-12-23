//! The message of a failed `assert` in built programs: its value, as Python prints it, computed
//! only when the condition is false (roadmap 1.7.44), and `{x=}` and `!r` in f-strings, which
//! such messages use (roadmap 1.7.45).

use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// A program that fails the assertion its argument names, each with another kind of message.
const MESSAGES: &str = r#"import sys
from pathlib import Path


class Reading(Struct):
    level: f64
    name: str


def described(reading: Reading) -> str:
    print("described")
    return f"{reading.name} is at {reading.level}"


def scaled(x: f64 | None) -> f64:
    assert x is None, f"x is {x:.2f}, not None"
    return 1.0


def total(values: list[f64]) -> f64:
    added = 0.0
    for i, value in enumerate(values):
        assert value >= 0.0, f"value {i} is {value}" " and must not be negative"
        added += value
    return added


def main() -> None:
    which = sys.argv[1].copy()
    held = which == "nothing"
    level = 2.5
    name = "tank's"
    count = 3
    sizes = [1, 2]
    pair: tuple[i64, str] = (1, "a")
    missing: f64 | None = None
    reading = Reading(level, name.copy())
    grid = Array([1.0, 2.5])
    assert held or which != "text", "too " "low"
    assert held or which != "empty", ""
    assert held or which != "lines", "first\n  second"
    assert held or which != "formatted", f"{name} at {level:.3f} {{m}}"
    assert held or which != "named", f"{level=}, {name = }, {count + 1=:04d}, {name!s}"
    assert held or which != "quoted", f"{name!r:>10}|{count!r:>4}|{pair=}"
    assert held or which != "float", level
    assert held or which != "integer", count
    assert held or which != "bool", held
    assert held or which != "none", None
    assert held or which != "missing", missing
    assert held or which != "list", sizes
    assert held or which != "tuple", pair
    assert held or which != "struct", reading
    assert held or which != "array", grid
    assert held or which != "path", f"{Path('a') / 'b.txt'}"
    assert held or which != "call", described(reading)
    assert held or which != "joined", "at " + name + " " + f"{count}"
    assert held or which != "chosen", "few" if count < 5 else f"{count}"
    assert held or which != "field", reading.name
    if which == "narrowed":
        print(scaled(1.5))
    if which == "loop":
        print(total([1.0, 2.0, -3.0]))
    if which == "raises":
        try:
            assert False, f"{float('heavy')}"
        except ValueError as error:
            print("caught:", error.message)
    print(reading.name, total([1.0, 2.0]))
"#;

/// Each kind of message prints as Python prints it, on the line of the `assert`: text, with a
/// line end inside as it is; an f-string; a number, `None`, a list or a struct as `print` writes
/// it; the result of a call, which runs only then; and inside it a `T | None` is known to hold
/// a value when the condition is that it holds none. `CPython` 3.13 prints the same after
/// `AssertionError: `, but for the struct, the array and the narrowed value's `f64`.
#[test]
fn a_message_prints_its_value() -> io::Result<()> {
    let directory = package("assertion-messages", &[("main.byn", MESSAGES)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let line = |text: &str| {
        let found = MESSAGES.lines().position(|line| line.contains(text));
        found.expect("the program holds the line") + 1
    };
    let cases = [
        ("text", "", "too low"),
        ("empty", "", ""),
        ("lines", "", "first\n  second"),
        ("formatted", "", "tank's at 2.500 {m}"),
        (
            "named",
            "",
            "level=2.5, name = \"tank's\", count + 1=0004, tank's",
        ),
        ("quoted", "", "  \"tank's\"|   3|pair=(1, 'a')"),
        ("float", "", "2.5"),
        ("integer", "", "3"),
        ("bool", "", "False"),
        ("none", "", "None"),
        ("missing", "", "None"),
        ("list", "", "[1, 2]"),
        ("tuple", "", "(1, 'a')"),
        ("struct", "", "Reading(level=2.5, name=\"tank's\")"),
        ("array", "", "[1.  2.5]"),
        ("path", "", "a/b.txt"),
        ("call", "described\n", "tank's is at 2.5"),
        ("joined", "", "at tank's 3"),
        ("chosen", "", "few"),
        ("field", "", "tank's"),
    ];
    for (case, printed, message) in cases {
        let ran = Command::new(&program).arg(case).output()?;
        let at = line(&format!("which != \"{case}\""));
        assert_eq!(
            panic_report(&ran),
            format!("panic: assertion failed: {message}\n  --> main.byn:{at}:5\n"),
            "{case}"
        );
        assert_eq!(String::from_utf8_lossy(&ran.stdout), printed, "{case}");
        assert_eq!(ran.status.code(), Some(101), "{case}");
    }
    for (case, message, text, column) in [
        ("narrowed", "x is 1.50, not None", "assert x is None", 5),
        (
            "loop",
            "value 2 is -3.0 and must not be negative",
            "assert value >= 0.0",
            9,
        ),
    ] {
        let ran = Command::new(&program).arg(case).output()?;
        let at = line(text);
        assert_eq!(
            panic_report(&ran),
            format!("panic: assertion failed: {message}\n  --> main.byn:{at}:{column}\n"),
            "{case}"
        );
    }
    Ok(())
}

/// An assertion that holds computes nothing of its message, and a message that raises gives its
/// own error in place of the assertion's, as in Python.
#[test]
fn a_message_is_computed_only_when_the_assertion_fails() -> io::Result<()> {
    let directory = package("assertion-messages-held", &[("main.byn", MESSAGES)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    for (case, printed) in [
        ("nothing", "tank's 3.0\n"),
        (
            "raises",
            "caught: could not convert string to float: 'heavy'\ntank's 3.0\n",
        ),
    ] {
        let ran = Command::new(&program).arg(case).output()?;
        assert_eq!(stderr(&ran), "", "{case}");
        assert_eq!(String::from_utf8_lossy(&ran.stdout), printed, "{case}");
    }
    Ok(())
}

/// A message may move a value that the program goes on to use: the message is computed only when
/// the program ends there.
#[test]
fn a_message_that_moves_leaves_the_value_whole() -> io::Result<()> {
    let program = r#"
def ended(name: Owned[str]) -> str:
    return name + "!"


def main() -> None:
    name = "ar" + "gon"
    for turn in range(3):
        assert turn < 2, ended(name)
        print(name)
"#;
    let directory = package("assertion-messages-moved", &[("main.byn", program)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output()?;
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "argon\nargon\n");
    assert_eq!(
        panic_report(&ran),
        "panic: assertion failed: argon!\n  --> main.byn:9:9\n"
    );
    Ok(())
}
