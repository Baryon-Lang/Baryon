//! `__del__` built and run (decision 0063): it runs once for each value, when the value is
//! dropped, before the value's fields are dropped, and an error that escapes it prints and
//! panics. The ownership sweep's `destructor` kinds run the same drops under Valgrind through
//! every site.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// Every way a value is dropped: at the end of its function, on an early `return`, when an
/// error leaves the function, as a list's element, as another struct's field, when its
/// variable is given a new value, as a temporary nothing keeps, and after a borrow, which does
/// not drop it.
const DROPS: &str = "\
class Log(Struct):
    name: str
    lines: list[str]

    def __del__(self: InOut[Self]):
        print(f\"del {self.name} {len(self.lines)}\")


class Plain(Struct):
    tag: int

    def __del__(self: InOut[Self]):
        print(f\"del plain {self.tag}\")


class Outer(Struct):
    inner: Log
    other: Plain

    def __del__(self: InOut[Self]):
        print(\"del outer\")


def make(name: str) -> Log:
    return Log(name.copy(), [\"a\"])


def early(flag: bool) -> int:
    log = make(\"early\")
    if flag:
        return 1
    return 2


def raising() -> Raises[None, ValueError]:
    log = make(\"raise\")
    raise ValueError(\"boom\")


def take(log: Log):
    print(f\"took {log.name}\")


def main():
    a = make(\"scope\")
    early(True)
    try:
        raising()
    except ValueError:
        print(\"caught\")
    items = [make(\"one\"), make(\"two\")]
    print(len(items))
    b = make(\"moved\")
    take(b)
    p = Plain(7)
    o = Outer(make(\"inner\"), Plain(8))
    a = make(\"replacement\")
    make(\"temporary\")
    print(\"end of main\")
";

/// A value moved into a function and back runs `__del__` once, where its last owner drops it,
/// and so does one held in an optional or a tuple.
const MOVES: &str = "\
class Log(Struct):
    name: str

    def __del__(self: InOut[Self]):
        print(f\"del {self.name}\")


class Bad(Struct):
    name: str

    def __del__(self: InOut[Self]) -> Raises[None, ValueError]:
        if self.name == \"bad\":
            raise ValueError(\"cannot finish\")
        print(f\"del {self.name}\")


def keep(log: Owned[Log]) -> Log:
    print(\"kept\")
    return log


def main():
    a = Log(\"moved\")
    b = keep(a)
    maybe: Log | None = Log(\"optional\")
    t = (Log(\"tuple\"), 3)
    g = Bad(\"good\")
    print(\"end\")
";

/// A `__del__` that raises prints the error as an uncaught error is printed, then panics.
const RAISES: &str = "\
class Bad(Struct):
    name: str

    def __del__(self: InOut[Self]) -> Raises[None, ValueError]:
        if self.name == \"bad\":
            raise ValueError(\"cannot finish\")
        print(f\"del {self.name}\")


def main():
    g = Bad(\"good\")
    h = Bad(\"bad\")
    print(\"end\")
";

/// `__del__` runs at every drop, once, outer value first, variables last declared first.
#[test]
fn del_runs_once_at_every_drop() {
    prints(
        "destructors-drops",
        DROPS,
        "\
del early 1
del raise 1
caught
2
took moved
del scope 1
del temporary 1
end of main
del outer
del inner 1
del plain 8
del plain 7
del moved 1
del one 1
del two 1
del replacement 1
",
    )
    .unwrap();
}

/// A moved value runs `__del__` once, at its last owner.
#[test]
fn a_moved_value_runs_del_once() {
    prints(
        "destructors-moves",
        MOVES,
        "\
kept
end
del good
del tuple
del optional
del moved
",
    )
    .unwrap();
}

/// A value with a field stored in the same function, dropped where it is only maybe alive
/// (roadmap 1.9.172): moved on one branch, first given a value inside an `if`, given a new one
/// in a loop, and one level down. The field store made the field a path of its own, so the
/// drop was split into field drops and `__del__` never ran.
const STORED: &str = "\
class Log(Struct):
    name: str
    lines: list[str]

    def __del__(self: InOut[Self]):
        print(\"flush\", self.name, len(self.lines))


class Job(Struct):
    log: Log
    id: i64


def archive(log: Owned[Log]):
    print(\"archived\", log.name)


def run(keep: bool):
    log = Log(\"run.log\", [])
    log.name = \"run-2.log\"
    if keep:
        archive(log)
    print(\"end of run\")


def branch(make: bool):
    if make:
        log = Log(\"b.log\", [])
        log.name += \"!\"
        print(\"made\", log.name)


def again():
    for k in range(2):
        log = Log(f\"l{k}\", [])
        log.name += \"+\"


def nested(keep: bool):
    job = Job(Log(\"j.log\", []), 1)
    job.log.name += \"2\"
    if keep:
        archive(job.log)
    print(\"end of nested\")


def main():
    run(False)
    run(True)
    branch(True)
    branch(False)
    again()
    nested(False)
    nested(True)
";

/// [`STORED`]: `__del__` runs once for every value, on every path.
#[test]
fn a_stored_field_keeps_del_on_a_maybe_alive_value() {
    prints(
        "destructors-stored",
        STORED,
        "\
end of run
flush run-2.log 0
archived run-2.log
flush run-2.log 0
end of run
made b.log!
flush b.log! 0
flush l0+ 0
flush l1+ 0
end of nested
flush j.log2 0
archived j.log2
flush j.log2 0
end of nested
",
    )
    .unwrap();
}

/// An error from `__del__` is printed, then the program panics naming the class; values
/// dropped after it never run theirs.
#[test]
fn an_error_from_del_panics() {
    let directory = package("destructors-raises", &[("main.byn", RAISES)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "end\n");
    assert_eq!(ran.status.code(), Some(101));
    assert_eq!(
        panic_report(&ran),
        "error: ValueError: cannot finish\n\
         panic: `Bad.__del__` raised the error above when its value was dropped\n\
         \x20 --> main.byn:10:1\n"
    );
}

/// Five values freed before a class with `__del__` at each of six ways out of `find`, which the
/// second argument picks.
const MANY_EXITS: &str = "\
import sys


class Window(Struct):
    name: str

    def __del__(self: InOut[Self]) -> Raises[None, ValueError]:
        if self.name == \"bad\":
            raise ValueError(\"cannot close\")
        print(f\"closed {self.name}\")


def find(name: str, which: int) -> Raises[int, ValueError]:
    window = Window(name.copy())
    a = [f\"a{which}\"]
    b = [f\"b{which}\"]
    c = [f\"c{which}\"]
    d = [f\"d{which}\"]
    e = [f\"e{which}\"]
    if which == 0:
        return len(a)
    if which == 1:
        return len(b) + 1
    if which == 2:
        return len(c) + 2
    if which == 3:
        raise ValueError(d[0].copy())
    for i in range(10):
        if i == which:
            return len(e) + i
    raise ValueError(e[0].copy())


def main():
    try:
        which = int(sys.argv[2])
        print(find(sys.argv[1], which))
    except ValueError as error:
        print(error)
";

/// The drops before the `__del__` are shared between the exits (roadmap 2.78), and a panic in it
/// still names the line of the exit that was taken.
#[test]
fn a_panic_in_del_names_the_exit_that_was_taken() {
    let directory = package("destructors-many-exits", &[("main.byn", MANY_EXITS)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = |name: &str, which: &str| {
        let mut command = Command::new(&program);
        command.args([name, which]).output().unwrap()
    };
    for (which, printed, place) in [
        ("0", "1", "21:9"),
        ("1", "2", "23:9"),
        ("2", "3", "25:9"),
        ("3", "d3", "27:9"),
        ("4", "5", "30:13"),
        ("20", "e20", "31:5"),
    ] {
        let ran = run("fine", which);
        assert_eq!(
            String::from_utf8_lossy(&ran.stdout),
            format!("closed fine\n{printed}\n")
        );
        assert_eq!(
            panic_report(&run("bad", which)),
            format!(
                "error: ValueError: cannot close\n\
                 panic: `Window.__del__` raised the error above when its value was dropped\n\
                 \x20 --> main.byn:{place}\n"
            )
        );
    }
}

/// A ball thrown upward, with and without drag, recorded in a log whose `__del__` reports it
/// when `fly` returns (decision 0063). Python, running the same steps, prints the same numbers.
#[test]
fn flight_log_builds_and_runs() {
    prints(
        "example-flight-log",
        include_str!("../../../../docs/examples/flight_log.byn"),
        "vacuum: 4076 samples, highest 20.3774 m\n\
         landed after 4.077 s, exactly 4.077 s without drag\n\
         air: 3487 samples, highest 14.8952 m\n\
         landed after 3.488 s with drag\n",
    )
    .unwrap();
}
