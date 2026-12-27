//! Errors and panics in built programs: errors raised, passed on and caught, an error that ends
//! `main`, and the backtrace a panic prints.

use super::{
    BACKTRACE, BARYON, baryon_build, build_runtime, error_report, package, panic_report, stderr,
};
use std::process::Command;

/// Errors end to end (decision 0005): functions that raise, a call whose error passes on to its
/// caller, and `except` clauses that catch each error type and read its field. The last
/// `assert` fails on purpose, so the test sees every earlier one pass.
#[test]
fn errors_are_raised_passed_on_and_caught() {
    let program = "\
class ParseError(Exception):
    position: i64


class RangeError(Exception):
    value: f64


def parse(x: i64) -> Raises[f64, ParseError]:
    if x < 0:
        raise ParseError(x)
    return f64(x) / 2.0


def checked(x: f64) -> Raises[f64, ParseError | RangeError]:
    if x > 100.0:
        raise RangeError(x)
    return x


def chain(x: i64) -> Raises[f64, ParseError | RangeError]:
    return checked(parse(x))


def handled(x: i64) -> f64:
    try:
        value = chain(x)
    except ParseError as error:
        value = f64(error.position)
    except RangeError as problem:
        value = -problem.value
    return value


def main():
    assert handled(10) == 5.0
    assert handled(-3) == -3.0
    assert handled(400) == -200.0
    assert handled(4) == 3.0, \"last\"
";
    let directory = package("errors", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(
        panic_report(&ran),
        "panic: assertion failed: last\n  --> main.byn:39:5\n"
    );
}

/// Two `except` clauses of one `try`, and a nested `try` inside the first, each bind `error` to
/// their own error type, as Python allows: the name belongs to its clause (roadmap 1.9.32).
/// Before, the checker gave `error` one type for the whole function and rejected the second.
#[test]
fn except_clauses_reuse_one_name() {
    let program = "\
class Negative(Exception):
    value: f64


def parse(text: str) -> Raises[f64, ValueError | Negative]:
    value = float(text)
    if value < 0.0:
        raise Negative(value)
    return value


def main():
    for text in [\"1.5\", \"-2.0\", \"heavy\"]:
        try:
            print(parse(text))
        except Negative as error:
            try:
                float(\"x\")
            except ValueError as error:
                print(\"inner:\", error.message)
            print(\"negative:\", error.value)
        except ValueError as error:
            print(\"not a number:\", error.message)
";
    let directory = package("except_names", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert!(ran.status.success(), "{ran:?}");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "1.5\n\
         inner: could not convert string to float: 'x'\n\
         negative: -2.0\n\
         not a number: could not convert string to float: 'heavy'\n"
    );
}

/// An error that reaches the end of `main` is printed to standard error with its type and fields,
/// and the program exits with status 1 (the reference, "Errors"). The second error of the list
/// is raised, so the report picks it by its position.
#[test]
fn errors_that_end_main_are_reported() {
    let program = "\
class ConfigError(Exception):
    line: i64
    strict: bool


class LimitError(Exception):
    code: u8
    limit: f64


def load(n: i64) -> Raises[f64, ConfigError | LimitError]:
    if n < 0:
        raise ConfigError(n, True)
    if n > 10:
        raise LimitError(u8(n), 10.0)
    return f64(n)


def main() -> Raises[None, ConfigError | LimitError]:
    print(\"loaded\", load(3))
    print(\"loaded\", load(12))
    print(\"unreachable\")
";
    let directory = package("main_raises", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "loaded 3.0\n");
    assert_eq!(
        error_report(&ran),
        "error: LimitError(code=12, limit=10.0)\n"
    );
    assert_eq!(ran.status.code(), Some(1));
}

/// An error that ends `main` is freed once it is printed (roadmap 1.9.194, Neon's 1.9.977): its
/// `str` field, built at run time, was left allocated at the exit. Under Valgrind, where there
/// is one, nothing is lost.
#[test]
fn an_error_that_ends_main_is_freed() {
    let program = "\
class Oops(Exception):
    what: str


def risky(n: i64) -> Raises[i64, Oops]:
    if n > 2:
        raise Oops(f\"bad {n} of {n * 10}\")
    return n


def main() -> Raises[None, Oops]:
    print(risky(1))
    print(risky(3))
";
    let directory = package("main_raises_freed", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let mut command = valgrind().unwrap_or_else(|| Command::new(&program));
    if command.get_program() == "valgrind" {
        command.arg(&program);
    }
    let ran = command.output().unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "1\n");
    assert_eq!(error_report(&ran), "error: Oops(what='bad 3 of 30')\n");
    assert_eq!(ran.status.code(), Some(1));
}

/// Valgrind set to fail on an error or a lost block, when it can run here.
fn valgrind() -> Option<Command> {
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    there.then(|| {
        let mut command = Command::new("valgrind");
        command.args([
            "--quiet",
            "--error-exitcode=99",
            "--leak-check=full",
            "--errors-for-leak-kinds=definite",
            "--show-leak-kinds=definite",
        ]);
        command
    })
}

/// `break` and `continue` out of an `except` clause free the error it caught, named or not
/// (roadmap 1.9.170, issue #839): the clause with no name kept the error in a temporary that
/// only the clause's own end dropped. A loop variable that owns text, left by `break`, stays
/// clean too, since `break` now drops every temporary inside the loop.
#[test]
fn leaving_an_except_clause_by_break_or_continue_frees_the_error() {
    let program = "\
class F(Exception):
    xs: list[str]


def fail(n: i64) -> Raises[str, F]:
    raise F([f\"heap {n}\".upper()])


def main():
    for i in range(3):
        try:
            print(fail(i))
        except F:
            continue
    for i in range(3):
        try:
            print(fail(i))
        except F:
            break
    for i in range(3):
        try:
            print(fail(i))
        except F as error:
            print(error.xs[0])
            break
    for i in range(3):
        word = f\"case {i}\"
        if word == \"case 1\":
            print(word)
            break
    print(\"done\")
";
    let directory = package("except_break_freed", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let mut command = valgrind().unwrap_or_else(|| Command::new(&program));
    if command.get_program() == "valgrind" {
        command.arg(&program);
    }
    let ran = command.output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "HEAP 0\ncase 1\ndone\n"
    );
    assert_eq!(ran.status.code(), Some(0));
}

/// An `except` that names one type twice catches it once, so the name has that type and the
/// error is freed once (roadmap 1.9.351): the checker read `e` as one of several types, and
/// once it did not, lowering still laid `e` out as a union of two, which read a wild length.
#[test]
fn an_except_naming_a_type_twice_catches_it_once() {
    let program = "\
class Big(Exception):
    text: str


def main():
    try:
        raise Big(f\"big {1}\")
    except (Big, Big) as e:
        print(e.text)
    try:
        raise Big(f\"again {2}\")
    except (Big, Big):
        print(\"plain\")
";
    let directory = package("except_twice", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let mut command = valgrind().unwrap_or_else(|| Command::new(&program));
    if command.get_program() == "valgrind" {
        command.arg(&program);
    }
    let ran = command.output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "big 1\nplain\n");
    assert_eq!(ran.status.code(), Some(0));
}

/// An unpacking assignment whose target's index or key raises, at each of nine forms: a list
/// element after or before a name, among three targets, from a returned tuple, from a local
/// tuple, nested, after another element, a dict entry and a struct's list. The parts not yet
/// stored are freed on the way out (issue #927); they leaked when the unpacked value was
/// marked to be dropped only after its targets.
const UNPACKING: &str = r#"class E(Exception):
    what: str


class Holder(Struct):
    name: str
    names: list[str]


def name(k: i64) -> str:
    return f"name{k}"


def slot(k: i64) -> Raises[i64, E]:
    if k > 2:
        raise E(f"no slot {k}")
    return k


def pair(k: i64) -> tuple[str, str]:
    return (name(k), name(k + 1))


def at(form: i64, which: i64, k: i64) -> i64:
    if form == which:
        return k
    return 2


def unpack(form: i64, k: i64) -> Raises[str, E]:
    names = [name(0), name(1), name(2)]
    first = name(3)
    first, names[slot(at(form, 1, k))] = name(4), name(5)
    names[slot(at(form, 2, k))], first = name(6), name(7)
    first, names[slot(at(form, 3, k))], last = name(8), name(9), name(10)
    first, names[slot(at(form, 4, k))] = pair(11)
    both = (name(13), name(14))
    first, names[slot(at(form, 5, k))] = both
    first, (last, names[slot(at(form, 6, k))]) = name(15), (name(16), name(17))
    names[slot(1)], names[slot(at(form, 7, k))] = name(18), name(19)
    table = {name(0): name(0)}
    first, table[f"name{slot(at(form, 8, k)) - 2}"] = name(20), name(21)
    holder = Holder(name(22), [name(23)])
    holder.name, holder.names[slot(at(form, 9, k)) - 2] = name(24), name(25)
    return f"{first} {last} {names} {len(table)} {holder.name} {holder.names}"


def main():
    for form in range(10):
        try:
            print(unpack(form, form + 2))
        except E as error:
            print(error.what)
"#;

#[test]
fn unpacking_into_a_target_that_raises_frees_the_rest() {
    let directory = package("unpacking_raises", &[("main.byn", UNPACKING)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let mut command = valgrind().unwrap_or_else(|| Command::new(&program));
    if command.get_program() == "valgrind" {
        command.arg(&program);
    }
    let ran = command.output().unwrap();
    assert_eq!(stderr(&ran), "");
    let expected = "\
name20 name16 ['name0', 'name18', 'name19'] 1 name24 ['name25']
no slot 3
no slot 4
no slot 5
no slot 6
no slot 7
no slot 8
no slot 9
no slot 10
no slot 11
";
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    assert_eq!(ran.status.code(), Some(0));
}

/// A release build's backtrace names the line of the check that failed when LLVM could join it
/// with the ones beside it, and keeps a caller whose two calls LLVM did join.
#[test]
fn a_release_build_keeps_its_backtraces() {
    let checks = "\
import sys


def main():
    n = len(sys.argv)
    values: Array[f64, 1] = Array.zeros(2)
    total = values[n]
    total += values[n + 1]
    total += values[n + 2]
    print(total)
";
    let calls = "\
import sys


def deep(values: Array[f64, 1], n: i64) -> f64:
    if n > 40:
        return deep(values, n - 2) + deep(values, n - 1)
    total = 0.0
    for i in range(n):
        total += values[n - i]
    return total


def main():
    n = len(sys.argv)
    values: Array[f64, 1] = Array.zeros(4)
    total = 0.0
    if n == 5:
        total = deep(values, n + 1)
    elif n == 7:
        total = deep(values, n + 3)
    else:
        total = deep(values, n + 4)
    print(total)
";
    build_runtime();
    for (name, program, function, line) in [
        ("release_checks", checks, "main.main", 8),
        ("release_calls", calls, "main.deep", 9),
    ] {
        let directory = package(name, &[("main.byn", program)]).unwrap();
        let ran = Command::new(BARYON)
            .args(["run", "--release"])
            .arg(directory.join("package"))
            .output()
            .unwrap();
        assert_eq!(ran.status.code(), Some(101));
        let report = stderr(&ran);
        let (_, backtrace) = report
            .split_once(BACKTRACE)
            .expect("the panic has a backtrace");
        let (backtrace, _) = backtrace.split_once("note: ").expect("the note comes last");
        let frames: Vec<&str> = backtrace.lines().map(str::trim).collect();
        assert!(frames[0].starts_with("main.main at "), "{report}");
        let last = frames.last().unwrap();
        assert!(last.starts_with(&format!("{function} at ")), "{report}");
        assert!(last.contains(&format!("main.byn:{line}:")), "{report}");
    }
}

/// A panic in the body of a `prange` loop ends the list with the body, at the failed check's line, in
/// a debug build and in a release build, which puts the body into the function that runs a chunk of
/// the loop; that function is not in the list. The callers are when their own thread ran the chunk.
#[test]
fn a_panic_in_a_parallel_loop_keeps_its_line() {
    let program = "\
import sys


def many(n: int) -> f64:
    t: Array[f64, 1] = Array.zeros(50)
    for i in prange(50):
        t[i] = [1.0, 2.0][i + n]
    return t[0]


def main():
    print(many(len(sys.argv) + 1))
";
    build_runtime();
    let directory = package("parallel_backtrace", &[("main.byn", program)]).unwrap();
    for mode in [&[][..], &["--release"][..]] {
        let ran = Command::new(BARYON)
            .arg("run")
            .args(mode)
            .arg(directory.join("package"))
            .output()
            .unwrap();
        assert_eq!(ran.status.code(), Some(101));
        let report = stderr(&ran);
        let (_, backtrace) = report
            .split_once(BACKTRACE)
            .expect("the panic has a backtrace");
        let (backtrace, _) = backtrace.split_once("note: ").expect("the note comes last");
        let last = backtrace.lines().last().unwrap().trim();
        assert!(last.starts_with("main.many.body0 at "), "{report}");
        assert!(last.ends_with("main.byn:7:27"), "{report}");
        assert!(!backtrace.contains(".chunk"), "{report}");
    }
}

/// A panic ends its report with the `.byn` frames that led to it, most recent last, each with
/// its function and source position, read from the line tables (roadmap 1.12.3). Inlined calls
/// keep their frames, and the runtime's own frames are left out.
#[test]
fn panics_print_a_backtrace_of_baryon_frames() {
    let program = "\
def pick(values: Array[f64, 1], i: i64) -> f64:
    return values[i]


def total(n: i64) -> f64:
    values: Array[f64, 1] = Array.zeros(n)
    return pick(values, n)


def main():
    print(total(4))
";
    let directory = package("backtrace", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(ran.status.code(), Some(101));
    let root = directory.join("package").canonicalize().unwrap();
    let file = root.join("main.byn").display().to_string();
    assert_eq!(
        stderr(&ran),
        format!(
            "panic: index 4 is out of range for dimension 0 of length 4\n  \
             --> main.byn:2:19\n\
             {BACKTRACE}  \
             main.main at {file}:11:11\n  \
             main.total at {file}:7:12\n  \
             main.pick at {file}:2:19\n\
             note: the indices go from 0 to 3\n"
        )
    );
}
