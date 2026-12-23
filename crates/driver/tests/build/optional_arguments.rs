//! Values that own memory passed where a read-only parameter takes them or `None`, built and run
//! (roadmap 1.9.29): `yerr=errors` for `yerr: Array[f64, 1] | None = None`, as `byplot`'s
//! `errorbar` takes it. Also optional values of every kind passed on, narrowed and given a
//! default.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// An `Array`, a `str`, a list and a member of a union of structs, each passed as a variable,
/// a new value and `None` where an optional or the union is borrowed. Each is wrapped without
/// moving it, so the caller's value is printed whole afterwards and freed once; under Valgrind
/// (the ownership sweep's site `optional_borrow`) nothing is read after a free or leaked.
/// Before, lowering reported "borrowing a value that is not a copy type as an optional".
#[test]
fn values_that_own_memory_are_borrowed_as_optionals() {
    let program = "\
class Probe(Struct):
    name: str


class Hit(Struct):
    energy: f64


Event = Probe | Hit


def total(values: Array[f64, 1], errors: Array[f64, 1] | None = None) -> f64:
    if errors is None:
        return values.sum()
    return values.sum() + errors.sum()


def label(name: str | None) -> str:
    if name is None:
        return \"none\"
    return name + \"!\"


def count(xs: list[str] | None) -> int:
    if xs is None:
        return 0
    return len(xs)


def kind(event: Event) -> str:
    match event:
        case Probe():
            return \"probe\"
        case Hit():
            return \"hit\"


def main():
    v = Array([1.0, 2.0])
    e = Array([0.5, 0.5])
    print(total(v), total(v, e), total(v, None), total(v, Array([1.0, 1.0])))
    print(total(v, errors=e), e)
    word = \"ab\" + \"cd\"
    print(label(word), label(None), label(\"x\" + \"y\"), word)
    names = [\"a\", \"b\"]
    print(count(names), count(None), names)
    p = Probe(\"pr\" + \"obe\")
    print(kind(p), p.name)
";
    let directory = package("optional_arguments", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "3.0 4.0 3.0 5.0\n4.0 [0.5 0.5]\nabcd! none xy! abcd\n2 0 ['a', 'b']\nprobe probe\n"
    );
}

/// Optional values end to end: absent and present values passed on, narrowed by `is None` and
/// `is not None`, given a default, and holding an array, which is freed only when present.
/// Each argument is a variable already of the parameter's `T | None` type.
#[test]
fn optional_values_build_and_run() {
    let program = "\
class Particle(Struct):
    mass: f64


def scaled(distance: f64 | None, particle: Particle | None) -> f64:
    if distance is None:
        distance = 1.0
    assert particle is not None, 'needs a particle'
    return distance * particle.mass


def nearest(distance: f64 | None, limit: f64) -> f64:
    if distance is not None and distance < limit:
        return distance
    return limit


def size(values: Array[f64, 1] | None) -> i64:
    if values is not None:
        return len(values)
    return -1


def main():
    p: Particle | None = Particle(2.5)
    absent: f64 | None = None
    four: f64 | None = 4.0
    print(scaled(absent, p), scaled(four, p))
    near: f64 | None = 1.5
    far: f64 | None = 7.0
    print(nearest(absent, 3.0), nearest(near, 3.0), nearest(far, 3.0))
    none: Array[f64, 1] | None = None
    ones: Array[f64, 1] | None = Array.ones(4)
    print(size(none), size(ones))
    nobody: Particle | None = None
    print(scaled(four, nobody))
";
    let directory = package("optionals", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "2.5 10.0\n3.0 1.5 3.0\n-1 4\n"
    );
    assert_eq!(
        panic_report(&ran),
        "panic: assertion failed: particle is not None, 'needs a particle'\n  \
         --> main.byn:8:5\n"
    );
}

/// `T | None` where a call fixes `T` to an optional would hold two levels of `None`, so a `None`
/// inside failed `is None` while printing as `None` (issue #973). The build reports it at each
/// function that holds such a value, until the instance is flattened.
#[test]
fn an_optional_of_an_optional_is_not_built() {
    let program = "\
def some[T](x: Owned[T], keep: bool) -> T | None:
    if keep:
        return x
    return None


def first[T: Copy](xs: list[T]) -> T | None:
    if len(xs) == 0:
        return None
    return xs[0]


def main():
    n: i64 | None = None
    print(some(n, True) is None)
    values: list[i64 | None] = [None, 4]
    print(first(values) is None)
";
    let directory = package("optional-of-optional", &[("main.byn", program)]).unwrap();
    let (built, _) = baryon_build(&directory).unwrap();
    assert!(!built.status.success());
    assert_eq!(stderr(&built), TWO_LEVELS);
}

/// What [`an_optional_of_an_optional_is_not_built`] reports.
const TWO_LEVELS: &str = "\
error: the LLVM backend does not compile an optional of an optional, made from `T | None` when a call fixes `T` to `i64 | None`, yet
  --> main.byn:13:5
   |
13 | def main():
   |     ^^^^ the LLVM backend does not compile an optional of an optional, made from `T | None` when a call fixes `T` to `i64 | None`, yet

error: the LLVM backend does not compile an optional of an optional, made from `T | None` when a call fixes `T` to `i64 | None`, yet
 --> main.byn:1:5
  |
1 | def some[T](x: Owned[T], keep: bool) -> T | None:
  |     ^^^^ the LLVM backend does not compile an optional of an optional, made from `T | None` when a call fixes `T` to `i64 | None`, yet

error: the LLVM backend does not compile an optional of an optional, made from `T | None` when a call fixes `T` to `i64 | None`, yet
 --> main.byn:7:5
  |
7 | def first[T: Copy](xs: list[T]) -> T | None:
  |     ^^^^^ the LLVM backend does not compile an optional of an optional, made from `T | None` when a call fixes `T` to `i64 | None`, yet

";

/// `T | None` with a call fixing `T` to a union that holds `None` is two levels too: the
/// instance's type is an optional of `Wall | Side | None`, so a `None` inside failed `is None`
/// (issue #1012). It is reported as not built yet, as an optional of an optional is.
#[test]
fn an_optional_of_a_union_with_none_is_not_built() {
    let program = "\
class Wall(Struct):
    width: i64


class Side(Struct):
    name: str


def some[T](x: Owned[T], keep: bool) -> T | None:
    if keep:
        return x
    return None


def main():
    hit: Wall | Side | None = None
    print(some(hit, True) is None)
";
    let directory = package("optional-of-union", &[("main.byn", program)]).unwrap();
    let (built, _) = baryon_build(&directory).unwrap();
    assert!(!built.status.success());
    assert_eq!(stderr(&built), UNION_LEVELS);
}

/// What [`an_optional_of_a_union_with_none_is_not_built`] reports.
const UNION_LEVELS: &str = "\
error: the LLVM backend does not compile an optional of an optional, made from `T | None` when a call fixes `T` to `Side | Wall | None`, yet
  --> main.byn:15:5
   |
15 | def main():
   |     ^^^^ the LLVM backend does not compile an optional of an optional, made from `T | None` when a call fixes `T` to `Side | Wall | None`, yet

error: the LLVM backend does not compile an optional of an optional, made from `T | None` when a call fixes `T` to `Side | Wall | None`, yet
 --> main.byn:9:5
  |
9 | def some[T](x: Owned[T], keep: bool) -> T | None:
  |     ^^^^ the LLVM backend does not compile an optional of an optional, made from `T | None` when a call fixes `T` to `Side | Wall | None`, yet

";

/// A slice, a column, a transpose and a reshape, each passed where an `Array` or `None` is
/// borrowed. A view owns nothing, so its header is copied into the optional and never freed.
/// Before, a debug build of the compiler stopped with "lowering built an invalid body" (roadmap
/// 1.9.2099). `NumPy` prints the same numbers.
#[test]
fn views_are_borrowed_as_optionals() {
    let program = "\
def total(values: Array[f64, 1], errors: Array[f64, 1] | None = None) -> f64:
    return values.sum() if errors is None else values.sum() + errors.sum()


def corner(grid: Array[f64, 2] | None) -> f64:
    return 0.0 if grid is None else grid[0, 1]


def main():
    a = Array([1.0, 2.0, 3.0, 4.0])
    grid = Array([[1.0, 2.0], [3.0, 5.0]])
    print(total(a), total(a, a[1:3]), total(a, grid[:, 1]))
    print(corner(grid), corner(grid.T), corner(a.reshape(2, 2)), corner(None))
";
    prints(
        "optional-views",
        program,
        "10.0 15.0 17.0\n2.0 3.0 2.0 0.0\n",
    )
    .unwrap();
}
