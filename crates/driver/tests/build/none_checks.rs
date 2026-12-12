//! `None` where a union or an optional meets it: `is None` and `== None` on a union with a
//! `None` member, and the narrowing that follows (roadmap 1.9.305), and collection literals
//! written where a `T | None` is expected (roadmap 1.9.306). Both were found by the 0.4.0
//! pre-tag re-scan.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Builds `program` as a package's `main.byn`, runs it, and returns what it printed and wrote
/// to standard error; a failed build's errors come back as what it wrote.
pub(super) fn run(name: &str, program: &str) -> io::Result<(String, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, program) = baryon_build(&directory)?;
    if !output.status.success() {
        return Ok((String::new(), stderr(&output)));
    }
    let ran = Command::new(&program).output()?;
    Ok((
        String::from_utf8_lossy(&ran.stdout).into_owned(),
        stderr(&ran),
    ))
}

/// The union-with-`None` program: a variable, a loop variable, a field, a call's result and a
/// list element tested with `is None`, `is not None`, `== None` and `!= None`, in conditions,
/// `assert`, `while` and a conditional expression, then narrowed to the union of the other
/// members and passed where one is expected.
const UNION_WITH_NONE: &str = "\
class Cat(Struct):
    name: str


class Dog(Struct):
    name: str
    age: i64


class Home(Struct):
    pet: Cat | Dog | None


def name(p: Cat | Dog) -> str:
    match p:
        case Cat() as c:
            return \"cat \" + c.name
        case Dog() as d:
            return \"dog \" + d.name


def adopt(flag: bool) -> Cat | Dog | None:
    if flag:
        return Dog(\"d\", 3)
    return None


def main():
    nobody: Cat | Dog | None = None
    print(nobody is None, nobody is not None, nobody == None, nobody != None, None == nobody)
    print(\"missing\" if nobody is None else \"present\")
    pets: list[Cat | Dog | None] = [Cat(\"a\"), None, Dog(\"b\", 2), None]
    for p in pets:
        if p is not None:
            print(name(p))
        else:
            print(\"nobody\")
    print([p is None for p in pets], pets[1] == None, pets[0] != None)
    home = Home(None)
    print(home.pet is None, adopt(True) is None, adopt(False) is None)
    kept: Cat | Dog | None = adopt(True)
    assert kept is not None
    print(name(kept))
    walking: Cat | Dog | None = Cat(\"w\")
    while walking is not None:
        print(name(walking))
        walking = None
";

/// `x is None` and `x == None` on a union with a `None` member test which member it holds
/// (roadmap 1.9.305, issue #1028). Before, both were always `False` and their negations always
/// `True`, while `case None:` was right; and `x` stayed `Cat | Dog | None` after the test, so
/// `name(p)` was refused.
#[test]
fn none_checks_on_a_union_test_its_member() {
    let printed = "\
True False True False True
missing
cat a
nobody
dog b
nobody
[False, True, False, True] True True
True False True
dog d
cat w
";
    assert_eq!(
        run("union-none-checks", UNION_WITH_NONE).unwrap(),
        (printed.to_owned(), String::new())
    );
}

/// The literals the re-scan found refused: each where a `T | None` is expected, in an
/// assignment, a struct field, an argument, a return, a nested optional and a conditional
/// expression.
const OPTIONAL_LITERALS: &str = "\
class A(Struct):
    x: i64


class Run(Struct):
    tags: list[str] | None
    scores: dict[str, f64] | None


def tags(empty: bool) -> list[str] | None:
    if empty:
        return []
    return None


def show(xs: list[i64] | None):
    print(xs)


def main():
    xs: list[i64] | None = []
    d: dict[str, i64] | None = {}
    r = Run([], {})
    show([])
    ys: list[f64] | None = [1, 2]
    t: tuple[i64, f64] | None = (1, 2)
    u: tuple[i64, A | None] | None = (1, A(2))
    b: list[A | None] | None = [A(1)]
    c: dict[str, A | None] | None = {\"k\": A(1)}
    n: list[list[i64] | None] = [[], None]
    m: dict[str, list[i64] | None] = {\"a\": []}
    g: list[i64] | None = [] if r.tags is None else None
    q: tuple[f32, list[f64] | None] | None = (1, [])
    z: dict[str, f64] | None = {f\"k{i}\": f64(i) for i in range(2)}
    print(xs, d, r.tags, r.scores, ys, t, u, b, c)
    print(n, m, g, q, z, tags(True), tags(False))
";

/// A list, dict, tuple or dict comprehension written where a `T | None` is expected is typed
/// against the `T` (roadmap 1.9.306, issue #1029). Before, it was typed as if nothing were
/// expected: an empty list needed its type written, `(1, 2)` was a `tuple[i64, i64]` and
/// `[A(1)]` a `list[A]`, each then refused.
#[test]
fn collection_literals_take_the_type_inside_an_optional() {
    let printed = "\
[]
[] {} [] {} [1.0, 2.0] (1, 2.0) (1, A(x=2)) [A(x=1)] {'k': A(x=1)}
[[], None] {'a': []} None (1.0, []) {'k0': 0.0, 'k1': 1.0} [] None
";
    let (out, err) = run("optional-literals", OPTIONAL_LITERALS).unwrap();
    assert_eq!(err, "");
    assert_eq!(out, printed);
}
