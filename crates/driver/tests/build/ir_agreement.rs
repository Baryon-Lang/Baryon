//! Programs that clang refused because lowering or the backend wrote a value of one LLVM type
//! where its place had another, or used a value it never defined (Neon's issues #1318, #1338,
//! #1346, #1498, #1499 and #1238). Each now builds, runs clean under Valgrind where there is
//! one, and prints what Python would.
use super::{BARYON, baryon_build, build_runtime, error_report, package, stderr, without_calls};
use std::io;
use std::process::{Command, Output};

/// Values whose LLVM type now agrees with their place's:
///
/// - a `Node` stored by a generic constructor into a `T | None` field (roadmap 1.9.865);
/// - a union member unpacked into a `Box[Cat | Dog]`'s `T | None` field, a list element and a
///   dict entry of a union with `None` (roadmap 1.9.881);
/// - an `InOut[T | None]` argument with `T` fixed to `None`, which takes no bytes (roadmap
///   1.9.889);
/// - a generic struct holding a frame, a text array or an array with missing values, as a
///   member of a union (roadmap 1.9.1090);
/// - a method defined once per signature, called through an embedded field (roadmap 1.9.988).
#[test]
fn values_have_the_llvm_type_of_their_place() {
    let (status, printed, errors) = memchecked("ir-agreement-values", VALUES).unwrap();
    assert_eq!((status, errors.as_str()), (Some(0), ""));
    assert_eq!(
        printed,
        "42\nCat(id=7, name='meow')\n[Cat(id=1, name='purr')] {'k': Dog(age=5)}\n\
         payload: [10, 20, 30]\nres: None\nbuilt\n1 2 3\n"
    );
}

/// An error that leaves `main` unhandled is printed and dropped, and the slots, failure blocks
/// and printers that takes are written into the C `main` (roadmap 1.9.1089): an error holding
/// an array, one holding a struct whose `__del__` may raise, and one holding a struct that holds
/// itself.
#[test]
fn an_unhandled_error_is_printed_and_dropped() {
    let cases = [
        (
            "ir-agreement-array",
            ARRAY_ERROR,
            "",
            "error: MyErr(buf=[1. 1. 1. 1.])\n",
        ),
        (
            "ir-agreement-raising-drop",
            RAISING_DROP_ERROR,
            "dropped 3\n",
            "error: Carried(guard=Guard(n=3))\n",
        ),
        (
            "ir-agreement-recursive",
            RECURSIVE_ERROR,
            "",
            "error: Lost(node=Node(v=1, next=Node(v=2, next=None)))\n",
        ),
    ];
    for (name, program, out, err) in cases {
        let (status, printed, errors) = memchecked(name, program).unwrap();
        assert_eq!(
            (status, printed.as_str(), errors.as_str()),
            (Some(1), out, err),
            "{name}"
        );
    }
}

/// A test that raises an error holding an array is reported like any other failed test
/// (roadmap 1.9.1089): `baryon test` wrote its C `main` without the slot printing it needed.
#[test]
fn a_test_raising_an_error_that_holds_an_array_is_reported() {
    let directory = package("ir-agreement-test", &[("main.byn", TEST_ERROR)]).unwrap();
    build_runtime();
    let output: Output = Command::new(BARYON)
        .arg("test")
        .arg(directory.join("package"))
        .output()
        .unwrap();
    assert_eq!(stderr(&output), "");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        without_calls(&String::from_utf8_lossy(&output.stdout)),
        "running 1 test\ntest main.check ... FAILED\n\nfailures:\n\n---- main.check ----\n\
         error: MyErr(buf=[1. 1. 1. 1.])\n\ntest result: FAILED. 0 passed; 1 failed\n"
    );
}

/// Builds `program` as package `name` and runs it, under Valgrind where there is one, which
/// must report nothing; its exit status, standard output and standard error.
///
/// # Errors
///
/// When the package cannot be written or a program cannot be started.
fn memchecked(name: &str, program: &str) -> io::Result<(Option<i32>, String, String)> {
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
    Ok((
        ran.status.code(),
        String::from_utf8_lossy(&ran.stdout).into_owned(),
        error_report(&ran),
    ))
}

/// The program of [`values_have_the_llvm_type_of_their_place`].
const VALUES: &str = r#"
class Node(Struct):
    v: i64
    next: Node | None


class Box[T](Struct):
    val: T | None


def wrap[T](x: Owned[T]) -> Box[T]:
    return Box(x)


class Cat(Struct):
    id: int
    name: str


class Dog(Struct):
    age: int


def put_field(bx: InOut[Box[Cat | Dog]]):
    b = 0
    bx.val, b = (Cat(7, "me" + "ow"), 1)


def put_parts(xs: InOut[list[Cat | Dog | None]], d: InOut[dict[str, Cat | Dog | None]]):
    b = 0
    xs[0], b = (Cat(1, "pur" + "r"), 1)
    d["k"], b = (Dog(5), 2)


def set_opt[T, U](slot: InOut[T | None], val: Owned[T], payload: Owned[U]):
    slot = val
    print("payload:", payload)


def wrap_none[T, U](val: Owned[T], payload: Owned[U]) -> T | None:
    x: T | None = None
    set_opt(x, val, payload)
    return x


class Row(Struct):
    a: i64


class Holder(Struct):
    tag: str


class Shell[T](Struct):
    v: T


class Inner(Struct):
    def count(self) -> i64:
        return 1

    def count(self, x: i64) -> i64:
        return x

    def count(self, x: str) -> i64:
        return len(x)


class Outer(Struct):
    inner: Embed[Inner]


def main():
    b1 = wrap(Node(42, Node(43, None)))
    v = b1.val
    if v is not None:
        print(v.v)
    bx = Box[Cat | Dog](val=Dog(3))
    put_field(bx)
    print(bx.val)
    xs: list[Cat | Dog | None] = [None]
    d: dict[str, Cat | Dog | None] = {}
    put_parts(xs, d)
    print(xs, d)
    print("res:", wrap_none(None, [10, 20, 30]))
    u: Shell[DataFrame[Row]] | Holder = Shell(DataFrame([Row(1)]))
    t: Shell[Array[str, 1]] | Holder = Shell(Array(["a" + "b"]))
    o: Shell[Array[i64 | None, 1]] | Holder = Shell(Array([1, None]))
    print("built")

    o2 = Outer(Inner())
    print(o2.count(), o2.count(2), o2.count("abc"))
"#;

/// An unhandled error holding an array (roadmap 1.9.1089).
const ARRAY_ERROR: &str = r"
class MyErr(Exception):
    buf: Array[f64, 1]


def main() -> Raises[None, MyErr]:
    raise MyErr(Array.ones(4))
";

/// An unhandled error holding a struct whose `__del__` may raise (roadmap 1.9.1089).
const RAISING_DROP_ERROR: &str = r#"
class Boom(Exception):
    pass


class Guard(Struct):
    n: i64

    def __del__(self: InOut[Self]) -> Raises[None, Boom]:
        print("dropped", self.n)


class Carried(Exception):
    guard: Guard


def main() -> Raises[None, Carried]:
    raise Carried(Guard(3))
"#;

/// An unhandled error holding a struct that holds itself (roadmap 1.9.1089).
const RECURSIVE_ERROR: &str = r"
class Node(Struct):
    v: i64
    next: Node | None


class Lost(Exception):
    node: Node


def main() -> Raises[None, Lost]:
    raise Lost(Node(1, Node(2, None)))
";

/// A test raising an error that holds an array (roadmap 1.9.1089).
const TEST_ERROR: &str = r"
class MyErr(Exception):
    buf: Array[f64, 1]


@test
def check() -> Raises[None, MyErr]:
    raise MyErr(Array.ones(4))
";
