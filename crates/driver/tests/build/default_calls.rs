//! Calls that take type arguments from a class's `@default_types`, where the type arguments own
//! memory (roadmap 1.9.2014 and 1.9.2015, issues #1905 and #1906). Filling the open type
//! parameters dropped the check of the others against their bounds, so a `list[str]` reached a
//! class bound by `Copy`, was copied bit for bit and freed twice. The checker's messages are
//! tested in `tests/default_types.rs`; here the calls it accepts run clean under Valgrind.
use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// A `list[str]` and a `str` as the type argument the arguments fix, beside one the default
/// fills: through `__init__`, by position, by keyword and with a list that stays open; through
/// class functions; at the defaults alone; and nested in one another's arguments. Every value
/// is freed once, and an `Owned` argument is moved once.
#[test]
fn calls_filled_by_defaults_own_and_free_each_value_once() {
    assert_eq!(memchecked("default-calls", PROGRAM).unwrap(), PRINTED);
}

/// A quantity given in another unit is converted once to its parameter's unit, whether the
/// arguments fix the other type parameter, leave it open as `[]` does, so the call is checked
/// again, or the function is an ordinary generic one, which refused it.
#[test]
fn a_quantity_beside_a_type_parameter_is_converted_once() {
    let program = r"
from astrobaryon import units as u


@default_types(f64, i64)
class Placed[A, B](Struct):
    items: list[A]
    distance: Quantity[u.pc]
    more: list[B]

    def __init__(self, items: Owned[list[A]], distance: Quantity[u.pc]):
        self.items = items
        self.distance = distance
        self.more = []


def second[T](x: T, distance: Quantity[u.pc]) -> Quantity[u.pc]:
    return distance


def main():
    print(Placed([1.5], 2.0 * u.kpc).distance)
    print(Placed([], 2.0 * u.kpc).distance)
    print(Placed([], second(1, 2.0 * u.kpc)).distance)
";
    assert_eq!(
        memchecked("default-calls-units", program).unwrap(),
        "2000.0 pc\n2000.0 pc\n2000.0 pc\n"
    );
}

/// Builds `program` as package `name`, runs it under Valgrind where there is one, checks that
/// it ran cleanly and returns what it printed.
///
/// # Errors
///
/// When the package cannot be written or a program cannot be started.
fn memchecked(name: &str, program: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let ran = if there {
        Command::new("valgrind")
            .args([
                "--quiet",
                "--error-exitcode=99",
                "--leak-check=full",
                "--errors-for-leak-kinds=definite",
                "--show-leak-kinds=definite",
            ])
            .arg(&executable)
            .output()?
    } else {
        Command::new(&executable).output()?
    };
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// The program of [`calls_filled_by_defaults_own_and_free_each_value_once`].
const PROGRAM: &str = r#"
@default_types(str, list[str])
class Two[A, B](Struct):
    first: A
    more: list[B]
    n: i64

    def __init__(self, first: Owned[A], more: Owned[list[B]], n: i64):
        self.first = first
        self.more = more
        self.n = n

    def of(first: Owned[A], n: i64) -> Two[A, B]:
        return Two[A, B](first, [], n)

    def size(first: list[A], more: list[B]) -> i64:
        return len(first) + len(more)


@default_types(list[str])
class One[B](Struct):
    n: i64
    bs: list[B]

    def __init__(self, n: i64):
        self.n = n
        self.bs = []

    def add(self: InOut[One[B]], b: Owned[B]):
        self.bs.append(b)

    def counted(n: i64) -> One[B]:
        return One[B](n)


def words(text: str) -> list[str]:
    return [text + "!", text + "?"]


def main():
    given = words("a")
    placed = Two(given, [], 0)
    print(placed.first[0], len(placed.more))
    named = Two(n=3, more=[], first=words("b"))
    print(named.first[1], named.n)
    empty = Two(words("c"), [], 4)
    print(empty.first[0], len(empty.more), empty.n)
    made = Two.of(words("d"), One(5).n)
    print(made.first[1], made.n)
    print(Two.size(words("e"), []))
    one = One(One(One.counted(One(6).n).n).n + len(words("f")))
    one.add(words("g"))
    print(one.bs[0][1], one.n)
"#;

/// What [`PROGRAM`] prints.
const PRINTED: &str = "\
a! 0
b? 3
c! 0 4
d? 5
2
g? 8
";

/// Twenty calls, each an argument of the next beside an empty list or a `None`, check in one
/// pass (roadmap 1.9.2051, issue #1960): each level checked the ones inside it twice, 48 s at 18
/// levels.
#[test]
fn calls_nested_beside_an_empty_list_check_once() {
    let calls =
        |open: &str| (0..20).fold(String::from("1"), |inner, _| format!("{open}, {inner}).n"));
    let program = format!(
        "\
@default_types(f64)
class One[B](Struct):
    bs: list[B]
    n: i64

    def __init__(self, bs: Owned[list[B]], n: i64):
        self.bs = bs
        self.n = n

    def of(b: B | None, n: i64) -> One[B]:
        return One[B]([], n + 1)


def main():
    print({})
    print({})
",
        calls("One([]"),
        calls("One.of(None"),
    );
    prints("default-calls-nested-empty", &program, "1\n21\n").unwrap();
}
