//! The `warnings` module (decision 0082, roadmap 1.7.23), built and run: `warn` with a built-in
//! or a program's own category, `simplefilter`, `filterwarnings` by message, category and line,
//! `resetwarnings`, `catch_warnings`, the default filters and `BARYON_WARNINGS` give the lines
//! Python 3.13.18 prints for the same program, without the source line Python adds under each,
//! and the `"error"` action panics where Python raises. The expected lines were printed by the
//! program below run as `main.py` with a `main()` call added at its end, with and without
//! `PYTHONWARNINGS` set to the value the second test gives `BARYON_WARNINGS`.

use super::{BARYON, baryon_build, build_runtime, package, panic_report, stderr};
use std::io;
use std::process::{Command, Output};

/// Builds [`PROGRAM`] as the package `name` and runs it with `BARYON_WARNINGS` set to
/// `environment`, or unset.
fn run(name: &str, environment: Option<&str>) -> io::Result<Output> {
    run_text(name, PROGRAM, environment)
}

/// [`run`] for another `program`.
fn run_text(name: &str, program: &str, environment: Option<&str>) -> io::Result<Output> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let mut command = Command::new(&executable);
    command.env_remove("BARYON_WARNINGS");
    if let Some(value) = environment {
        command.env("BARYON_WARNINGS", value);
    }
    command.output()
}

/// Every action and filter field once, with the default filters: a repeated warning shows once
/// per line and text, `DeprecationWarning` shows in `main` and `PendingDeprecationWarning` not
/// at all, a `catch_warnings` block puts the filters back, and the last warning panics.
#[test]
fn warnings_print_what_python_prints() {
    let run = run("warnings-python", None).unwrap();
    assert_eq!(run.status.code(), Some(101));
    assert_eq!(String::from_utf8_lossy(&run.stdout), "");
    assert_eq!(panic_report(&run), PYTHON);
}

/// `BARYON_WARNINGS` reads as `PYTHONWARNINGS` does, the last entry first: `UserWarning`s are
/// hidden and the first `FutureWarning` panics.
#[test]
fn the_environment_variable_adds_filters() {
    let run = run(
        "warnings-environment",
        Some("ignore::UserWarning,error::FutureWarning"),
    )
    .unwrap();
    assert_eq!(run.status.code(), Some(101));
    assert_eq!(panic_report(&run), ENVIRONMENT);
}

/// The program both tests build, line for line the Python program but for its last call.
const PROGRAM: &str = r#"import warnings


class ErfaWarning(Warning):
    """A dubious ERFA result."""


def convert(year: int) -> float:
    if year > 2028:
        warnings.warn(f"dubious year {year}", ErfaWarning)
    return 37.0


def repeat(times: int):
    for _ in range(times):
        warnings.warn("said three times")


def main():
    for year in [2020, 2030, 2031, 2030]:
        convert(year)
    repeat(3)
    warnings.warn("deprecated here", DeprecationWarning)
    warnings.warn("pending", PendingDeprecationWarning)
    warnings.warn("future", FutureWarning)
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        warnings.warn("hidden")
        convert(2040)
    warnings.warn("after the block")
    with warnings.catch_warnings():
        warnings.simplefilter("always", ErfaWarning)
        convert(2041)
        convert(2041)
    convert(2042)
    convert(2042)
    with warnings.catch_warnings():
        warnings.simplefilter("once")
        warnings.warn("once only", RuntimeWarning)
        warnings.warn("once only", RuntimeWarning)
    with warnings.catch_warnings():
        warnings.filterwarnings("ignore", message="SKIP")
        warnings.warn("skip me")
        warnings.warn("keep me, skip")
    with warnings.catch_warnings():
        warnings.filterwarnings("ignore", category=UserWarning, lineno=47)
        warnings.warn("line 47 hides")
        warnings.warn("line 48 shows")
    warnings.resetwarnings()
    warnings.warn("deprecated after reset", DeprecationWarning)
    warnings.filterwarnings("error", message="fatal")
    warnings.warn("fatal problem", RuntimeWarning)
    print("not reached")

"#;

/// What Python prints for [`PROGRAM`] with no `PYTHONWARNINGS`, source lines left out, and
/// Baryon's panic where Python's traceback ends with `RuntimeWarning: fatal problem`.
const PYTHON: &str = r#"main.byn:10: ErfaWarning: dubious year 2030
main.byn:10: ErfaWarning: dubious year 2031
main.byn:16: UserWarning: said three times
main.byn:23: DeprecationWarning: deprecated here
main.byn:25: FutureWarning: future
main.byn:30: UserWarning: after the block
main.byn:10: ErfaWarning: dubious year 2041
main.byn:10: ErfaWarning: dubious year 2041
main.byn:10: ErfaWarning: dubious year 2042
main.byn:39: RuntimeWarning: once only
main.byn:44: UserWarning: keep me, skip
main.byn:48: UserWarning: line 48 shows
main.byn:50: DeprecationWarning: deprecated after reset
panic: RuntimeWarning: fatal problem (a warning the "error" filter turned into an error)
  --> main.byn:52:5
"#;

/// What Python prints with `PYTHONWARNINGS=ignore::UserWarning,error::FutureWarning`.
const ENVIRONMENT: &str = r#"main.byn:10: ErfaWarning: dubious year 2030
main.byn:10: ErfaWarning: dubious year 2031
main.byn:23: DeprecationWarning: deprecated here
panic: FutureWarning: future (a warning the "error" filter turned into an error)
  --> main.byn:25:5
"#;

/// `catch_warnings(record=True)` keeps the warnings its filters would show, those of a block
/// inside it too, as Python does, and gives them by `records()` and by a loop, during the
/// block and after it, while a warning after the block prints. A block that does not record
/// gives none, `is_category` tests a record by a class, and a filter's tuple of categories
/// matches either. The runtime frees the log when the block's value goes, which the build tests
/// do not see; the program was run under Valgrind with no leak.
#[test]
fn recording_blocks_keep_their_warnings() {
    let directory = package("warnings-record", &[("main.byn", RECORDING)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output().unwrap();
    assert_eq!(run.status.code(), Some(0));
    assert_eq!(
        stderr(&run),
        "main.byn:16: UserWarning: shown after\nmain.byn:31: UserWarning: tuple shows\n"
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "2\n\
         first ErfaWarning main.byn 11\n\
         second UserWarning main.byn 12\n\
         inner UserWarning main.byn 15\n\
         True False True\n\
         False True True\n\
         False True True\n\
         3\n\
         0\n"
    );
}

/// The program of `recording_blocks_keep_their_warnings`.
const RECORDING: &str = r#"import warnings


class ErfaWarning(Warning):
    """A dubious ERFA result."""


def main():
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        warnings.warn("first", ErfaWarning)
        warnings.warn("second")
        print(len(caught.records()))
        with warnings.catch_warnings():
            warnings.warn("inner")
    warnings.warn("shown after")
    for w in caught:
        print(w.message, w.category, w.filename, w.lineno)
    for w in caught:
        print(
            warnings.is_category(w.category, ErfaWarning),
            warnings.is_category(w.category, UserWarning),
            warnings.is_category(w.category, Warning),
        )
    print(len(caught.records()))
    plain = warnings.catch_warnings()
    print(len(plain.records()))
    warnings.simplefilter("ignore", (ErfaWarning, RuntimeWarning))
    warnings.warn("tuple hides", ErfaWarning)
    warnings.warn("tuple hides too", RuntimeWarning)
    warnings.warn("tuple shows")
"#;

/// `-W` on `baryon run` and `baryon test` adds filters for the program's run, after those
/// `BARYON_WARNINGS` already holds, the last given winning, as Python's `-W` does.
#[test]
fn the_w_option_adds_filters_to_run_and_test() {
    build_runtime();
    let directory = package("warnings-option", &[("main.byn", OPTION)]).unwrap();
    let run = |arguments: &[&str]| {
        Command::new(BARYON)
            .args(arguments)
            .arg(directory.join("package"))
            .env("BARYON_WARNINGS", "ignore::UserWarning")
            .output()
            .unwrap()
    };
    let quiet = run(&["run"]);
    let drift = "main.byn:6: RuntimeWarning: drift\n";
    assert_eq!(
        (quiet.status.code(), stderr(&quiet).as_str()),
        (Some(0), drift)
    );
    let shown = run(&["run", "-W", "always", "-W", "error::RuntimeWarning"]);
    assert_eq!(shown.status.code(), Some(101));
    assert_eq!(
        panic_report(&shown),
        "main.byn:5: UserWarning: plain\n\
         panic: RuntimeWarning: drift (a warning the \"error\" filter turned into an error)\n\
         \u{20} --> main.byn:6:5\n"
    );
    let tested = run(&["test", "-W", "error::UserWarning"]);
    assert_eq!(tested.status.code(), Some(1));
    let report = String::from_utf8_lossy(&tested.stdout);
    assert!(report.contains("test main.warns ... FAILED"), "{report}");
    assert!(report.contains("panic: UserWarning: plain"), "{report}");
}

/// The program of `the_w_option_adds_filters_to_run_and_test`: a `main` for `run` and a test
/// for `test`, each issuing a `UserWarning`.
const OPTION: &str = r#"import warnings


def main():
    warnings.warn("plain")
    warnings.warn("drift", RuntimeWarning)


@test
def warns():
    warnings.warn("plain")
"#;

/// A call of a `@deprecated` function builds and runs as any call does, and `baryon build
/// -W error` stops at it with the warning; nothing is printed when the program runs.
#[test]
fn deprecated_calls_build_and_w_error_stops_them() {
    build_runtime();
    let directory = package("warnings-deprecated", &[("main.byn", DEPRECATION)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&run.stdout), "2.0\n");
    assert_eq!(stderr(&run), "");
    let refused = Command::new(BARYON)
        .args(["build", "-W", "error"])
        .arg(directory.join("package"))
        .arg(directory.join("refused"))
        .output()
        .unwrap();
    assert_eq!(refused.status.code(), Some(1));
    let text = stderr(&refused);
    assert!(
        text.starts_with("warning: `old` is deprecated: use `new`\n"),
        "{text}"
    );
    assert!(
        text.ends_with("baryon: `-W error` makes these warnings errors\n"),
        "{text}"
    );
}

/// `baryon build -W error` of a program with a warning and an error shows both. Before, it showed
/// the warning alone (#3877).
#[test]
fn w_error_shows_the_errors_too() {
    let text = format!("{DEPRECATION}    print(missing)\n");
    let directory = package("warnings-and-errors", &[("main.byn", &text)]).unwrap();
    let refused = Command::new(BARYON)
        .args(["build", "-W", "error"])
        .arg(directory.join("package"))
        .arg(directory.join("refused"))
        .output()
        .unwrap();
    assert_eq!(refused.status.code(), Some(1));
    let shown = stderr(&refused);
    for part in [
        "error: undefined name `missing`\n",
        "warning: `old` is deprecated: use `new`\n",
        "baryon: `-W error` makes these warnings errors\n",
    ] {
        assert!(shown.contains(part), "{shown}");
    }
}

/// The program of `deprecated_calls_build_and_w_error_stops_them`.
const DEPRECATION: &str = r#"from warnings import deprecated


@deprecated("use `new`")
def old(x: float) -> float:
    return x + 1.0


def main():
    print(old(1.0))
"#;

/// `stacklevel=2` blames the line that called the function, as Python does, through the
/// hidden argument each call passes (decision 0082, rule 2): from a top-level function, a
/// generic one at two types, a fallible one whether it returns or raises, a recursive one,
/// whose own call is its caller, and a method. The lines are what Python 3.13 prints for the
/// same program. It was also run under Valgrind, debug and release, with no error.
#[test]
fn stacklevel_two_names_the_callers_line() {
    let directory = package("warnings-caller", &[("main.byn", CALLER)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output().unwrap();
    assert_eq!(run.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "5\n20\n1.5\n3\n42\n0\n8\nbad\n"
    );
    assert_eq!(
        stderr(&run),
        "main.byn:42: SolverWarning: 20 steps\n\
         main.byn:43: UserWarning: generic\n\
         main.byn:44: UserWarning: generic\n\
         main.byn:45: UserWarning: parsing\n\
         main.byn:28: UserWarning: bottom\n\
         main.byn:48: UserWarning: refining\n\
         main.byn:50: UserWarning: parsing\n"
    );
}

/// A function that warns at its caller's line cannot be passed as a `Callable` yet: a call
/// through the value would not pass the hidden argument.
#[test]
fn a_function_that_warns_at_its_caller_is_not_a_value_yet() {
    let program = "import warnings\n\n\n\
                   def warner(x: float) -> float:\n    \
                   warnings.warn(\"at caller\", stacklevel=2)\n    return x\n\n\n\
                   def apply(f: Callable[[float], float], x: float) -> float:\n    \
                   return f(x)\n\n\n\
                   def main():\n    print(apply(warner, 1.0))\n";
    let directory = package("warnings-caller-value", &[("main.byn", program)]).unwrap();
    let (output, _) = baryon_build(&directory).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).starts_with(
            "error: the compiler cannot handle a function that warns at its caller's line as a \
             value yet\n  --> main.byn:14:17\n"
        ),
        "{}",
        stderr(&output)
    );
}

/// The program of `stacklevel_two_names_the_callers_line`.
const CALLER: &str = r#"import warnings


class SolverWarning(Warning):
    """A solver stopped early."""


def slow(steps: int) -> int:
    if steps > 10:
        warnings.warn(f"{steps} steps", SolverWarning, stacklevel=2)
    return steps


def scaled[T: Number](x: T) -> T:
    warnings.warn("generic", stacklevel=2)
    return x


def parse(text: str) -> Raises[int, ValueError]:
    warnings.warn("parsing", stacklevel=2)
    return int(text)


def countdown(n: int) -> int:
    if n == 0:
        warnings.warn("bottom", stacklevel=2)
        return 0
    return countdown(n - 1)


class Grid(Struct):
    n: int

    def refine(self) -> int:
        warnings.warn("refining", stacklevel=2)
        return self.n * 2


def main() -> Raises[None, ValueError]:
    warnings.simplefilter("always")
    print(slow(5))
    print(slow(20))
    print(scaled(1.5))
    print(scaled(3))
    print(parse("42"))
    print(countdown(2))
    g = Grid(4)
    print(g.refine())
    try:
        parse("x")
    except ValueError:
        print("bad")
"#;

/// A block that records gets a warning already shown before it, as in Python, and a warning
/// shown before the block shows again after it (roadmap 1.9.2125).
#[test]
fn a_block_catches_a_warning_already_shown() {
    let program = r#"import warnings


def fit(x: float) -> float:
    if x < 0.0:
        warnings.warn("negative input", RuntimeWarning)
    return x


def main():
    fit(-1.0)
    fit(-1.0)
    with warnings.catch_warnings(record=True) as caught:
        fit(-1.0)
        fit(-1.0)
    print(len(caught.records()))
    fit(-1.0)
"#;
    let run = run_text("warnings-caught-again", program, None).unwrap();
    assert_eq!(String::from_utf8_lossy(&run.stdout), "1\n");
    let line = "main.byn:6: RuntimeWarning: negative input\n";
    assert_eq!(stderr(&run), line.repeat(2));
}

/// A filter added again with `append=True` keeps its place, and a `module` filter matches the
/// start of a module's name, as in Python (roadmap 1.9.2126, 1.9.2127).
#[test]
fn filters_keep_their_place_and_match_the_start_of_a_module() {
    let program = r#"import warnings


def main():
    warnings.resetwarnings()
    warnings.simplefilter("always", UserWarning, append=True)
    warnings.simplefilter("ignore", append=True)
    warnings.simplefilter("always", UserWarning, append=True)
    warnings.warn("kept")
    warnings.filterwarnings("ignore", module="ma")
    warnings.warn("hidden")
"#;
    let run = run_text("warnings-places", program, None).unwrap();
    assert_eq!(stderr(&run), "main.byn:9: UserWarning: kept\n");
}

/// An entry of `BARYON_WARNINGS` that cannot be read is named once, in Python's words, and the
/// others count (roadmap 1.9.2129).
#[test]
fn an_entry_that_cannot_be_read_is_named() {
    let program = r#"import warnings


def main():
    warnings.warn("hidden")
    warnings.warn("shown", RuntimeWarning)
"#;
    let entries = "eror::RuntimeWarning,ignore::UserWarning,ignore::::x";
    let run = run_text("warnings-misspelt", program, Some(entries)).unwrap();
    assert_eq!(
        stderr(&run),
        "Invalid -W option ignored: invalid action: 'eror'\n\
         Invalid -W option ignored: invalid lineno 'x'\n\
         main.byn:6: RuntimeWarning: shown\n"
    );
}

/// A filter for a line no file has matches nothing, and one for a negative line stops the program
/// with Python's message, for both functions that take a line (issue #2285).
#[test]
fn a_filter_for_a_line_that_cannot_be_is_not_one_for_every_line() {
    let program = |call: &str| {
        format!("import warnings\n\n\ndef main():\n    {call}\n    warnings.warn(\"shown\")\n")
    };
    let far = program(r#"warnings.filterwarnings("ignore", lineno=1000000000000)"#);
    let run = run_text("warnings-far-line", &far, None).unwrap();
    assert_eq!(stderr(&run), "main.byn:6: UserWarning: shown\n");
    for call in ["filterwarnings", "simplefilter"] {
        let negative = program(&format!(r#"warnings.{call}("ignore", lineno=-1)"#));
        let run = run_text(&format!("warnings-negative-{call}"), &negative, None).unwrap();
        assert_eq!(run.status.code(), Some(101));
        assert_eq!(
            panic_report(&run),
            "panic: lineno must be an int >= 0\n  --> main.byn:5:5\n"
        );
    }
}
