//! Programs of several modules built and run, naming another module's items through it.

use super::{baryon_build, package, stderr};
use std::process::Command;

/// A `Final` constant and an enum member of another module, read as `u.G`, `units.G` and
/// `units.Phase.GAS`. Before this, both were reported as attributes lowering does not handle;
/// only names imported with `from ... import` were read.
#[test]
fn constants_and_members_named_through_their_module() {
    let units = "\
G: Final = 9.81


class Phase(Enum):
    SOLID = 1
    GAS = 2
";
    let program = "\
import physics.units as u
from physics import units


def main():
    print(u.G * 2.0, units.G)
    p = units.Phase.GAS
    if p == u.Phase.GAS:
        print(\"gas\")
";
    let directory = package(
        "modules",
        &[("physics/units.byn", units), ("main.byn", program)],
    )
    .unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&program).output().unwrap();
    assert_eq!(stderr(&run), "");
    assert_eq!(String::from_utf8_lossy(&run.stdout), "19.62 9.81\ngas\n");
}

/// Two classes named `Point`, in two modules, passed to one generic function make two
/// instances of it. Their symbols were both `main.wrap[Point]`, and clang refused the second
/// definition (roadmap 1.9.173); now they are `main.wrap[a.Point]` and `main.wrap[b.Point]`.
#[test]
fn same_named_classes_of_two_modules_make_two_instances() {
    let point = |field: &str, scale: &str| {
        format!(
            "class Point(Struct):\n    {field}: int\n\n\n\
             def make({field}: int) -> Point:\n    return Point({field}{scale})\n"
        )
    };
    let program = "\
import a
import b


def wrap[T](value: Owned[T]) -> list[T]:
    return [value]


def main():
    first = wrap(a.make(1))
    second = wrap(b.make(2))
    print(len(first), first[0].x, second[0].y)
";
    let (first, second) = (point("x", ""), point("y", " * 10"));
    let directory = package(
        "modules-same-names",
        &[("a.byn", &first), ("b.byn", &second), ("main.byn", program)],
    )
    .unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&program).output().unwrap();
    assert_eq!(stderr(&run), "");
    assert_eq!(String::from_utf8_lossy(&run.stdout), "1 1 20\n");
}
