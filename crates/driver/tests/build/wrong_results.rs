//! Programs Neon found that built and ran with a wrong result, now built right: each prints
//! what Python prints, or panics as Python raises (Neon's issues #1242, #1253, #1273, #1311,
//! #1319, #1329, #1342, #1351 and #1388). Last, two forms a type parameter's instance reaches
//! that wait for checking per instance stop the build with an error naming that roadmap item
//! (Neon's issue #1211).
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name`, runs it, and returns what it printed, checking it
/// wrote nothing to standard error.
fn printed(name: &str, program: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert_eq!(stderr(&ran), "");
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// `reversed`, `zip` and `enumerate` over a `range` count its numbers without computing `stop -
/// start` in the range's type (roadmap 1.9.885, Neon's issue #1342): an empty `i8` range ran
/// 56 times, a `u8` range to 255 and an `i64` range to its largest value none. `simd` and
/// `prange` count the same way (roadmap 1.9.908, Neon's issue #1253): an empty range far below
/// zero ran out of bounds, and one near the top of `i64` none.
#[test]
fn ranges_near_the_ends_of_their_type_count_their_numbers() {
    let program = "\
def main() -> None:
    for top in reversed(range(0, 9223372036854775807, 2)):
        print(top)
        break
    empty = 0
    for i in reversed(range(i8(100), i8(-100))):
        empty += 1
    bytes = 0
    for k in reversed(range(u8(0), u8(255), 10)):
        bytes += 1
    for c, d in zip(range(i8(-128), i8(127), 100), range(3)):
        print(c, d)
    arr = Array.ones(5)
    lo: i64 = -9223372036854775800
    total = 0.0
    for j in simd(range(10, lo)):
        total += arr[j]
    lanes = 0.0
    for m in simd(range(9223372036854775000, 9223372036854775807, 2)):
        lanes += 1.0
    wide = 0
    for n in prange(lo, 10, 9223372036854775800):
        wide += 1
    print(empty, bytes, total, lanes, wide)
";
    assert_eq!(
        printed("wrong-ranges", program).unwrap(),
        "9223372036854775806\n-128 0\n-28 1\n72 2\n0 26 0.0 404.0 2\n"
    );
}

/// A promoted method of an embedded generic struct takes the embedded field's type
/// arguments (roadmap 1.9.858, Neon's issue #1311), and a struct may embed two instantiations
/// of one generic struct, each giving its own record 0087 methods (roadmap 1.9.893, Neon's
/// issue #1351). A trait method with a `Callable` parameter is called through a bound
/// (roadmap 1.9.866, Neon's issue #1319). Each was refused before lowering finished.
#[test]
fn embedded_generic_structs_and_trait_calls_build() {
    let program = r#"class Box[V](Struct):
    v: V

    def only_f64(self: Box[f64]) -> str:
        return f"f:{self.v}"

    def only_str(self: Box[str]) -> str:
        return f"s:{self.v}"


class Outer(Struct):
    v: i64
    a: Embed[Box[f64]]
    b: Embed[Box[str]]


class Wrap[T](Struct):
    w: T

    def get(self) -> T:
        return self.w.copy()


class Single(Struct):
    inner: Embed[Wrap[str]]


class Runner(Protocol):
    def run(self, cb: Callable[[f64], f64], x: f64) -> f64: ...


class Impl(Struct, Runner):
    k: f64

    def run(self, cb: Callable[[f64], f64], x: f64) -> f64:
        return self.k * cb(x)


def square(x: f64) -> f64:
    return x * x


def use_runner[T: Runner](r: T, f: Callable[[f64], f64], v: f64) -> f64:
    return r.run(f, v)


def main() -> None:
    o = Outer(0, Box[f64](1.0), Box[str]("hi"))
    print(o.only_f64(), o.only_str())
    print(Single(Wrap[str]("hello")).get())
    print(use_runner(Impl(2.0), square, 3.0))
"#;
    assert_eq!(
        printed("wrong-embedded", program).unwrap(),
        "f:1.0 s:hi\nhello\n18.0\n"
    );
}

/// `x in c` computes `c` when `x` is `None` (Neon's issue #1242) and `f(s) is None` calls `f`
/// when its type cannot be `None` (Neon's issue #1329), as Python does; both were fixed by
/// computing a comparison's operands in order (roadmap 1.9.1136), and are pinned here. Slices
/// and new axes through `.unchecked` view the array (roadmap 1.9.1015, Neon's issue #1388):
/// lowering read `.unchecked` as a field.
#[test]
fn operands_are_computed_and_unchecked_views_build() {
    let program = r#"Vec3 = Fixed[f64, (3,)]


class Res(Struct):
    val: i64

    def __del__(self: InOut[Self]):
        print("drop", self.val)


def make_list() -> list[i64]:
    print("list")
    return [1, 2]


def consume(r: Owned[Res]) -> Res:
    print("consume", r.val)
    return r


def maybe(present: bool) -> i64 | None:
    return 1 if present else None


def main() -> None:
    x = maybe(False)
    print(x in make_list(), None in make_list())
    gone = consume(Res(42)) is None
    print(gone)
    v = Vec3(10.0, 20.0, 30.0)
    m = Array([[1.0, 2.0], [3.0, 4.0]])
    with unsafe:
        head = v.unchecked[0:2].copy()
        column = m.unchecked[:, 1].copy()
        row = m.unchecked[None, 0, :].copy()
    print(head, column, row)
"#;
    assert_eq!(
        printed("wrong-operands", program).unwrap(),
        "list\nlist\nFalse False\nconsume 42\ndrop 42\nFalse\n[10. 20.] [2. 4.] [[1. 2.]]\n"
    );
}

/// The signed minimum divided by -1 overflows element by element as it does for two numbers:
/// a debug build panics for whole-array `//`, `//=` and `//` of an array with missing values
/// (roadmap 1.9.928, Neon's issue #1273), which wrapped.
#[test]
fn array_floor_division_of_the_minimum_by_minus_one_panics() {
    for (name, operation) in [
        ("wrong-divide-whole", "print(a // Array([-1]))"),
        ("wrong-divide-in-place", "a //= -1"),
        ("wrong-divide-missing", "print(gaps // -1)"),
    ] {
        let program = format!(
            "\
def main() -> None:
    a = Array([-9223372036854775807 - 1])
    gaps: Array[int | None, 1] = Array([-9223372036854775807 - 1, None])
    {operation}
"
        );
        let directory = package(name, &[("main.byn", &program)]).unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).output().unwrap();
        assert_eq!(ran.status.code(), Some(101), "{name}");
        assert_eq!(
            panic_report(&ran).lines().next(),
            Some("panic: integer overflow in `//`"),
            "{name}"
        );
    }
}

/// A type parameter's instance that Python refuses with `TypeError` stops the build with an
/// error that names roadmap item 1.7.32, which checks each instance (roadmap 1.9.450, Neon's
/// issue #1211): `T(y)` of a complex `y` into a real `T`, and a width on a list. Before, each
/// said only that the backend did not compile the type, as if the program were right.
#[test]
fn instances_that_python_refuses_name_the_per_instance_item() {
    for (name, program, message) in [
        (
            "complex-to-real",
            "\
def conv[T: Number, U: Number](y: U, like: T) -> T:
    return T(y)


def main() -> None:
    print(conv(complex(1.0, 2.0), complex(0.0, 0.0)))
    print(conv(complex(1.0, 2.0), 1.0))
",
            "converting the complex type `complex128` to the real type `f64` in an instance of \
             a type parameter, where Python raises `TypeError` (roadmap item 1.7.32)",
        ),
        (
            "width-on-a-list",
            "\
def show[T](x: T) -> str:
    return f\"[{x:>12}]\"


def main() -> None:
    print(show(3))
    print(show([1, 2]))
",
            "values of type `list[i64]` with a format specification in an f-string, where \
             Python raises `TypeError` (roadmap item 1.7.32)",
        ),
    ] {
        let directory = package(name, &[("main.byn", program)]).unwrap();
        let (built, _) = baryon_build(&directory).unwrap();
        assert!(!built.status.success());
        let header = program.lines().next().unwrap();
        let error = format!("the LLVM backend does not compile {message} yet");
        assert_eq!(
            stderr(&built),
            format!(
                "error: {error}\n --> main.byn:1:5\n  |\n1 | {header}\n  |     ^^^^ {error}\n\n"
            )
        );
    }
}
