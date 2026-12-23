//! Names that stand for no value, used as one: a built-in type or function, a module and an alias
//! of a type (issue #2295, roadmap 1.9.2146), and attributes that a list, a dict, a function or a
//! class does not have (issue #2337, roadmap 1.9.1438). `baryon check` said nothing about them, and
//! the build then stopped with an error about the compiler.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// The declarations the programs share.
const START: &str = "\
import math


class Pair[T](Struct):
    a: T


class Gate(Struct):
    n: i64

    def twice(self) -> i64:
        return self.n * 2


Pairs = Pair[i64]
LIMIT: Final = 3


def half(x: i64) -> i64:
    return x // 2


def main():
    xs = [1.0, 2.0]
    d = {\"a\": 1}
";

/// Checks `main.byn`, [`START`] with `line` as the last of `main`, and returns every diagnostic,
/// rendered and joined by blank lines.
fn check(line: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", format!("{START}    {line}\n")) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Asserts that `line` gives one error, whose first line is `message` and whose note is `note`.
fn refused(line: &str, message: &str, note: &str) {
    let report = check(line);
    assert_eq!(report.lines().next(), Some(message), "{line}: {report}");
    assert_eq!(report.matches("error:").count(), 1, "{line}: {report}");
    assert!(report.contains(note), "{line}: {report}");
}

/// The error points at the name and says what to write.
#[test]
fn a_built_in_type_as_an_argument_is_refused() {
    assert_eq!(
        check("print(half(i64))"),
        "\
error: the type `i64` cannot be used as a value yet
  --> main.byn:26:16
   |
26 |     print(half(i64))
   |                ^^^ a type, not called
   = note: call it to convert a value: `i64(x)`"
    );
}

/// Each kind of name has its own words, wherever the value is used.
#[test]
fn names_without_a_value_are_refused() {
    refused(
        "print(half(len))",
        "error: the built-in name `len` cannot be used as a value yet",
        "call it, `len(...)`, or pass a function of your own that does",
    );
    refused(
        "print(half(list[i64]))",
        "error: the type `list[i64]` cannot be used as a value yet",
        "write it where a type goes, as in `x: list[i64]`",
    );
    refused(
        "print(half(math))",
        "error: the module `math` cannot be used as a value",
        "name something in it: `math.NAME`",
    );
    refused(
        "print(half(Pairs))",
        "error: the type `Pairs` cannot be used as a value yet",
        "an alias of a struct is called to build a value: `Pairs(...)`",
    );
    refused(
        "print(i64 is None)",
        "error: the type `i64` cannot be used as a value yet",
        "call it to convert a value: `i64(x)`",
    );
}

/// An attribute that nothing defines, read or stored to.
#[test]
fn attributes_that_do_not_exist_are_refused() {
    let list = "a list has methods, which are called, and no attributes";
    let field = "error: the field `n` is read off a value of `Gate`";
    let build = "each value has its own: build one, `Gate(...)`, first";
    for (line, message, note) in [
        (
            "print(xs.shape[0])",
            "error: `list[f64]` has no attribute `shape`",
            list,
        ),
        (
            "print(xs.append)",
            "error: `list[f64]` has no attribute `append`",
            list,
        ),
        (
            "xs.size = 3",
            "error: `list[f64]` has no attribute `size`",
            list,
        ),
        (
            "print(d.a)",
            "error: `dict[str, i64]` has no attribute `a`",
            "read the value of a key with `d[key]`",
        ),
        (
            "print(half.name)",
            "error: `half` has no attribute `name`",
            "",
        ),
        (
            "print(LIMIT.real)",
            "error: `LIMIT` has no attribute `real`",
            "",
        ),
        (
            "print(Gate.zork)",
            "error: `Gate` has no field or method `zork`",
            "",
        ),
        ("print(Gate.n)", field, build),
        ("Gate.n = 3", field, build),
    ] {
        refused(line, message, note);
    }
}

/// Where a type or a module is named and not used as a value, nothing changes.
#[test]
fn names_in_their_own_places_pass() {
    for line in [
        "print(Pairs(3).a, math.pi, i64(2.5), Gate(1).twice())",
        "print(Array(xs).astype(f32), Array.zeros(3, i64))",
        "a = Array(xs)\n    with unsafe:\n        print(a.unchecked[0])",
    ] {
        assert_eq!(check(line), "", "{line}");
    }
}
