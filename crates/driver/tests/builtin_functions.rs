//! End-to-end tests of `@builtin` (decision 0072): where the mark fits, and the call of the
//! runtime a call of a marked function becomes.

use driver::{Profile, Session};

/// A session with `library` as the standard library's file `time`, which has none of its own,
/// and `program` as `main`.
fn session(library: &str, program: &str) -> Session {
    let mut session = Session::new();
    for (path, text) in [("<std>/time.byn", library), ("main.byn", program)] {
        let added = session.add_file(path, text.strip_prefix('\n').unwrap_or(text));
        assert!(added.is_ok(), "{path} was not added");
    }
    session
}

/// The errors of `library` and `program`, rendered and joined by blank lines.
fn check(library: &str, program: &str) -> String {
    let session = session(library, program);
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Two functions of the runtime, one of them private, and one in Baryon that calls it.
const LIBRARY: &str = r#"
@builtin
def ticks(step: int, name: str = "main") -> f64:
    """The ticks so far."""
    ...


@builtin
def _fill(numbers: InOut[Array[f64, 1]]) -> None: ...


def filled() -> Array[f64, 1]:
    """Two numbers."""
    numbers: Array[f64, 1] = Array.zeros(2)
    _fill(numbers)
    return numbers
"#;

/// A call becomes a call of the runtime's function, named by the module and the function
/// without its underscore, which the module declares and does not define.
#[test]
fn a_call_is_a_call_of_the_runtime() {
    let program = r"
import time


def main():
    print(time.ticks(3), time.ticks(step=4))
    print(time.filled()[0])
";
    let session = session(LIBRARY, program);
    assert!(session.check().is_empty());
    let module = session.compile(None, Profile::Debug).unwrap_or_default();
    let count = |text: &str| module.matches(text).count();
    assert_eq!(count("call double @baryon_rt_time_ticks("), 2, "{module}");
    assert_eq!(count("call void @baryon_rt_time_fill("), 1, "{module}");
    for name in ["ticks", "fill"] {
        let lines: Vec<&str> = module
            .lines()
            .filter(|line| line.contains(&format!("@baryon_rt_time_{name}(")))
            .filter(|line| !line.contains("call"))
            .collect();
        assert!(!lines.is_empty(), "{name}");
        assert!(
            lines.iter().all(|line| line.starts_with("declare")),
            "{lines:?}"
        );
    }
}

/// A call is checked against the signature as a call of any function is.
#[test]
fn a_call_is_checked_against_the_signature() {
    let program = r#"
import time


def main():
    print(time.ticks("a"))
"#;
    assert_eq!(
        check(LIBRARY, program),
        r#"error: `step` has type `i64`, found `str`
 --> main.byn:5:22
  |
5 |     print(time.ticks("a"))
  |                      ^^^ type `str`"#
    );
}

/// Each mark that does not fit is reported at its decorator: in a program's own file, on a
/// method, a generic function, an overload, one that raises, one with a type the runtime does
/// not take, and one with a body.
#[test]
fn marks_that_do_not_fit_are_errors() {
    let library = r"
class Clock(Struct):
    rate: f64

    @builtin
    def start(self) -> None: ...


@builtin
def generic[T: Float](x: T) -> T: ...


@builtin
def twice(x: int) -> int: ...


@builtin
def twice(x: f64) -> f64: ...


@builtin
def failing(x: int) -> Raises[int, ValueError]: ...


@builtin
def listed(x: list[int]) -> int: ...


@builtin
def written(x: int) -> int:
    return x
";
    let program = r"
import time


@builtin
def mine(x: int) -> int: ...


def main():
    print(mine(1))
";
    let errors = check(library, program);
    let found: Vec<&str> = errors
        .lines()
        .filter(|line| line.starts_with("error") || line.contains("-->"))
        .map(str::trim)
        .collect();
    let expected = [
        "error: a `@builtin` method or generic function is not built yet",
        "--> <std>/time.byn:4:5",
        "error: a `@builtin` method or generic function is not built yet",
        "--> <std>/time.byn:8:1",
        "error: an overloaded `@builtin` function is not built yet",
        "--> <std>/time.byn:12:1",
        "error: an overloaded `@builtin` function is not built yet",
        "--> <std>/time.byn:16:1",
        "error: a `@builtin` function cannot have `Raises`",
        "--> <std>/time.byn:20:1",
        "error: the runtime cannot take a parameter or give the result of this `@builtin` function",
        "--> <std>/time.byn:24:1",
        "error: a `@builtin` function's body is `...`",
        "--> <std>/time.byn:28:1",
        "error: `mine` can reach its end without returning a value",
        "--> main.byn:5:5",
        "error: `@builtin` is for the standard library",
        "--> main.byn:4:1",
    ];
    assert_eq!(found, expected);
}
