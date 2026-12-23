//! Programs Neon found that built and ran with a wrong result, now built right: each prints
//! what Python prints, or panics as Python raises (Neon's issues #1242, #1253, #1273, #1311,
//! #1319, #1329, #1342, #1351, #1388 and #1730, and issue #1774). Last, two forms a type
//! parameter's instance reaches that wait for checking per instance stop the build with an
//! error naming that roadmap item (Neon's issue #1211).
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

/// `reversed`, `enumerate` and `zip` over a long range of a signed type narrower than `i64`
/// give every number (roadmap 1.9.490, issue #1774): the position in the range, which passes
/// the type's largest value after 128 numbers of `i8`, was converted to the range's type before
/// the element was computed, and the conversion panicked.
#[test]
fn long_narrow_signed_ranges_walk_every_number() {
    let program = "\
def main() -> None:
    count = 0
    for k in reversed(range(i8(-100), i8(100))):
        count += 1
    last = i8(0)
    for i, j in enumerate(range(i8(-128), i8(127))):
        last = j
    pairs = 0
    for a, b in zip(range(i8(-128), i8(127)), range(129)):
        pairs += 1
    total = 0
    for m in reversed(range(i16(-30000), i16(30000), 7)):
        total += int(m)
    for n in reversed(range(i32(-5), i32(2147483647))):
        print(n)
        break
    print(count, last, pairs, total)
";
    assert_eq!(
        printed("wrong-narrow-ranges", program).unwrap(),
        "2147483646\n200 126 129 -12858\n"
    );
}

/// The count of a range is right to the ends of `i64`: a step of the smallest `i64` ran none
/// (roadmap 1.9.1268, Neon's issue #1794), and a range of more numbers than an `int` counts
/// panics in every build, where `--release` ran none (roadmap 1.9.1269, Neon's issue #1795).
#[test]
fn ranges_to_the_ends_of_i64_count_or_panic() {
    let program = "\
def main() -> None:
    low = -9223372036854775808
    top = 9223372036854775807
    for i in reversed(range(top, low, -9223372036854775808)):
        print(i)
    parallel = 0
    for j in prange(top, low, -9223372036854775808):
        parallel += 1
    lanes = 0.0
    for m in simd(range(top, low, -9223372036854775808)):
        lanes += 1.0
    print(parallel, lanes)
    for k in reversed(range(low, top, 3)):
        print(k)
        break
    for n in reversed(range(low + 1, 0)):
        print(n)
        break
";
    assert_eq!(
        printed("wrong-i64-ranges", program).unwrap(),
        "-1\n9223372036854775807\n2 2.0\n9223372036854775804\n-1\n"
    );
    let program = "\
def main() -> None:
    for i in reversed(range(-9223372036854775808, 0)):
        print(i)
        break
";
    let directory = package("wrong-i64-count", &[("main.byn", program)]).unwrap();
    for release in [false, true] {
        let mut build = Command::new(env!("CARGO_BIN_EXE_baryon"));
        build.arg("run").args(release.then_some("--release"));
        let ran = build.arg(directory.join("package")).output().unwrap();
        assert!(!ran.status.success());
        let report = stderr(&ran);
        assert!(
            report.contains("panic: the value does not fit in `i64`"),
            "{report}"
        );
    }
}

/// A call through a class with `@default_types` keeps the type arguments its arguments fix and
/// takes the defaults for the rest (roadmap 1.9.494, issue #1799): every default replaced them,
/// so an `int` became an `f64`. An `Owned` variable passed so is moved once, not twice.
#[test]
fn default_types_fill_only_the_open_parameters() {
    let program = r#"@default_types(f64, str)
class Two[A, B](Struct):
    a: A
    b: B | None

    def make(a: Owned[A]) -> Two[A, B]:
        return Two[A, B](a, None)


@default_types(f64, str)
class Started[A, B](Struct):
    a: A
    b: B | None

    def __init__(self, a: Owned[A]):
        self.a = a
        self.b = None


def through[T](x: Owned[T]) -> Two[T, str]:
    return Two.make(x)


def main() -> None:
    made = Two.make(9007199254740993)
    print(made.a)
    words: list[str] = ["a", "b"]
    listed = Two.make(words)
    print(len(listed.a))
    passed = through(7)
    print(passed.a)
    built = Started(9007199254740993)
    print(built.a)
    more: list[int] = [1, 2, 3]
    kept = Started(more)
    print(len(kept.a))
"#;
    assert_eq!(
        printed("wrong-default-types", program).unwrap(),
        "9007199254740993\n2\n7\n9007199254740993\n3\n"
    );
}

/// A promoted property of an embedded generic struct takes the embedded field's type arguments
/// as a promoted method does (roadmap 1.9.1211, Neon's issue #1730): reading `w.count` on a
/// `Wrap[str]` that embeds a `Box[str]` passed the checker, and lowering refused it.
#[test]
fn promoted_properties_of_embedded_generic_structs_build() {
    let program = r#"class Box[T](Struct):
    items: list[T]

    @property
    def count(self) -> int:
        return len(self.items)

    @property
    def first(self) -> T:
        return self.items[0].copy()


class Wrap[T](Struct):
    box: Embed[Box[T]]


class Outer[T](Struct):
    wrap: Embed[Wrap[T]]


def main() -> None:
    w = Wrap[str](Box[str](["alpha", "beta"]))
    print(w.count, w.first, w.box.count)
    o = Outer[f64](Wrap[f64](Box[f64]([1.5, 2.5])))
    print(o.count, o.first)
"#;
    assert_eq!(
        printed("wrong-promoted-properties", program).unwrap(),
        "2 alpha 2\n2 1.5\n"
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
