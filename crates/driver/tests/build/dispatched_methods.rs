//! Methods chosen by the receiver's type, built and run under the test harness: a dunder
//! method declared once per receiver type, a method called on a union member with type
//! arguments, and a callable field promoted from an embedded struct (roadmap 1.9.853,
//! 1.9.890 and 1.9.933). Each was a memory-safety bug Neon found, where lowering called the
//! wrong method or passed the wrong receiver.

use crate::{baryon_build, package, panic_report, program_command, stderr};
use std::io;

/// Builds the one-file package `name` from `text`, runs it, and returns what it printed, its
/// exit code and its panic report, after checking that the build succeeded.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
fn run(name: &str, text: &str) -> io::Result<(String, Option<i32>, String)> {
    let directory = package(name, &[("main.byn", text)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).output()?;
    Ok((
        String::from_utf8_lossy(&ran.stdout).into_owned(),
        ran.status.code(),
        panic_report(&ran),
    ))
}

/// `__enter__`, `__exit__` and `__next__` declared once per receiver type, `self: Gate[str]`
/// and `self: Gate[i64]`, run the one for the value's type (roadmap 1.9.933, Neon's issue
/// #1289): lowering took the first declared, and read an `i64` as a `str`.
#[test]
fn specialised_dunder_methods_follow_the_receiver() {
    let program = r#"class Gate[V](Struct):
    v: V

    def __enter__(self: Owned[Gate[str]]) -> Gate[str]:
        return self

    def __exit__(self: Gate[str]):
        print("closing", len(self.v))

    def __enter__(self: Owned[Gate[i64]]) -> Gate[i64]:
        return self

    def __exit__(self: Gate[i64]):
        print("closing", self.v)


class Seq[V](Struct):
    done: bool
    v: V

    def __next__(self: InOut[Seq[str]]) -> Raises[i64, StopIteration]:
        if self.done:
            raise StopIteration()
        self.done = True
        return len(self.v)

    def __next__(self: InOut[Seq[i64]]) -> Raises[i64, StopIteration]:
        if self.done:
            raise StopIteration()
        self.done = True
        return self.v


def main():
    with Gate(42) as g:
        print(g.v)
    with Gate("four") as h:
        print(h.v)
    for x in Seq[i64](False, 42):
        print(x)
    for y in Seq[str](False, "three"):
        print(y)
"#;
    let (printed, status, report) =
        run("specialised-dunder-methods-follow-the-receiver", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
42
closing 42
four
closing 4
42
5
"
    );
}

/// A method called on a union runs the member's overload for the member's type arguments
/// (roadmap 1.9.853, Neon's issue #1306): lowering took the first declared and dropped the
/// type arguments, so `Zeta[i64]` ran the `Zeta[str]` method and printed its number as text.
#[test]
fn union_member_methods_follow_the_receiver() {
    let program = r#"class Alpha(Struct):
    n: i64

    def get(self) -> i64:
        return self.n


class Zeta[T](Struct):
    val: T

    def get(self: Zeta[str]) -> i64:
        return len(self.val)

    def get(self: Zeta[i64]) -> i64:
        return self.val + 1


def main():
    u: Alpha | Zeta[i64] = Zeta[i64](41)
    w: Alpha | Zeta[str] = Zeta[str]("hello")
    a: Alpha | Zeta[str] = Alpha(7)
    print(u.get(), w.get(), a.get())
"#;
    let (printed, status, report) =
        run("union-member-methods-follow-the-receiver", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
42 5 7
"
    );
}

/// Calling a field promoted from an embedded struct, `o.acc(8)`, calls the field's
/// `__call__` (roadmap 1.9.890, Neon's issue #1348): lowering stepped into the embedded field
/// twice and passed a field of `acc` as `self`.
#[test]
fn a_promoted_field_is_called() {
    let program = r#"class Acc(Struct):
    offset: int
    label: str

    def __call__(self, x: int) -> str:
        return f"{self.label}:{self.offset + x}"


class Inner(Struct):
    pad: int
    acc: Acc


class Outer(Struct):
    inner: Embed[Inner]
    extra: str


def main() -> None:
    o = Outer(Inner(111, Acc(42, "hello" + "world")), "secret" + "tail")
    print(o.acc(8), o.extra)
"#;
    let (printed, status, report) = run("a-promoted-field-is-called", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
helloworld:50 secrettail
"
    );
}
