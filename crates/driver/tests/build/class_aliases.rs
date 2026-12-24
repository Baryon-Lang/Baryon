//! Aliases of classes, built and run (roadmap 1.9.355 and 1.9.356, issues #1095 and #1096,
//! found by the pre-tag re-scan as R27 and R28). An alias of a class, `P = Point`, passed the
//! checker as a constructor, an enum's member, a class pattern, a `raise` and an `except`, and
//! stopped the build: each stage after the resolver looked for a class named `P`. The resolver
//! now gives every use of such an alias the class itself, also through an import and through
//! an alias of an alias. An alias of a generic struct with its type arguments,
//! `B = Box[f32]`, builds as `Box[f32](...)` does, and an `except` may name an error through
//! its module, `except errs.Oops:`. An alias may name its class through a module,
//! `D = shapes.Point`.

use super::{BARYON, build_runtime, package, stderr};
use std::process::Command;

/// The classes, and their aliases, in a module of their own.
const SHAPES: &str = r"
class Point(Struct):
    x: f64
    name: str


class Big(Exception):
    text: str


class Color(Enum):
    RED = 1
    BLUE = 2


P = Point
Same = Big
Shade = Color
Q = P
";

/// An error type to catch through its module.
const ERRS: &str = r"
class Oops(Exception):
    text: str
";

/// Every route an alias of a class takes: constructor, alias of an alias, class pattern,
/// enum member, `Raises`, `raise`, a tuple `except` naming the class and its alias, and an
/// `except` through a module, and aliases written through a module, `D = shapes.Point`.
const MAIN: &str = r#"
import errs
import shapes
from shapes import P, Q, Same, Shade, Big, Point


class Box[T](Struct):
    item: T


B = Box[f32]
D = shapes.Point
DS = shapes.Same
DC = shapes.Color


def fail(k: i64) -> Raises[None, Same]:
    raise Same(f"big {k}")


def oops() -> Raises[None, errs.Oops]:
    raise errs.Oops(f"oops {1}")


def show(p: P | Big) -> str:
    match p:
        case Q(name=n):
            return "point " + n
        case Same(text=t):
            return "big " + t


def main() -> None:
    a = P(1.5, f"a{1}")
    b = Q(2.5, f"b{2}")
    print(a.x, a.name, b.name, show(b), show(Big(f"t{3}")))
    print(Shade.RED == Shade.BLUE, Shade.BLUE)
    c = B(2.5)
    print(c.item)
    try:
        fail(1)
    except (Big, Same) as e:
        print(e.text)
    try:
        oops()
    except errs.Oops as o:
        print(o.text)
    d = D(3.5, f"d{4}")
    try:
        raise DS(f"s{5}")
    except DS as s:
        print(d.name, DC.RED, s.text)
"#;

/// Valgrind set to fail on an error or a lost block, when it can run here.
pub(super) fn valgrind() -> Option<Command> {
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

/// Each use of an alias builds and prints what Python prints, in a debug and a release
/// build, under Valgrind where there is one.
#[test]
fn an_alias_of_a_class_is_the_class_everywhere() {
    build_runtime();
    let files = [
        ("main.byn", MAIN),
        ("shapes.byn", SHAPES),
        ("errs.byn", ERRS),
    ];
    let directory = package("class_aliases", &files).unwrap();
    for (mode, name) in [(&[][..], "debug"), (&["--release"][..], "release")] {
        let executable = directory.join(name);
        let output = Command::new(BARYON)
            .arg("build")
            .args(mode)
            .arg(directory.join("package"))
            .arg(&executable)
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = match valgrind() {
            Some(mut valgrind) => valgrind.arg(&executable).output(),
            None => Command::new(&executable).output(),
        }
        .unwrap();
        assert_eq!(stderr(&ran), "", "{name}");
        assert!(ran.status.success(), "{name}");
        assert_eq!(
            String::from_utf8_lossy(&ran.stdout),
            "1.5 a1 b2 point b2 big t3\nFalse Color.BLUE\n2.5\nbig 1\noops 1\nd4 Color.RED s5\n",
            "{name}"
        );
    }
}
