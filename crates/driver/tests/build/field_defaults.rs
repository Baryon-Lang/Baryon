//! Struct field defaults built and run (decision 0097, roadmap 1.7.40): a constructor that
//! leaves out a field with a default gets the default, computed afresh for each struct built,
//! after the arguments that were passed and in the order the fields are declared.

use super::examples::prints;
use super::{baryon_build, package, stderr};

/// A struct with a literal, a `Final` constant, a call, a list and `None` as defaults, built
/// by position and by keyword; an error type with defaults, raised and caught; a generic
/// struct whose default is a number at its type parameter; and a `Copy` struct.
const PROGRAM: &str = r#"SCALE: Final = 2.5


def noisy(name: str, value: int) -> int:
    print("default", name)
    return value


def given(name: str, value: int) -> int:
    print("given", name)
    return value


class Options(Struct):
    """A command-line tool's options."""

    image: str
    """The FITS file to measure."""
    radius: f64 = 3.0
    steps: int = noisy("steps", 4)
    scale: f64 = SCALE
    name: str = "m31"
    tags: list[str] = ["a"]
    limit: int | None = None
    first: int = noisy("first", 1)


class NotConverged(Exception):
    message: str = "did not converge"
    iterations: int = 100


class Grid[T: Number](Struct):
    values: list[T]
    step: T = T(1)
    count: int = 8
    label: str = "grid"


class Point(Struct, Copy):
    x: f64 = 1.5
    y: f64 = 0.0


def search(limit: int) -> Raises[int, NotConverged]:
    if limit < 10:
        raise NotConverged(iterations=limit)
    raise NotConverged()


def main():
    a = Options("m31.fits")
    print(a)
    b = Options(first=given("first", 9), image="m42.fits", steps=given("steps", 2))
    print(b)
    a.tags.append("b")
    c = Options("m45.fits")
    print(a.tags, c.tags)
    for limit in [3, 30]:
        try:
            search(limit)
        except NotConverged as error:
            print(error)
    print(Grid([1.5]), Grid[int]([2], count=3))
    p = Point()
    q = p
    print(p, q, Point(y=2.0))
"#;

/// Each default is the field's value when the field is left out, a default that is a call
/// runs once per struct built without it and after the arguments given, a default list is
/// each struct's own, and error types, generic structs and `Copy` structs take defaults too.
#[test]
fn left_out_fields_take_their_defaults() {
    prints(
        "field-defaults",
        PROGRAM,
        "default steps\n\
default first\n\
Options(image='m31.fits', radius=3.0, steps=4, scale=2.5, name='m31', tags=['a'], limit=None, first=1)\n\
given first\n\
given steps\n\
Options(image='m42.fits', radius=3.0, steps=2, scale=2.5, name='m31', tags=['a'], limit=None, first=9)\n\
default steps\n\
default first\n\
['a', 'b'] ['a']\n\
NotConverged(message='did not converge', iterations=3)\n\
NotConverged(message='did not converge', iterations=100)\n\
Grid(values=[1.5], step=1.0, count=8, label='grid') Grid(values=[2], step=1, count=3, label='grid')\n\
Point(x=1.5, y=0.0) Point(x=1.5, y=0.0) Point(x=1.5, y=2.0)\n\
",
    )
    .unwrap();
}

/// Leaving out a computed default of a generic struct is a listed limit, as leaving out a
/// computed default of a generic function's parameter is: lowering says so where the struct is
/// built.
#[test]
fn a_computed_default_of_a_generic_struct_is_not_built_yet() {
    let program = "\
class Grid[T: Number](Struct):
    step: T = T(1)
    name: str = f\"{3}\"


def main():
    print(Grid[f64]())
";
    let directory = package("field-defaults-generic", &[("main.byn", program)]).unwrap();
    let (output, _) = baryon_build(&directory).unwrap();
    assert!(!output.status.success());
    assert!(
        stderr(&output).starts_with(
            "error: lowering does not handle leaving out a field default of a generic struct \
             that is not a literal or a `Final` constant yet\n"
        ),
        "{}",
        stderr(&output)
    );
}
